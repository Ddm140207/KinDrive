//! Format-agnostic text/markdown extraction for KinDrive attachments.
//!
//! Pure-Rust backends, no external binaries:
//! - PDF  -> `pdf-extract`
//! - XLSX/XLS/ODS -> `calamine`
//! - DOCX -> `zip` + `quick-xml`
//!
//! For scanned PDFs or images, use the optional OCR pipeline (see docs).

use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    Pdf,
    Spreadsheet,
    Docx,
    Text,
    Image,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Extracted {
    pub kind: DocKind,
    pub text: String,
    pub markdown: String,
    pub pages: Option<usize>,
}

#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("unsupported format: {0}")]
    Unsupported(String),
    #[error("extraction failed: {0}")]
    Failed(String),
    #[error("OCR_MODELS_MISSING")]
    OcrModelsMissing,
    #[error("SCANNED_PDF")]
    ScannedPdf,
}

impl From<zip::result::ZipError> for ExtractError {
    fn from(e: zip::result::ZipError) -> Self {
        ExtractError::Failed(e.to_string())
    }
}

impl From<quick_xml::Error> for ExtractError {
    fn from(e: quick_xml::Error) -> Self {
        ExtractError::Failed(e.to_string())
    }
}

pub fn kind_for(path: &Path) -> DocKind {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "pdf" => DocKind::Pdf,
        "xlsx" | "xls" | "ods" | "xlsb" => DocKind::Spreadsheet,
        "docx" => DocKind::Docx,
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" | "gif" => DocKind::Image,
        "txt" | "md" | "json" | "csv" | "tsv" | "yaml" | "yml" | "toml" | "rs" | "ts" | "tsx"
        | "js" | "jsx" | "py" | "go" | "java" | "c" | "cpp" | "h" | "hpp" | "cs" | "rb" | "php"
        | "swift" | "kt" | "html" | "htm" | "css" | "scss" | "xml" | "sql" | "sh" | "bat"
        | "ps1" | "log" | "ini" | "cfg" => DocKind::Text,
        _ => DocKind::Unknown,
    }
}

/// Extract a document to plain text + markdown.
pub fn extract(path: &Path) -> Result<Extracted, ExtractError> {
    let kind = kind_for(path);
    match kind {
        DocKind::Pdf => extract_pdf(path),
        DocKind::Spreadsheet => extract_spreadsheet(path),
        DocKind::Docx => extract_docx(path),
        DocKind::Text => {
            let text = std::fs::read_to_string(path)?;
            Ok(Extracted {
                kind,
                markdown: text.clone(),
                text,
                pages: None,
            })
        }
        DocKind::Image => {
            #[cfg(feature = "ocr")]
            {
                let models = std::env::var("KINDRIVE_OCR_MODELS")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|_| path.parent().unwrap_or(Path::new(".")).to_path_buf());
                let text = ocr_image(path, &models)?;
                Ok(Extracted {
                    kind: DocKind::Image,
                    markdown: text.clone(),
                    text,
                    pages: None,
                })
            }
            #[cfg(not(feature = "ocr"))]
            {
                Err(ExtractError::Unsupported(
                    "image OCR disabled (build with --features ocr)".into(),
                ))
            }
        }
        DocKind::Unknown => Err(ExtractError::Unsupported(
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("?")
                .to_string(),
        )),
    }
}

#[cfg(feature = "pdf-layout")]
fn extract_pdf(path: &Path) -> Result<Extracted, ExtractError> {
    match pdf_inspector::process_pdf(path) {
        Ok(result) => {
            let markdown = result.markdown.clone().unwrap_or_default();
            if markdown.trim().is_empty() {
                let basic = extract_pdf_basic(path)?;
                if basic.text.trim().is_empty() {
                    return Err(ExtractError::ScannedPdf);
                }
                return Ok(basic);
            }
            Ok(Extracted {
                kind: DocKind::Pdf,
                text: markdown.clone(),
                markdown,
                pages: Some(result.page_count as usize),
            })
        }
        Err(_) => extract_pdf_basic(path),
    }
}

#[cfg(not(feature = "pdf-layout"))]
fn extract_pdf(path: &Path) -> Result<Extracted, ExtractError> {
    extract_pdf_basic(path)
}

fn extract_pdf_basic(path: &Path) -> Result<Extracted, ExtractError> {
    let text = pdf_extract::extract_text(path)
        .map_err(|e| ExtractError::Failed(format!("pdf: {e}")))?;
    let pages = text.matches('\u{000C}').count().max(1);
    let cleaned = text.replace('\u{000C}', "\n\n---\n\n");
    Ok(Extracted {
        kind: DocKind::Pdf,
        markdown: cleaned.clone(),
        text,
        pages: Some(pages),
    })
}

#[cfg(feature = "ocr")]
pub fn ocr_image(path: &Path, models_dir: &Path) -> Result<String, ExtractError> {
    // Models: text-detection.onnx and text-recognition.onnx (or .rten).
    let det_path = pick_model(models_dir, "text-detection");
    let rec_path = pick_model(models_dir, "text-recognition");
    if !det_path.exists() || !rec_path.exists() {
        return Err(ExtractError::OcrModelsMissing);
    }
    let det = rten::Model::load_file(&det_path)
        .map_err(|e| ExtractError::Failed(format!("ocr detection model: {e}")))?;
    let rec = rten::Model::load_file(&rec_path)
        .map_err(|e| ExtractError::Failed(format!("ocr recognition model: {e}")))?;
    let engine = ocrs::OcrEngine::new(ocrs::OcrEngineParams {
        detection_model: Some(det),
        recognition_model: Some(rec),
        ..Default::default()
    })
    .map_err(|e| ExtractError::Failed(format!("ocr engine: {e}")))?;

    let img = image::open(path).map_err(|e| ExtractError::Failed(format!("image: {e}")))?;
    let rgb = img.into_rgb8();
    let source = ocrs::ImageSource::from_bytes(rgb.as_raw(), rgb.dimensions())
        .map_err(|e| ExtractError::Failed(format!("image source: {e}")))?;
    let input = engine
        .prepare_input(source)
        .map_err(|e| ExtractError::Failed(format!("ocr input: {e}")))?;
    let text = engine
        .get_text(&input)
        .map_err(|e| ExtractError::Failed(format!("ocr: {e}")))?;
    Ok(text)
}

#[cfg(feature = "ocr")]
fn pick_model(dir: &Path, stem: &str) -> std::path::PathBuf {
    for ext in ["onnx", "rten"] {
        let p = dir.join(format!("{stem}.{ext}"));
        if p.exists() {
            return p;
        }
    }
    dir.join(format!("{stem}.onnx"))
}

fn extract_spreadsheet(path: &Path) -> Result<Extracted, ExtractError> {
    use calamine::{open_workbook_auto, Reader};

    let mut workbook = open_workbook_auto(path)
        .map_err(|e| ExtractError::Failed(format!("spreadsheet: {e}")))?;
    let mut text = String::new();
    let mut markdown = String::new();

    for sheet_name in workbook.sheet_names().to_owned() {
        if let Ok(range) = workbook.worksheet_range(&sheet_name) {
            text.push_str(&format!("## {}\n", sheet_name));
            markdown.push_str(&format!("## {}\n\n", sheet_name));
            let rows: Vec<Vec<String>> = range
                .rows()
                .map(|r| r.iter().map(|c| c.to_string()).collect())
                .collect();
            if rows.is_empty() {
                continue;
            }
            // Markdown table (cap at 200 rows to keep context sane).
            let header = &rows[0];
            markdown.push_str("| ");
            markdown.push_str(&header.join(" | "));
            markdown.push_str(" |\n|");
            for _ in header {
                markdown.push_str(" --- |");
            }
            markdown.push('\n');
            for row in rows.iter().skip(1).take(200) {
                markdown.push_str("| ");
                markdown.push_str(&row.join(" | "));
                markdown.push_str(" |\n");
            }
            markdown.push('\n');
            for row in &rows {
                text.push_str(&row.join("\t"));
                text.push('\n');
            }
            text.push('\n');
        }
    }

    Ok(Extracted {
        kind: DocKind::Spreadsheet,
        text,
        markdown,
        pages: None,
    })
}

fn extract_docx(path: &Path) -> Result<Extracted, ExtractError> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut xml = String::new();
    {
        let mut doc = archive.by_name("word/document.xml")?;
        doc.read_to_string(&mut xml)?;
    }
    let (text, markdown) = docx_xml_to_text(&xml)?;
    Ok(Extracted {
        kind: DocKind::Docx,
        text,
        markdown,
        pages: None,
    })
}

fn docx_xml_to_text(xml: &str) -> Result<(String, String), ExtractError> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut text = String::new();
    let mut markdown = String::new();
    let mut in_text = false;
    let mut in_heading = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name();
                match name.as_ref() {
                    b"w:t" => in_text = true,
                    b"w:pStyle" => {
                        // Detect heading styles; keep simple.
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"w:val" {
                                let val = String::from_utf8_lossy(&attr.value).to_lowercase();
                                if val.contains("heading") || val.starts_with("title") {
                                    in_heading = true;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"w:t" => in_text = false,
                b"w:p" => {
                    text.push('\n');
                    if in_heading {
                        markdown.push_str("\n## ");
                        in_heading = false;
                    }
                    markdown.push('\n');
                }
                b"w:tab" => {
                    text.push('\t');
                    markdown.push('\t');
                }
                _ => {}
            },
            Ok(Event::Text(e)) => {
                if in_text {
                    let t = e.unescape().map_err(|e| ExtractError::Failed(e.to_string()))?;
                    text.push_str(&t);
                    markdown.push_str(&t);
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ExtractError::Failed(e.to_string())),
            _ => {}
        }
    }

    // Collapse excessive blank lines.
    let collapse = |s: &str| -> String {
        let mut out = String::new();
        let mut blank = 0;
        for line in s.lines() {
            if line.trim().is_empty() {
                blank += 1;
                if blank <= 1 {
                    out.push('\n');
                }
            } else {
                blank = 0;
                out.push_str(line);
                out.push('\n');
            }
        }
        out.trim().to_string()
    };

    Ok((collapse(&text), collapse(&markdown)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_detection() {
        assert_eq!(kind_for(Path::new("a.pdf")), DocKind::Pdf);
        assert_eq!(kind_for(Path::new("a.xlsx")), DocKind::Spreadsheet);
        assert_eq!(kind_for(Path::new("a.docx")), DocKind::Docx);
        assert_eq!(kind_for(Path::new("a.rs")), DocKind::Text);
        assert_eq!(kind_for(Path::new("a.exe")), DocKind::Unknown);
    }

    #[test]
    fn docx_xml_roundtrip() {
        let xml = r#"<w:document><w:body><w:p><w:r><w:t>Hello</w:t></w:r><w:r><w:t> World</w:t></w:r></w:p><w:p><w:r><w:t>Second</w:t></w:r></w:p></w:body></w:document>"#;
        let (text, md) = docx_xml_to_text(xml).unwrap();
        assert!(text.contains("Hello World"));
        assert!(md.contains("Second"));
    }

    #[test]
    fn text_extraction() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.txt");
        std::fs::write(&p, "hello").unwrap();
        let e = extract(&p).unwrap();
        assert_eq!(e.text, "hello");
    }
}
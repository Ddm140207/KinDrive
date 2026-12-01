# Document extraction in KinDrive

Goal: read PDF, Excel, Word and images locally, with pure-Rust backends when
possible (no external binaries, small footprint, works on a "potato").

## Implemented (`kin_extract`)

| Format | Crate | Output | Notes |
|---|---|---|---|
| PDF (layout) | `pdf-inspector` 1.x | Markdown with headings/tables | Pure Rust (`lopdf`), default feature `pdf-layout`. Detects scanned pages. |
| PDF (fallback) | `pdf-extract` 0.7 | text + markdown | Pure Rust, used when layout extraction yields nothing. |
| XLSX/XLS/ODS/XLSB | `calamine` 0.39 | markdown table + TSV text | Pure Rust, fast, small. |
| DOCX | `zip` + `quick-xml` | text + markdown | Pure Rust, extracts `word/document.xml`. |
| Images | `ocrs` 0.14 (opt-in) | plain text | Pure Rust ONNX/RTen OCR. Feature `ocr`; needs models. |
| Text/code | std | text | Direct UTF-8 read. |

Enable OCR at build time:

```sh
cargo tauri build --features ocr
```

Then download the models onto the USB:

```powershell
.\Code\scripts\download_ocr_models.ps1 -Root D:\KinDrive\KinDriveData
```

and point the runtime at them:

```sh
set KINDRIVE_OCR_MODELS=D:\KinDrive\KinDriveData\models\ocr
```

`kin_extract::extract(path)` returns `Extracted { kind, text, markdown, pages }`.
The Tauri command `extract_file(path)` exposes it to the UI; attachments are
extracted automatically before being sent to the model.

## Better PDF options (evaluated)

| Crate | Type | Strength | Cost |
|---|---|---|---|
| `pdf-extract` | pure Rust | simple, tiny | no layout/columns |
| `pdf-inspector` (Firecrawl) | pure Rust (`lopdf`) | Markdown, headings/tables, detects scanned vs text | newer |
| `unpdf` | pure Rust | Markdown/JSON, tables, CJK/RTL, encrypted PDFs | new (2026) |
| `pdfium-render` | native DLL | best layout accuracy | ships PDFium (~10 MB) |
| `pdf2md` | pdfium | PDF → Markdown with tables/figures | requires PDFium |

Recommendation for KinDrive: keep `pdf-extract` as the default (zero native deps),
and add `pdf-inspector` behind a feature flag for layout-aware Markdown. Offer
`pdfium-render` as an optional "high accuracy" backend for users who can ship the
PDFium DLL.

## OCR (images → text)

| Crate | Type | Languages | Layout |
|---|---|---|---|
| `ocrs` | pure Rust (RTen/ONNX) | Latin only | lines, not tables |
| `oar-ocr` | ONNX Runtime (PP-OCRv6) | many (incl. Spanish) | tables, formulas, layout, VLM |
| `tesseract`/`leptess` | native Tesseract | 100+ | no layout |

Recommendation:
- **Low-end / offline**: `ocrs` (models ~20 MB, pure Rust).
- **Best accuracy / Spanish + tables**: `oar-ocr` (needs ONNX Runtime ~30 MB,
  models auto-download). Good for "identify shapes and convert to text".
- `tesseract` only if the user already has it installed.

## Markdown output

For spreadsheets we emit GitHub-flavored pipe tables (capped at 200 rows).
For DOCX we emit paragraphs with `##` headings when the style is a heading.
For PDF we emit paragraphs separated by `---` per page.

## Roadmap

- [x] PDF text, XLSX, DOCX, plain text.
- [ ] `pdf-inspector` feature flag for layout-aware PDF Markdown.
- [ ] `ocrs` feature flag for image OCR.
- [ ] `oar-ocr` feature flag for Spanish OCR + table structure.
- [ ] Cache extracted text next to the original file to avoid re-parsing.

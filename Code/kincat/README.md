# KinCat.V1 — pipeline

Objetivo: un modelo pequeño, rápido y preciso para KinDrive, apoyado por una
base de conocimiento interna (RAG).

## Estado

| Paso | Estado |
|---|---|
| Datasets gratuitos descargados (HumanEval, MBPP, GSM8K, AQuA) | Hecho |
| Script de teacher responses (Gemini) | Hecho (`scripts/generate_teacher.py`) |
| Generación real con frontier | **Hecha por el asistente (muestra)**: `data/teacher_manual.jsonl` con 20 respuestas de alta calidad (HumanEval, MBPP, GSM8K, AQuA). La API Gemini devuelve `402` y Vertex `404` en `mako-516122`, así que la generación masiva por API queda pendiente de habilitar créditos/Model Garden. |
| Fine-tuning LoRA | Script listo (`scripts/finetune_lora.py`) |
| Evaluación local | Script listo (`scripts/evaluate.py`) |
| RAG interno | Implementado en Rust (`search_knowledge`, `kindrive-cli ingest/search`) |

## 1. Datasets

En `data/`:

- `HumanEval.jsonl.gz` — 164 problemas de código con tests.
- `mbpp.jsonl` — ~1000 problemas de Python.
- `gsm8k_test.jsonl` — ~1300 problemas de matemáticas.
- `AQuA_test.json` — 254 problemas de razonamiento con opción múltiple.

Todos son gratuitos y abiertos.

## 2. Teacher responses

```bash
set GEMINI_API_KEY=...
python scripts/generate_teacher.py --limit 200 --per-source 50
```

Salida: `data/teacher.jsonl` con `{source, id, prompt, response}`.

> **Nota:** para usar Gemini necesitas créditos en AI Studio
> (<https://ai.studio/projects>) o habilitar los modelos de Gemini en Vertex AI
> (Model Garden) para tu proyecto. El pipeline está listo para cuando haya
> créditos.

### Muestra generada por el asistente

`data/teacher_manual.jsonl` contiene 20 respuestas de alta calidad escritas
directamente por el asistente (no por una API), cubriendo:

- 5 HumanEval (código con tests)
- 5 MBPP (funciones Python)
- 5 GSM8K (matemáticas paso a paso)
- 5 AQuA (razonamiento con opción múltiple)

Se generan con `scripts/merge_manual.py` a partir de `samples.json` y
`manual_responses.json`. Sirve para validar el pipeline; para un fine-tune real
hacen falta cientos o miles de ejemplos.

## 3. Fine-tuning LoRA

Recomendado en Colab (T4 gratis) o Vertex AI custom job (T4 ~$0.35/h).

```bash
pip install "transformers>=4.45" peft trl datasets accelerate bitsandbytes
python scripts/finetune_lora.py --data data/teacher.jsonl \
    --base Qwen/Qwen2.5-1.5B-Instruct --out out/kincat-lora
```

Luego merge + GGUF:

```bash
python -m peft.merge Qwen/Qwen2.5-1.5B-Instruct out/kincat-lora out/kincat-merged
python llama.cpp/convert_hf_to_gguf.py out/kincat-merged --outfile out/kincat-v1.gguf
```

Copia `kincat-v1.gguf` a `KinDriveData/models/` y selecciónalo en Settings.

## 4. Evaluación

```bash
python scripts/evaluate.py --model out/kincat-v1.gguf --llama-cli llama-cli \
    --bench humaneval --limit 20
python scripts/evaluate.py --model out/kincat-v1.gguf --llama-cli llama-cli \
    --bench gsm8k --limit 50
```

Mide `pass@1` en HumanEval y exact-match en GSM8K. Compara antes/después.

## 5. Base de conocimiento (RAG)

KinDrive ya incluye una base de conocimiento en SQLite + FTS5:

```bash
# Ingerir documentación, apuntes, CSV exportados, etc.
kindrive-cli ingest ./docs
kindrive-cli ingest ./knowledge/rust-book.md

# Buscar
kindrive-cli search "borrow checker lifetime" --limit 5
```

El agente puede usar la herramienta `search_knowledge` durante una tarea.

### Ideas de fuentes gratuitas

- Documentación oficial de Rust, Python, TypeScript.
- Recetas y patrones de código (Awesome lists).
- StackOverflow (dump abierto) filtrado por preguntas de programación.
- Libros abiertos (Rust Book, Python docs).
- El propio `docs/` del proyecto.

## Presupuesto

| Item | Coste |
|---|---|
| Datasets | $0 |
| Teacher (Gemini Flash) | ~$0.10 por 1000 respuestas cortas |
| Fine-tune LoRA (T4, 2h) | ~$0.70 |
| Evaluación | $0 (local) |
| **Total** | **< $2** |

Muy por debajo del límite de $20.

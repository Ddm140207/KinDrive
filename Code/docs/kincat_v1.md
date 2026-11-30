# KinCat.V1 — Roadmap

## Vision
KinCat.V1 is a lightweight daily-driver model for KinDrive, designed to run
on low-end hardware (even "potato" PCs). It should handle simple conversations,
basic code questions, and quick tool calls.

## Strategy: Agent-level MoE (not weight-level)
Qwen2.5-Coder-7B and Nemotron-3.5-Bolt-E4B have **incompatible architectures**
(different hidden sizes, tokenizers, attention patterns). Merging their weights
directly is not possible.

Instead, KinCat.V1 will be an **agent-level MoE**:
- KinDrive already supports multiple models (Qwen + Nemotron).
- The agent selects the best model per task:
  - Qwen2.5-Coder-7B → complex code tasks.
  - Nemotron-3.5-Bolt-E4B → fast chat, tool use.
  - KinCat.V1 (future) → instant responses on low-end hardware.

## Distillation plan (future)
1. Generate training data: query both models on coding problems.
2. Fine-tune a small base model (SmolLM2-1.7B or Qwen2.5-1.5B) with LoRA.
3. Export to GGUF, quantize to Q4.
4. Target: ~1GB on disk, ~30-50 t/s on CPU.

## Budget
- Data generation: ~$4-5 (cloud T4, 10h)
- Fine-tuning: ~$4 (cloud A100, 2h)
- Total: ~$20

## Status
- [x] Multi-model support in config (model_file + extra_models)
- [x] Model selector in UI
- [x] Nemotron downloaded to USB
- [ ] Training data generation script
- [ ] Fine-tuning pipeline
- [ ] KinCat.V1 GGUF
- [ ] Integration into KinDrive

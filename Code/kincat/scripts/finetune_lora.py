#!/usr/bin/env python3
"""
KinCat.V1 LoRA fine-tuning.

Runs on a free/cheap GPU (Colab T4 or a Vertex AI custom job).

Install:
    pip install "transformers>=4.45" peft trl datasets accelerate bitsandbytes

Data: JSONL with {"prompt": "...", "response": "..."} (output of generate_teacher.py).

Usage:
    python finetune_lora.py --data ../data/teacher.jsonl \
        --base Qwen/Qwen2.5-1.5B-Instruct --out ../out/kincat-lora
"""
import argparse
import json
import os

import torch
from datasets import Dataset
from peft import LoraConfig, get_peft_model, prepare_model_for_kbit_training
from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig
from trl import SFTConfig, SFTTrainer


def load_jsonl(path):
    rows = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            text = (
                f"<|im_start|>system\nYou are KinCat, a concise coding assistant.<|im_end|>\n"
                f"<|im_start|>user\n{r['prompt']}<|im_end|>\n"
                f"<|im_start|>assistant\n{r['response']}<|im_end|>"
            )
            rows.append({"text": text})
    return Dataset.from_list(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--base", default="Qwen/Qwen2.5-1.5B-Instruct")
    ap.add_argument("--out", default="kincat-lora")
    ap.add_argument("--epochs", type=float, default=2)
    ap.add_argument("--lr", type=float, default=2e-4)
    ap.add_argument("--batch", type=int, default=2)
    ap.add_argument("--grad-accum", type=int, default=4)
    ap.add_argument("--max-seq", type=int, default=1024)
    args = ap.parse_args()

    tokenizer = AutoTokenizer.from_pretrained(args.base, trust_remote_code=True)
    if tokenizer.pad_token is None:
        tokenizer.pad_token = tokenizer.eos_token

    bnb = BitsAndBytesConfig(
        load_in_4bit=True,
        bnb_4bit_quant_type="nf4",
        bnb_4bit_compute_dtype=torch.float16,
        bnb_4bit_use_double_quant=True,
    )
    model = AutoModelForCausalLM.from_pretrained(
        args.base, quantization_config=bnb, device_map="auto", trust_remote_code=True
    )
    model = prepare_model_for_kbit_training(model)
    model = get_peft_model(
        model,
        LoraConfig(
            r=16,
            lora_alpha=32,
            lora_dropout=0.05,
            bias="none",
            task_type="CAUSAL_LM",
            target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"],
        ),
    )

    ds = load_jsonl(args.data)
    cfg = SFTConfig(
        output_dir=args.out,
        num_train_epochs=args.epochs,
        per_device_train_batch_size=args.batch,
        gradient_accumulation_steps=args.grad_accum,
        learning_rate=args.lr,
        logging_steps=10,
        save_strategy="epoch",
        max_seq_length=args.max_seq,
        dataset_text_field="text",
        packing=False,
        report_to="none",
    )
    trainer = SFTTrainer(model=model, train_dataset=ds, args=cfg)
    trainer.train()
    trainer.save_model(args.out)
    tokenizer.save_pretrained(args.out)
    print(f"Saved LoRA adapter to {args.out}")
    print("Next: merge the adapter and export to GGUF:")
    print(f"  python -m peft.merge {args.base} {args.out} ../out/kincat-merged")
    print("  llama.cpp/convert_hf_to_gguf.py ../out/kincat-merged --outfile ../out/kincat-v1.gguf")


if __name__ == "__main__":
    main()

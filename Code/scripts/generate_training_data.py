#!/usr/bin/env python3
"""
Generate training data for KinCat.V1 distillation.

For each coding problem, query Qwen2.5-Coder-7B and Nemotron-3.5-Bolt-E4B
and store (problem, response_qwen, response_nemotron).

Usage:
    python generate_training_data.py --problems problems.jsonl --output data.jsonl --models-dir /path/to/models
"""
import argparse, json, subprocess, os, sys

def run_llama(binary, model, prompt, max_tokens=512, temp=0.7):
    cmd = [binary, "-m", model, "-p", prompt, "-n", str(max_tokens),
           "--temp", str(temp), "--single-turn", "--simple-io",
           "--no-display-prompt", "--no-perf", "--log-disable"]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
    return r.stdout.strip()

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--problems", required=True)
    ap.add_argument("--output", required=True)
    ap.add_argument("--models-dir", required=True)
    ap.add_argument("--llama-bin", default="llama-cli")
    args = ap.parse_args()

    qwen = os.path.join(args.models_dir, "Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf")
    nemotron = os.path.join(args.models_dir, "Nemotron-3.5-Bolt-E4B-UD-Q4_K_XL.gguf")

    with open(args.problems) as f, open(args.output, "a") as out:
        for line in f:
            prob = json.loads(line)
            prompt = prob.get("prompt", prob.get("problem", ""))
            sys_prompt = "You are a coding assistant. Solve the problem concisely."
            full = f"{sys_prompt}\n\n{prompt}"
            try:
                r_qwen = run_llama(args.llama_bin, qwen, full)
                r_nem = run_llama(args.llama_bin, nemotron, full)
            except Exception as e:
                print(f"Error: {e}", file=sys.stderr)
                continue
            rec = {
                "problem": prompt,
                "qwen": r_qwen,
                "nemotron": r_nem,
            }
            out.write(json.dumps(rec) + "\n")
            out.flush()
            print(f"Generated: {prompt[:60]}...")

if __name__ == "__main__":
    main()

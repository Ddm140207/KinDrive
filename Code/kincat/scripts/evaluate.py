#!/usr/bin/env python3
"""
Local evaluation for KinCat / any GGUF model.

- HumanEval: pass@1 by executing the generated function against the tests.
- GSM8K: exact-match of the final numeric answer.

Usage:
    python evaluate.py --model ../out/kincat-v1.gguf --llama-cli llama-cli \
        --bench humaneval --limit 20
"""
import argparse
import gzip
import json
import os
import re
import subprocess
import sys
import tempfile
import textwrap


def run_model(binary, model, prompt, max_tokens=768, timeout=300):
    cmd = [
        binary, "-m", model, "-p", prompt, "-n", str(max_tokens),
        "--temp", "0", "--single-turn", "--simple-io",
        "--no-display-prompt", "--no-perf", "--log-disable",
    ]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    out = r.stdout
    # Drop echoed prompt if present.
    if prompt in out:
        out = out.split(prompt, 1)[1]
    return out.strip()


def extract_code(text, entry_point):
    # Prefer fenced code.
    m = re.search(r"```(?:python)?\n(.*?)```", text, re.S)
    code = m.group(1) if m else text
    # Keep from def entry_point onward if present.
    idx = code.find(f"def {entry_point}")
    if idx >= 0:
        code = code[idx:]
    return code


def humaneval(binary, model, data_dir, limit):
    path = os.path.join(data_dir, "HumanEval.jsonl.gz")
    problems = []
    with gzip.open(path, "rt", encoding="utf-8") as f:
        for line in f:
            problems.append(json.loads(line))
    passed = 0
    total = 0
    for p in problems[:limit]:
        total += 1
        prompt = p["prompt"] + "\n# Complete the function. Return only the Python code."
        try:
            text = run_model(binary, model, prompt)
            code = extract_code(text, p["entry_point"])
            full = p["prompt"] + "\n" + code + "\n\n" + p["test"] + "\n\ncheck(" + p["entry_point"] + ")\n"
            with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False, encoding="utf-8") as tf:
                tf.write(full)
                tmp = tf.name
            try:
                r = subprocess.run([sys.executable, tmp], capture_output=True, text=True, timeout=20)
                ok = r.returncode == 0
            except subprocess.TimeoutExpired:
                ok = False
            finally:
                os.unlink(tmp)
            passed += int(ok)
            print(f"{p['task_id']}: {'PASS' if ok else 'FAIL'}")
        except Exception as e:
            print(f"{p['task_id']}: ERROR {e}")
    print(f"\nHumanEval pass@1: {passed}/{total} = {passed/max(total,1):.2%}")
    return passed, total


def gsm8k(binary, model, data_dir, limit):
    path = os.path.join(data_dir, "gsm8k_test.jsonl")
    passed = 0
    total = 0
    with open(path, encoding="utf-8") as f:
        for line in f:
            if total >= limit:
                break
            rec = json.loads(line)
            total += 1
            prompt = rec["question"] + "\n\nSolve step by step and end with 'Answer: <number>'."
            try:
                text = run_model(binary, model, prompt)
                m = re.search(r"Answer:\s*([-0-9.,]+)", text)
                pred = m.group(1).replace(",", "").rstrip(".") if m else ""
                gold = rec["answer"].split("####")[-1].strip().replace(",", "")
                ok = pred == gold
                passed += int(ok)
                print(f"#{total}: {'PASS' if ok else 'FAIL'} (pred={pred}, gold={gold})")
            except Exception as e:
                print(f"#{total}: ERROR {e}")
    print(f"\nGSM8K exact match: {passed}/{total} = {passed/max(total,1):.2%}")
    return passed, total


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True)
    ap.add_argument("--llama-cli", default="llama-cli")
    ap.add_argument("--data", default=os.path.join(os.path.dirname(__file__), "..", "data"))
    ap.add_argument("--bench", choices=["humaneval", "gsm8k"], default="humaneval")
    ap.add_argument("--limit", type=int, default=20)
    args = ap.parse_args()
    if args.bench == "humaneval":
        humaneval(args.llama_cli, args.model, args.data, args.limit)
    else:
        gsm8k(args.llama_cli, args.model, args.data, args.limit)


if __name__ == "__main__":
    main()

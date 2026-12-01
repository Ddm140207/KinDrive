#!/usr/bin/env python3
"""Merge assistant-written responses with the sampled prompts into teacher JSONL."""
import json
import os
import sys

base = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
samples_path = os.path.join(base, "samples.json")
resp_path = os.path.join(base, "manual_responses.json")
out_path = os.path.join(base, "data", "teacher_manual.jsonl")

with open(samples_path, encoding="utf-8") as f:
    samples = json.load(f)
with open(resp_path, encoding="utf-8") as f:
    responses = json.load(f)

written = 0
missing = []
with open(out_path, "w", encoding="utf-8") as out:
    for s in samples:
        key = f"{s['source']}/{s['id']}"
        resp = responses.get(key)
        if not resp:
            missing.append(key)
            continue
        out.write(json.dumps({"source": s["source"], "id": s["id"], "prompt": s["prompt"], "response": resp}, ensure_ascii=False) + "\n")
        written += 1

print(f"Wrote {written} records to {out_path}")
if missing:
    print("Missing responses for:", ", ".join(missing))
    sys.exit(1)

#!/usr/bin/env python3
"""
Generate teacher responses for KinCat.V1 using Gemini (Vertex / AI Studio).

Reads the open datasets in ../data, asks Gemini, and writes JSONL records:
    {"source": "...", "id": "...", "prompt": "...", "response": "..."}

Usage:
    set GEMINI_API_KEY=...
    python generate_teacher.py --limit 50 --out ../data/teacher_sample.jsonl
"""
import argparse
import gzip
import json
import os
import sys
import time
import urllib.error
import urllib.request

API_KEY = os.environ.get("GEMINI_API_KEY", "")
MODEL = os.environ.get("GEMINI_MODEL", "gemini-2.5-flash")
BASE = "https://generativelanguage.googleapis.com/v1beta/models"

SYSTEM = (
    "You are an expert software engineer and reasoning tutor. "
    "Answer precisely. For code, provide complete, runnable solutions. "
    "For multiple choice, give the final answer and a short justification. "
    "For math word problems, show the reasoning step by step and end with 'Answer: <value>'."
)


def ask(prompt: str, max_tokens: int = 1200) -> str:
    if not API_KEY:
        raise SystemExit("GEMINI_API_KEY is not set")
    url = f"{BASE}/{MODEL}:generateContent?key={API_KEY}"
    body = {
        "systemInstruction": {"parts": [{"text": SYSTEM}]},
        "contents": [{"role": "user", "parts": [{"text": prompt}]}],
        "generationConfig": {"maxOutputTokens": max_tokens, "temperature": 0.2},
    }
    req = urllib.request.Request(
        url,
        data=json.dumps(body).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    for attempt in range(5):
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                data = json.load(r)
            cands = data.get("candidates") or []
            if not cands:
                return ""
            parts = cands[0].get("content", {}).get("parts", [])
            return "".join(p.get("text", "") for p in parts).strip()
        except urllib.error.HTTPError as e:
            if e.code in (429, 500, 503):
                time.sleep(2 ** attempt)
                continue
            raise
    return ""


def load_humaneval(path):
    with gzip.open(path, "rt", encoding="utf-8") as f:
        for line in f:
            rec = json.loads(line)
            yield rec["task_id"], rec["prompt"], "codeparrot/humaneval"


def load_mbpp(path):
    with open(path, encoding="utf-8") as f:
        for line in f:
            rec = json.loads(line)
            prompt = rec.get("text", "") + "\n\nWrite the Python function."
            yield str(rec.get("task_id")), prompt, "mbpp"


def load_gsm8k(path):
    with open(path, encoding="utf-8") as f:
        for i, line in enumerate(f):
            rec = json.loads(line)
            yield str(i), rec["question"], "gsm8k"


def load_aqua(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    for i, rec in enumerate(data):
        opts = "\n".join(f"{c}. {t}" for c, t in zip("ABCDE", rec["options"]))
        prompt = f"{rec['question']}\n\nOptions:\n{opts}\n\nReply with the correct option letter and a short reason."
        yield str(i), prompt, "aqua"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", default=os.path.join(os.path.dirname(__file__), "..", "data"))
    ap.add_argument("--out", default=os.path.join(os.path.dirname(__file__), "..", "data", "teacher.jsonl"))
    ap.add_argument("--limit", type=int, default=50)
    ap.add_argument("--per-source", type=int, default=0, help="max items per dataset (0 = all up to limit)")
    args = ap.parse_args()

    sources = []
    d = args.data
    if os.path.exists(os.path.join(d, "HumanEval.jsonl.gz")):
        sources.append(("humaneval", load_humaneval(os.path.join(d, "HumanEval.jsonl.gz"))))
    if os.path.exists(os.path.join(d, "mbpp.jsonl")):
        sources.append(("mbpp", load_mbpp(os.path.join(d, "mbpp.jsonl"))))
    if os.path.exists(os.path.join(d, "gsm8k_test.jsonl")):
        sources.append(("gsm8k", load_gsm8k(os.path.join(d, "gsm8k_test.jsonl"))))
    if os.path.exists(os.path.join(d, "AQuA_test.json")):
        sources.append(("aqua", load_aqua(os.path.join(d, "AQuA_test.json"))))

    if not sources:
        raise SystemExit("No datasets found in " + d)

    total = 0
    with open(args.out, "a", encoding="utf-8") as out:
        per = args.per_source or max(1, args.limit // len(sources))
        for name, gen in sources:
            count = 0
            for rid, prompt, src in gen:
                if count >= per or total >= args.limit:
                    break
                print(f"[{name}] {rid} ...", flush=True)
                try:
                    resp = ask(prompt)
                except Exception as e:
                    print(f"  error: {e}", file=sys.stderr)
                    continue
                if not resp:
                    continue
                out.write(json.dumps({"source": src, "id": rid, "prompt": prompt, "response": resp}, ensure_ascii=False) + "\n")
                out.flush()
                count += 1
                total += 1
            if total >= args.limit:
                break
    print(f"Wrote {total} records to {args.out}")


if __name__ == "__main__":
    main()

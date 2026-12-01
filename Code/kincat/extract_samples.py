import gzip, json, os
d = "data"
out = []
with gzip.open(os.path.join(d,"HumanEval.jsonl.gz"),"rt",encoding="utf-8") as f:
    for i,line in enumerate(f):
        if i>=5: break
        r=json.loads(line); out.append({"source":"humaneval","id":r["task_id"],"prompt":r["prompt"]})
with open(os.path.join(d,"mbpp.jsonl"),encoding="utf-8") as f:
    n=0
    for line in f:
        r=json.loads(line)
        out.append({"source":"mbpp","id":str(r["task_id"]),"prompt":r["text"]}); n+=1
        if n>=5: break
with open(os.path.join(d,"gsm8k_test.jsonl"),encoding="utf-8") as f:
    for i,line in enumerate(f):
        if i>=5: break
        r=json.loads(line); out.append({"source":"gsm8k","id":str(i),"prompt":r["question"]})
with open(os.path.join(d,"AQuA_test.json"),encoding="utf-8") as f:
    for i,line in enumerate(f):
        if i>=5: break
        r=json.loads(line)
        opts="\n".join(f"{c}. {t}" for c,t in zip("ABCDE",r["options"]))
        out.append({"source":"aqua","id":str(i),"prompt":r["question"]+"\n\nOptions:\n"+opts})
with open("samples.json","w",encoding="utf-8") as f:
    json.dump(out,f,ensure_ascii=False,indent=1)
print("wrote", len(out))

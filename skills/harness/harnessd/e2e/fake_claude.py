#!/usr/bin/env python3
"""Imita `claude -p --output-format stream-json`. Comportamento lido de $FAKE_DIR/plan.json por número da chamada."""
import json, os, sys, time, subprocess
d = os.environ.get("FAKE_DIR", os.getcwd())
args = sys.argv[1:]
prompt = sys.stdin.read()
calls = os.path.join(d, "calls.jsonl")
n = sum(1 for _ in open(calls)) if os.path.exists(calls) else 0
role = "avaliador" if "dontAsk" in args else "executor"
with open(calls, "a") as f:
    f.write(json.dumps({"n": n, "role": role, "args": args, "resume_env": os.environ.get("CLAUDE_CODE_RESUME_INTERRUPTED_TURN"), "prompt": prompt}) + "\n")
plan = json.load(open(os.path.join(d, "plan.json")))
b = plan[n] if n < len(plan) else plan[-1]
sid = b.get("sid", f"sess-{n}")
print(json.dumps({"type": "system", "subtype": "init", "session_id": sid}), flush=True)
if b.get("hang"):
    subprocess.Popen(["sleep", "300"])  # neto, para provar que a árvore inteira morre
    time.sleep(300)
time.sleep(b.get("sleep", 0))
if b.get("noresult"):
    sys.stderr.write("network error\n"); sys.exit(1)
if b.get("touch"):
    open(os.path.join(os.getcwd(), b["touch"]), "w").write("ok")
res = {"type": "result", "subtype": "success", "is_error": False, "session_id": sid,
       "result": b.get("text", "feito"), "total_cost_usd": b.get("cost", 0.1),
       "permission_denials": b.get("denials", []), "usage": {"input_tokens": 100, "cache_read_input_tokens": 50, "output_tokens": 20}}
if "structured" in b: res["structured_output"] = b["structured"]
print(json.dumps(res), flush=True)

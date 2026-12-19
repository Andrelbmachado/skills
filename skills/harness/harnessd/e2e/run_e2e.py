#!/usr/bin/env python3
"""Cenários ponta a ponta do harnessd com o claude falso."""
import json, os, shutil, signal, subprocess, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.path.abspath(sys.argv[1]); FAKE = os.path.join(HERE, "fake_claude.py")
OK = []; BAD = []

def setup(plan, tasks, extra=None):
    root = tempfile.mkdtemp(prefix="h-"); proj = os.path.join(root, "proj"); st = os.path.join(root, "state")
    os.makedirs(proj); os.makedirs(os.path.join(st, "instrucoes"))
    subprocess.run(["git", "init", "-q", st]); subprocess.run(["git", "init", "-q", proj])
    open(os.path.join(st, "instrucoes", "a.md"), "w").write("Termine o Ultra Blender.\n  Literal: \"aspas\" — ç")
    cfg = {"claude": FAKE, "heartbeat_s": 1, "task_timeout_min": 0.05, "eval_timeout_min": 0.05, "gate_timeout_min": 0.05,
           "backoff_base_s": 0, "retries": 2, "watchdog_margin_min": 0.05, "budget_sleep_s": 1,
           "projects": {"ultra-blender": {"dir": proj, "priority": 1, "commit": True}, "ultra-web": {"dir": proj, "priority": 2}},
           "routes": [{"tipo": "construir", "dificuldade": "media", "model": "sonnet", "effort": "medium"}],
           "evaluator": {"model": "opus", "effort": "medium"}}
    cfg.update(extra or {})
    json.dump(cfg, open(os.path.join(st, "harness.json"), "w"))
    base = {"projeto": "ultra-blender", "instrucao": "instrucoes/a.md", "tipo": "construir", "dificuldade": "media"}
    json.dump({"tasks": [{**base, **t} for t in tasks]}, open(os.path.join(st, "tasks.json"), "w"))
    json.dump(plan, open(os.path.join(proj, "plan.json"), "w"))
    os.environ["FAKE_DIR"] = proj
    return st, proj

def run(st, timeout=60):
    return subprocess.run([BIN, "run", st], capture_output=True, text=True, timeout=timeout)
def tasks(st): return {t["id"]: t for t in json.load(open(os.path.join(st, "tasks.json")))["tasks"]}
def calls(proj): return [json.loads(l) for l in open(os.path.join(proj, "calls.jsonl"))]
def lines(p): return [json.loads(l) for l in open(p)] if os.path.exists(p) else []
def check(name, cond, info=""):
    (OK if cond else BAD).append(name); print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  {info}"))

APPROVE = {"structured": {"aprovado": True, "defeitos": []}}
REJECT = {"structured": {"aprovado": False, "defeitos": ["arquivo x.py: falta Y"]}}

# 1. caminho feliz + verbatim + gravação
st, proj = setup([{"touch": "saida.txt"}, APPROVE], [{"id": "b1", "titulo": "Fazer a cena", "gate": "test -f saida.txt"}], {"metrics_csv": "/tmp/h-metrics-test/m.csv"})
shutil.rmtree("/tmp/h-metrics-test", ignore_errors=True)
run(st); t = tasks(st); c = calls(proj)
instr = open(os.path.join(st, "instrucoes", "a.md")).read()
check("feliz: aprovada", t["b1"]["status"] == "aprovada", t["b1"])
check("feliz: instrução verbatim no executor", instr in c[0]["prompt"])
check("feliz: instrução verbatim no avaliador", instr in c[1]["prompt"])
check("feliz: avaliador só leitura e outro modelo", "dontAsk" in c[1]["args"] and "opus" in c[1]["args"] and "--resume" not in c[1]["args"])
check("feliz: executor sem prompts de permissão", "--permission-prompts" in c[0]["args"] and "none" in c[0]["args"])
r = lines(os.path.join(st, "routing.jsonl"))
check("feliz: roteamento gravado", r and r[0]["modelo"] == "sonnet" and abs(r[0]["custo_usd"] - 0.2) < 1e-9, r)
log = subprocess.run(["git", "-C", st, "log", "--oneline"], capture_output=True, text=True).stdout
check("feliz: commit do estado", "b1 -> aprovada" in log, log)
plog = subprocess.run(["git", "-C", proj, "log", "--oneline"], capture_output=True, text=True).stdout
m = open("/tmp/h-metrics-test/m.csv").read().splitlines()
check("feliz: metrics.csv por etapa", len(m) == 3 and m[0].startswith("date,project") and ",150,20,170," in m[1] and "b1 avaliador" in m[2], m)
check("feliz: commit do projeto", "harness: Fazer a cena" in plog, plog)

# 2. reprovação 3x -> chama o André; reparo com feedback; escalonamento
st, proj = setup([{}, REJECT] * 3, [{"id": "b1", "titulo": "X"}])
run(st); t = tasks(st); c = calls(proj); r = lines(os.path.join(st, "routing.jsonl"))
check("reprova: precisa_andre após 3", t["b1"]["status"] == "precisa_andre" and t["b1"]["tentativas"] == 3, t["b1"])
check("reprova: feedback na tentativa seguinte", "falta Y" in c[2]["prompt"] and "REPROVADA" in c[2]["prompt"])
check("reprova: escala esforço e modelo", [(x["modelo"], x["esforco"]) for x in r] == [("sonnet", "medium"), ("sonnet", "high"), ("opus", "medium")], r)
check("reprova: pendencias.md", "falta Y" in open(os.path.join(st, "pendencias.md")).read())

# 3. gate falha -> não chama avaliador, feedback com saída do gate
st, proj = setup([{}, APPROVE], [{"id": "b1", "titulo": "X", "gate": "echo SAIDA-DO-TESTE; exit 3"}], {"max_repairs": 0})
run(st); t = tasks(st); c = calls(proj)
check("gate: reprovou sem avaliador", len(c) == 1 and t["b1"]["status"] == "precisa_andre", (len(c), t["b1"]["status"]))
check("gate: saída no feedback", "SAIDA-DO-TESTE" in (t["b1"]["feedback"] or ""))

# 4. queda de energia no meio: mata -9 depois do init; ao reiniciar retoma a mesma sessão
st, proj = setup([{"sid": "S-1", "sleep": 20}, {"sid": "S-1"}, APPROVE], [{"id": "b1", "titulo": "X"}], {"task_timeout_min": 1})
p = subprocess.Popen([BIN, "run", st], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
for _ in range(50):
    time.sleep(0.2)
    if tasks(st)["b1"].get("session_id") == "S-1": break
p.send_signal(signal.SIGKILL); p.wait()
subprocess.run(["pkill", "-f", "sleep 20"], capture_output=True)
t = tasks(st)
check("queda: estado ficou rodando com session_id", t["b1"]["status"] == "rodando" and t["b1"]["session_id"] == "S-1", t["b1"])
time.sleep(4)  # batimento do processo morto fica velho
run(st); t = tasks(st); c = calls(proj)
check("queda: retomou com --resume S-1", "--resume" in c[1]["args"] and "S-1" in c[1]["args"] and c[1]["resume_env"] == "1", c[1]["args"])
check("queda: terminou aprovada", t["b1"]["status"] == "aprovada", t["b1"])
check("queda: journal registra retomada", any(e["ev"] == "retomada" for e in lines(os.path.join(st, "journal.jsonl"))))

# 5. executor travado com neto: prazo mata a árvore inteira
st, proj = setup([{"hang": True}, {}, APPROVE], [{"id": "b1", "titulo": "X"}], {"task_timeout_min": 0.05})
t0 = time.time(); run(st); dt = time.time() - t0; t = tasks(st)
time.sleep(0.5)
orphans = subprocess.run(["pgrep", "-f", "sleep 300"], capture_output=True, text=True).stdout.strip()
check("trava: prazo cumprido", dt < 20, dt)
check("trava: nenhum processo órfão", orphans == "", orphans)
check("trava: reparo e aprovada", t["b1"]["status"] == "aprovada" and t["b1"]["tentativas"] == 1, t["b1"])

# 6. falha passageira (rede): tenta de novo e retoma a sessão
st, proj = setup([{"sid": "S-9", "noresult": True}, {"sid": "S-9"}, APPROVE], [{"id": "b1", "titulo": "X"}])
run(st); t = tasks(st); c = calls(proj)
check("retry: tentou de novo retomando", len(c) == 3 and "--resume" in c[1]["args"] and t["b1"]["tentativas"] == 0 and t["b1"]["status"] == "aprovada", [x["args"][-2:] for x in c])

# 7. permissão negada vai para a fila
st, proj = setup([{"denials": [{"tool_name": "Bash", "tool_input": {"command": "choco install x"}}]}, APPROVE], [{"id": "b1", "titulo": "X"}])
run(st); q = lines(os.path.join(st, "permissoes-pendentes.jsonl"))
check("permissão: na fila", q and q[0]["pedido"]["tool_name"] == "Bash", q)

# 8. planejamento vira tarefas encadeadas; Blender antes do Web
plan_out = {"structured": {"tarefas": [{"titulo": "P1", "descricao": "d", "tipo": "construir", "dificuldade": "media", "gate": ""},
                                        {"titulo": "P2", "descricao": "d", "tipo": "construir", "dificuldade": "media"}]}}
st, proj = setup([plan_out, APPROVE, {}, APPROVE, {}, APPROVE, {}, APPROVE],
                 [{"id": "w1", "projeto": "ultra-web", "titulo": "Web", "ordem": 1}, {"id": "bp", "titulo": "Planejar", "tipo": "planejar", "ordem": 2}])
run(st); t = tasks(st); c = calls(proj)
order = [x["prompt"].split("SUA TAREFA AGORA (uma só, dentro dessa instrução): ")[1].split("\n")[0] for x in c if x["role"] == "executor"]
check("plano: tarefas criadas e aprovadas", all(t[k]["status"] == "aprovada" for k in ["bp", "bp-1", "bp-2", "w1"]), {k: v["status"] for k, v in t.items()})
check("plano: Blender inteiro antes do Web", order == ["Planejar", "P1", "P2", "Web"], order)
check("plano: schema pedido", "--json-schema" in c[0]["args"])

# 9. orçamento do dia: para antes de gastar mais
st, proj = setup([{"cost": 5}, APPROVE], [{"id": "b1", "titulo": "X"}, {"id": "b2", "titulo": "Y"}], {"daily_budget_usd": 1})
p = subprocess.Popen([BIN, "run", st], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(4); p.kill(); p.wait()
check("orçamento: segunda tarefa não começou", len(calls(proj)) == 2 and tasks(st)["b2"]["status"] == "pendente")

# 10. watchdog: supervisor congelado é morto
st, proj = setup([{"sleep": 30}], [{"id": "b1", "titulo": "X"}], {"task_timeout_min": 1})
p = subprocess.Popen([BIN, "run", st], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(2); os.kill(p.pid, signal.SIGSTOP); time.sleep(5)
w = subprocess.run([BIN, "watchdog", st]); time.sleep(0.5)
check("watchdog: matou o congelado", w.returncode == 1 and p.poll() is not None, (w.returncode, p.poll()))
subprocess.run(["pkill", "-f", "fake_claude"], capture_output=True)

# 11. dois supervisores: o segundo sai
st, proj = setup([{"sleep": 5}, APPROVE], [{"id": "b1", "titulo": "X"}], {"task_timeout_min": 1})
p = subprocess.Popen([BIN, "run", st], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); time.sleep(1.5)
r2 = run(st, timeout=10); p.wait(timeout=30)
check("lock: segundo supervisor sai", "já está rodando" in r2.stderr and len(calls(proj)) == 2, r2.stderr)

print(f"\n{len(OK)} passaram, {len(BAD)} falharam"); sys.exit(1 if BAD else 0)

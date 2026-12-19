//! harnessd: supervisor do harness 24/48h. O laço fica aqui, no código; o modelo só executa e avalia.
//!
//!   harnessd run [repo]          laço principal (retoma sozinho do estado em disco)
//!   harnessd watchdog [repo]     mata um supervisor travado (o Agendador reinicia)
//!   harnessd status [repo]       resumo do estado
//!   harnessd add [repo] --projeto P --instrucao ARQ --titulo T [--tipo X] [--dificuldade Y] [--gate CMD]
//!   harnessd index-skills [repo] DIR...
mod run;
mod skills;
mod state;

use serde_json::{Value, json};
use state::*;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).map(|s| s.as_str()).unwrap_or("help");
    let repo = Repo { root: PathBuf::from(a.get(2).filter(|s| !s.starts_with("--")).cloned().unwrap_or_else(|| ".".into())) };
    let code = match cmd {
        "run" => cmd_run(&repo),
        "watchdog" => cmd_watchdog(&repo),
        "status" => { println!("{}", status(&repo)); 0 }
        "add" => cmd_add(&repo, &a),
        "index-skills" => {
            let dirs: Vec<String> = a.iter().skip(3).cloned().collect();
            let ix = skills::scan(&dirs);
            atomic_write(&repo.p("skills-index.json"), serde_json::to_string(&ix).unwrap().as_bytes());
            println!("{} skills indexadas", ix.len());
            0
        }
        _ => { eprintln!("uso: harnessd run|watchdog|status|add|index-skills [repo] ..."); 2 }
    };
    std::process::exit(code);
}

// ---------------------------------------------------------------- batimento

#[derive(Clone, Default)]
struct Beat { phase: String, task: String, since: u64 }

fn start_heartbeat(repo: &Repo, every: u64) -> Arc<Mutex<Beat>> {
    let b = Arc::new(Mutex::new(Beat { phase: "inicio".into(), since: now(), ..Default::default() }));
    let (b2, path) = (b.clone(), repo.p("heartbeat.json"));
    std::thread::spawn(move || loop {
        let x = b2.lock().unwrap().clone();
        let v = json!({"pid": std::process::id(), "ts": now(), "fase": x.phase, "tarefa": x.task, "desde": x.since});
        atomic_write(&path, v.to_string().as_bytes());
        std::thread::sleep(Duration::from_secs(every));
    });
    b
}
fn set(b: &Arc<Mutex<Beat>>, phase: &str, task: &str) {
    *b.lock().unwrap() = Beat { phase: phase.into(), task: task.into(), since: now() };
}

fn alive(pid: u64) -> bool {
    if cfg!(windows) {
        std::process::Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH"]).output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string())).unwrap_or(false)
    } else {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }
}

/// Supervisor travado = batimento parado (processo congelado) ou uma fase passou muito do prazo.
fn cmd_watchdog(repo: &Repo) -> i32 {
    let Ok(cfg) = repo.config() else { return 2 };
    let Some(hb) = fs::read_to_string(repo.p("heartbeat.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { return 0 };
    let pid = hb["pid"].as_u64().unwrap_or(0);
    if pid == 0 || !alive(pid) { return 0; }
    let stale = now().saturating_sub(hb["ts"].as_u64().unwrap_or(0)) > cfg.heartbeat_s * 4;
    let limit = ((cfg.task_timeout_min.max(cfg.eval_timeout_min).max(cfg.gate_timeout_min) + cfg.watchdog_margin_min) * 60.0) as u64;
    let stuck = now().saturating_sub(hb["desde"].as_u64().unwrap_or(now())) > limit && hb["fase"] != "orcamento";
    if stale || stuck {
        repo.journal("watchdog_mata", json!({"pid": pid, "parado": stale, "fase_longa": stuck}));
        run::kill_tree(pid as u32);
        return 1;
    }
    0
}

// ---------------------------------------------------------------- escolha

fn pick(cfg: &Config, ts: &Tasks) -> Option<usize> {
    let done = |id: &String| ts.tasks.iter().any(|t| &t.id == id && t.status == Status::Aprovada);
    ts.tasks.iter().enumerate()
        .filter(|(_, t)| t.status == Status::Pendente && t.deps.iter().all(done))
        .min_by_key(|(_, t)| (cfg.projects.get(&t.projeto).map(|p| p.priority).unwrap_or(99), t.ordem))
        .map(|(i, _)| i)
}

const EFFORTS: &[&str] = &["low", "medium", "high", "xhigh"];
const MODELS: &[&str] = &["haiku", "sonnet", "opus"];

/// Regra da gestao-modelo-esforco: começa no barato; 1ª reprovação sobe um degrau de esforço;
/// 2ª sobe de modelo e volta a medium.
pub fn route(cfg: &Config, t: &Task) -> Route {
    let base = cfg.routes.iter().find(|r| r.tipo == t.tipo && r.dificuldade == t.dificuldade)
        .or_else(|| cfg.routes.iter().find(|r| r.tipo == t.tipo && r.dificuldade.is_empty()))
        .or_else(|| cfg.routes.iter().find(|r| r.tipo.is_empty()))
        .cloned().unwrap_or(Route { tipo: String::new(), dificuldade: String::new(), model: "sonnet".into(), effort: "medium".into() });
    let mut r = base;
    if t.tentativas >= 1 {
        let i = EFFORTS.iter().position(|e| *e == r.effort).unwrap_or(1);
        r.effort = EFFORTS[(i + 1).min(EFFORTS.len() - 1)].into();
    }
    if t.tentativas >= 2
        && let Some(i) = MODELS.iter().position(|m| *m == r.model)
        && i + 1 < MODELS.len() { r.model = MODELS[i + 1].into(); r.effort = "medium".into(); }
    r
}

// ---------------------------------------------------------------- prompts

fn verbatim(repo: &Repo, t: &Task) -> String {
    fs::read_to_string(repo.p(&t.instrucao)).unwrap_or_else(|_| format!("(instrução {} não encontrada)", t.instrucao))
}

fn exec_prompt(instr: &str, t: &Task, skills: &[String]) -> String {
    let mut p = format!(
"INSTRUÇÃO ORIGINAL DO ANDRÉ (colada palavra por palavra pelo supervisor; ela manda):
<<<INSTRUCAO
{instr}
INSTRUCAO>>>

SUA TAREFA AGORA (uma só, dentro dessa instrução): {titulo}
{desc}

Regras: trabalhe só nesta tarefa e deixe o projeto num estado limpo. Não pergunte nada: ninguém vai responder.
Se algo precisar de permissão que você não tem, siga sem isso quando der e diga no fim o que ficou bloqueado.
Termine com um relato curto: o que mudou (arquivos), como verificar, o que ficou faltando.",
        titulo = t.titulo, desc = t.descricao);
    if !skills.is_empty() {
        p += &format!("\n\nSkills desta tarefa (carregue com a ferramenta Skill antes de começar): {}", skills.join(", "));
    }
    if let Some(f) = &t.feedback {
        p += &format!("\n\nTENTATIVA ANTERIOR REPROVADA. Corrija exatamente isto:\n{f}");
    }
    if t.tipo == "planejar" {
        p += "\n\nEsta é uma tarefa de planejamento: leia o estado do projeto e os planos existentes e devolva \
as próximas tarefas pequenas e verificáveis, em ordem, cada uma com um comando de gate quando houver como testar.";
    }
    p
}

fn eval_prompt(instr: &str, t: &Task, relato: &str) -> String {
    format!(
"Você avalia um trabalho que outra pessoa fez. Você não viu como foi feito e não deve supor que está certo.

INSTRUÇÃO ORIGINAL DO ANDRÉ (palavra por palavra):
<<<INSTRUCAO
{instr}
INSTRUCAO>>>

TAREFA QUE FOI PEDIDA: {titulo}
{desc}

RELATO DO EXECUTOR (pode estar errado; confira nos arquivos e no git diff do diretório atual):
<<<RELATO
{relato}
RELATO>>>

Verifique o resultado real nos arquivos. Aprove só se a tarefa foi cumprida de acordo com a instrução original.
Responda no formato pedido: aprovado (true/false) e a lista de defeitos concretos (arquivo e o que está errado).",
        titulo = t.titulo, desc = t.descricao)
}

const EVAL_SCHEMA: &str = r#"{"type":"object","properties":{"aprovado":{"type":"boolean"},"defeitos":{"type":"array","items":{"type":"string"}}},"required":["aprovado","defeitos"]}"#;
const PLAN_SCHEMA: &str = r#"{"type":"object","properties":{"tarefas":{"type":"array","items":{"type":"object","properties":{"titulo":{"type":"string"},"descricao":{"type":"string"},"tipo":{"type":"string"},"dificuldade":{"type":"string","enum":["baixa","media","alta"]},"gate":{"type":"string"}},"required":["titulo","descricao","tipo","dificuldade"]}}},"required":["tarefas"]}"#;

// ---------------------------------------------------------------- chamada ao claude

struct Call { tin: u64, tout: u64, ok: bool, retry: bool, session: Option<String>, cost: f64, text: String, structured: Option<Value>, denials: Vec<Value>, secs: u64, why: String }

#[allow(clippy::too_many_arguments)]
fn claude(repo: &Repo, cfg: &Config, dir: &str, r: &Route, prompt: &str, resume: Option<&str>, schema: Option<&str>,
          readonly: bool, timeout_min: f64, idx: Option<usize>) -> Call {
    let mut argv: Vec<String> = vec![cfg.claude.clone(), "-p".into(), "--output-format".into(), "stream-json".into(), "--verbose".into(),
        "--model".into(), r.model.clone(), "--effort".into(), r.effort.clone(),
        "--max-budget-usd".into(), format!("{:.2}", cfg.task_budget_usd), "--permission-prompts".into(), "none".into()];
    if readonly {
        argv.extend(["--permission-mode".into(), "dontAsk".into(), "--allowedTools".into(),
            "Read,Grep,Glob,Bash(git diff *),Bash(git log *),Bash(git status *),Bash(git show *)".into()]);
    } else {
        argv.extend(["--permission-mode".into(), cfg.permission_mode.clone()]);
    }
    if cfg.bare { argv.push("--bare".into()); }
    if let Some(s) = schema { argv.extend(["--json-schema".into(), s.into()]); }
    let mut env = vec![];
    let input = if let Some(sid) = resume {
        argv.extend(["--resume".into(), sid.into()]);
        env.push(("CLAUDE_CODE_RESUME_INTERRUPTED_TURN", "1"));
        "Continue a tarefa interrompida de onde parou.".to_string()
    } else { prompt.to_string() };
    let mut session: Option<String> = None;
    let out = run::run(&argv, Some(dir), &env, &input, Duration::from_secs_f64(timeout_min * 60.0), |l| {
        // grava o session_id assim que ele aparece, antes do fim: uma queda depois disso retoma a mesma sessão
        if session.is_none() && l.contains("\"init\"")
            && let Ok(v) = serde_json::from_str::<Value>(l)
            && v["type"] == "system" && v["subtype"] == "init"
            && let Some(s) = v["session_id"].as_str() {
            session = Some(s.into());
            if let Some(i) = idx {
                let mut ts = repo.tasks();
                ts.tasks[i].session_id = Some(s.into());
                repo.save_tasks(&ts);
            }
        }
    }, |l| l.contains("\"type\":\"result\"") || l.contains("\"type\": \"result\""));
    let res = out.stdout_lines.iter().rev().find_map(|l| serde_json::from_str::<Value>(l).ok().filter(|v| v["type"] == "result"));
    let Some(v) = res else {
        let why = if out.timed_out { "tempo esgotado".into() } else { format!("sem resultado (código {:?}): {}", out.code, out.stderr_tail.trim()) };
        // sem resultado e sem tempo esgotado costuma ser rede, limite de uso ou API fora: vale tentar de novo
        return Call { tin: 0, tout: 0, ok: false, retry: !out.timed_out, session, cost: 0.0, text: String::new(), structured: None, denials: vec![], secs: out.secs, why };
    };
    let text = v["result"].as_str().unwrap_or("").to_string();
    let is_err = v["is_error"].as_bool().unwrap_or(false) || v["subtype"].as_str().map(|s| s != "success").unwrap_or(false);
    let low = text.to_lowercase();
    let transient = is_err && ["rate", "limit", "overloaded", "429", "529", "timeout", "network", "econn"].iter().any(|k| low.contains(k));
    Call {
        tin: v["usage"]["input_tokens"].as_u64().unwrap_or(0) + v["usage"]["cache_read_input_tokens"].as_u64().unwrap_or(0) + v["usage"]["cache_creation_input_tokens"].as_u64().unwrap_or(0),
        tout: v["usage"]["output_tokens"].as_u64().unwrap_or(0),
        ok: !is_err, retry: transient, session: v["session_id"].as_str().map(String::from).or(session),
        cost: v["total_cost_usd"].as_f64().unwrap_or(0.0), structured: v.get("structured_output").cloned(),
        denials: v["permission_denials"].as_array().cloned().unwrap_or_default(), secs: out.secs,
        why: if is_err { format!("erro: {}", text.chars().take(500).collect::<String>()) } else { String::new() }, text,
    }
}

/// Tenta de novo com espera exponencial e um pouco de aleatoriedade, só quando a falha parece passageira.
#[allow(clippy::too_many_arguments)]
fn claude_retry(repo: &Repo, cfg: &Config, b: &Arc<Mutex<Beat>>, dir: &str, r: &Route, prompt: &str, mut resume: Option<String>,
                schema: Option<&str>, readonly: bool, tmo: f64, idx: Option<usize>) -> Call {
    let base = cfg.backoff_base_s.unwrap_or(60);
    let mut n = 0;
    loop {
        let c = claude(repo, cfg, dir, r, prompt, resume.as_deref(), schema, readonly, tmo, idx);
        if c.ok || !c.retry || n >= cfg.retries { return c; }
        let jitter = (now() % 7) as u64 * base / 10;
        let wait = (base << n).min(1800) + jitter;
        repo.journal("retry", json!({"tentativa": n + 1, "espera_s": wait, "motivo": c.why}));
        set(b, "espera_retry", "");
        std::thread::sleep(Duration::from_secs(wait));
        if c.session.is_some() { resume = c.session.clone(); }
        n += 1;
    }
}

// ---------------------------------------------------------------- laço principal

fn cmd_run(repo: &Repo) -> i32 {
    let cfg = match repo.config() { Ok(c) => c, Err(e) => { eprintln!("{e}"); return 2 } };
    // o Agendador chama `run` a cada 5 min: primeiro derruba um supervisor travado, depois respeita um vivo
    if cmd_watchdog(repo) == 1 { std::thread::sleep(Duration::from_secs(2)); }
    // um supervisor por vez
    if let Some(hb) = fs::read_to_string(repo.p("heartbeat.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        let pid = hb["pid"].as_u64().unwrap_or(0);
        if pid != 0 && pid != std::process::id() as u64 && alive(pid)
            && now().saturating_sub(hb["ts"].as_u64().unwrap_or(0)) < cfg.heartbeat_s * 4 {
            eprintln!("outro supervisor já está rodando (pid {pid})");
            return 0;
        }
    }
    let b = start_heartbeat(repo, cfg.heartbeat_s);
    let index: Vec<skills::Skill> = fs::read_to_string(repo.p("skills-index.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();

    // retomada: o que estava rodando quando caiu volta para a fila, com a sessão guardada
    let mut ts = repo.tasks();
    let mut resumes = std::collections::HashSet::new();
    for t in ts.tasks.iter_mut().filter(|t| t.status == Status::Rodando) {
        t.status = Status::Pendente;
        if t.session_id.is_some() { resumes.insert(t.id.clone()); }
        repo.journal("retomada", json!({"tarefa": t.id, "sessao": t.session_id}));
    }
    repo.save_tasks(&ts);
    repo.journal("inicio", json!({"pid": std::process::id()}));

    loop {
        if repo.p("PARAR").exists() { repo.journal("parado_pelo_andre", json!({})); return 0; }
        let spent = repo.spent_today(cfg.tz_offset_h);
        if spent >= cfg.daily_budget_usd {
            repo.journal("orcamento_do_dia", json!({"gasto": spent}));
            set(&b, "orcamento", "");
            std::thread::sleep(Duration::from_secs(cfg.budget_sleep_s));
            continue;
        }
        let ts = repo.tasks();
        let Some(i) = pick(&cfg, &ts) else {
            let pend = ts.tasks.iter().filter(|t| t.status == Status::PrecisaAndre).count();
            let blocked = ts.tasks.iter().filter(|t| t.status == Status::Pendente).count();
            repo.journal("fim", json!({"precisa_andre": pend, "bloqueadas_por_dependencia": blocked}));
            write_progress(repo, &cfg);
            repo.commit("harness: fim da fila");
            return 0;
        };
        let resume = resumes.remove(&ts.tasks[i].id);
        step(repo, &cfg, &b, &index, i, resume);
    }
}

fn step(repo: &Repo, cfg: &Config, b: &Arc<Mutex<Beat>>, index: &[skills::Skill], i: usize, resume: bool) {
    let mut ts = repo.tasks();
    let t = ts.tasks[i].clone();
    let Some(proj) = cfg.projects.get(&t.projeto).cloned() else {
        ts.tasks[i].status = Status::PrecisaAndre;
        ts.tasks[i].feedback = Some(format!("projeto '{}' não está em harness.json", t.projeto));
        repo.save_tasks(&ts);
        return;
    };
    let r = route(cfg, &t);
    let sk = skills::top(index, &format!("{} {} {}", t.titulo, t.descricao, t.tipo), cfg.skills_top_k);
    let instr = verbatim(repo, &t);
    ts.tasks[i].status = Status::Rodando;
    if !resume { ts.tasks[i].session_id = None; }
    repo.save_tasks(&ts);
    repo.journal("executa", json!({"tarefa": t.id, "modelo": r.model, "esforco": r.effort, "skills": sk, "tentativa": t.tentativas, "retoma": resume}));
    set(b, "executor", &t.id);

    let schema = (t.tipo == "planejar").then_some(PLAN_SCHEMA);
    let c = claude_retry(repo, cfg, b, &proj.dir, &r, &exec_prompt(&instr, &t, &sk),
        if resume { t.session_id.clone() } else { None }, schema, false, cfg.task_timeout_min, Some(i));
    let mut cost = c.cost;
    metrics(repo, cfg, &t.projeto, &format!("{} executor", t.id), &r.model, &c);
    for d in &c.denials {
        repo.append("permissoes-pendentes.jsonl", &json!({"ts": now(), "tarefa": t.id, "pedido": d}));
    }

    let mut verdict: Result<(), String> = if c.ok { Ok(()) } else { Err(format!("executor falhou: {}", c.why)) };
    let mut gate_ok = None;
    if verdict.is_ok() && let Some(g) = &t.gate {
        set(b, "gate", &t.id);
        let o = run::run(&run::shell(g), Some(&proj.dir), &[], "", Duration::from_secs_f64(cfg.gate_timeout_min * 60.0), |_| {}, |_| true);
        let ok = o.code == Some(0) && !o.timed_out;
        gate_ok = Some(ok);
        if !ok {
            let tail: Vec<&String> = o.stdout_lines.iter().rev().take(40).collect();
            let tail: Vec<&str> = tail.into_iter().rev().map(|s| s.as_str()).collect();
            verdict = Err(format!("gate `{g}` falhou (código {:?}):\n{}\n{}", o.code, tail.join("\n"), o.stderr_tail));
        }
    }
    let mut eval_ok = None;
    if verdict.is_ok() {
        set(b, "avaliador", &t.id);
        let ep = eval_prompt(&instr, &t, &c.text);
        // avaliador cru: sessão nova, sem nada do executor além do relato, só leitura
        let e = claude_retry(repo, cfg, b, &proj.dir, &cfg.evaluator, &ep, None, Some(EVAL_SCHEMA), true, cfg.eval_timeout_min, None);
        cost += e.cost;
        metrics(repo, cfg, &t.projeto, &format!("{} avaliador", t.id), &cfg.evaluator.model, &e);
        let mut defects: Vec<String> = vec![];
        let mut ok = e.ok;
        match e.structured.as_ref().or(None) {
            Some(s) => {
                ok &= s["aprovado"].as_bool().unwrap_or(false);
                defects.extend(s["defeitos"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)));
            }
            None => { ok = false; defects.push(format!("avaliador sem veredito: {}", e.why)); }
        }
        for rv in &cfg.external_reviewers {
            let o = run::run(&rv.cmd, Some(&proj.dir), &[], &ep, Duration::from_secs_f64(cfg.eval_timeout_min * 60.0), |_| {}, |_| true);
            let all = o.stdout_lines.join("\n");
            let v = extract_json(&all);
            let a = v.as_ref().and_then(|v| v["aprovado"].as_bool()).unwrap_or(false);
            if !a {
                ok = false;
                defects.push(format!("{}: {}", rv.name, v.map(|v| v["defeitos"].to_string()).unwrap_or_else(|| "sem veredito".into())));
            }
        }
        eval_ok = Some(ok);
        if !ok { verdict = Err(defects.join("\n")); }
    }

    // planejamento aprovado vira tarefas novas na fila
    if verdict.is_ok() && t.tipo == "planejar"
        && let Some(list) = c.structured.as_ref().and_then(|s| s["tarefas"].as_array()) {
        let mut ts = repo.tasks();
        let mut ordem = ts.tasks.iter().map(|x| x.ordem).max().unwrap_or(0);
        let mut prev = t.id.clone();
        for (n, x) in list.iter().enumerate() {
            ordem += 1;
            let id = format!("{}-{}", t.id, n + 1);
            ts.tasks.push(Task {
                id: id.clone(), projeto: t.projeto.clone(), instrucao: t.instrucao.clone(),
                titulo: x["titulo"].as_str().unwrap_or("").into(), descricao: x["descricao"].as_str().unwrap_or("").into(),
                tipo: x["tipo"].as_str().unwrap_or("construir").into(), dificuldade: x["dificuldade"].as_str().unwrap_or("media").into(),
                gate: x["gate"].as_str().filter(|g| !g.trim().is_empty()).map(String::from),
                deps: vec![prev.clone()], status: Status::Pendente, tentativas: 0, session_id: None, feedback: None, ordem,
            });
            prev = id;
        }
        repo.save_tasks(&ts);
        repo.journal("plano", json!({"tarefa": t.id, "novas": list.len()}));
    }

    let mut ts = repo.tasks();
    let cur = &mut ts.tasks[i];
    let aprovado = verdict.is_ok();
    match &verdict {
        Ok(()) => { cur.status = Status::Aprovada; cur.feedback = None; }
        Err(why) => {
            cur.tentativas += 1;
            cur.feedback = Some(why.chars().take(4000).collect());
            cur.status = if cur.tentativas > cfg.max_repairs { Status::PrecisaAndre } else { Status::Pendente };
            if cur.status == Status::PrecisaAndre {
                repo.append_text("pendencias.md", &format!("\n## {} · {} ({})\n{}\n", stamp(now(), cfg.tz_offset_h), t.titulo, t.id, why));
            }
        }
    }
    let final_status = cur.status.clone();
    repo.save_tasks(&ts);
    repo.append("routing.jsonl", &json!({
        "ts": now(), "tarefa": t.id, "projeto": t.projeto, "tipo": t.tipo, "dificuldade": t.dificuldade,
        "modelo": r.model, "esforco": r.effort, "tentativa": t.tentativas, "skills": sk, "custo_usd": cost,
        "segundos": c.secs, "gate": gate_ok, "avaliador": eval_ok, "aprovado": aprovado, "sessao": c.session,
    }));
    repo.journal("resultado", json!({"tarefa": t.id, "aprovado": aprovado, "status": final_status}));
    if aprovado && proj.commit && std::path::Path::new(&proj.dir).join(".git").exists() {
        let g = |x: &[&str]| std::process::Command::new("git").arg("-C").arg(&proj.dir).args(x)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let _ = g(&["add", "-A"]);
        let _ = g(&["commit", "-q", "-m", &format!("harness: {} ({})", t.titulo, t.id)]);
    }
    write_progress(repo, cfg);
    repo.commit(&format!("harness: {} -> {}", t.id, if aprovado { "aprovada" } else { "reprovada" }));
}

/// Regra do André (2026-11-02): toda etapa vai para ~/metrics/metrics.csv, no mesmo formato do log-metrics.sh.
fn metrics(repo: &Repo, cfg: &Config, proj: &str, step: &str, model: &str, c: &Call) {
    let Some(f) = &cfg.metrics_csv else { return };
    let p = std::path::Path::new(f);
    if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
    let head = !p.exists();
    let end = now(); let start = end.saturating_sub(c.secs);
    let iso = |t: u64| stamp(t, cfg.tz_offset_h).replace(' ', "T");
    let q = |x: &str| format!("\"{}\"", x.replace('"', "\"\""));
    let mut line = String::new();
    if head { line += "date,project,task/step,agent,model,input_tokens,output_tokens,total_tokens,cost_usd_if_reported,start,end,duration_s\n"; }
    line += &format!("{},{},{},claude,{},{},{},{},{:.4},{},{},{}\n", &iso(end)[..10], q(proj), q(step), model, c.tin, c.tout, c.tin + c.tout, c.cost, iso(start), iso(end), c.secs);
    let _ = repo; 
    if let Ok(mut fh) = fs::OpenOptions::new().create(true).append(true).open(p) { let _ = std::io::Write::write_all(&mut fh, line.as_bytes()); }
}

fn extract_json(s: &str) -> Option<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(s.trim()) { return Some(v); }
    let (a, z) = (s.find('{')?, s.rfind('}')?);
    serde_json::from_str(&s[a..=z]).ok()
}

fn status(repo: &Repo) -> String {
    let ts = repo.tasks();
    let c = |st: Status| ts.tasks.iter().filter(|t| t.status == st).count();
    let tz = repo.config().map(|c| c.tz_offset_h).unwrap_or(-3);
    let mut s = format!("aprovadas {} · pendentes {} · rodando {} · precisam do André {} · gasto hoje US$ {:.2}\n",
        c(Status::Aprovada), c(Status::Pendente), c(Status::Rodando), c(Status::PrecisaAndre), repo.spent_today(tz));
    for t in ts.tasks.iter().filter(|t| t.status != Status::Aprovada) {
        s += &format!("- [{:?}] {} · {} · {} (tentativas {})\n", t.status, t.projeto, t.id, t.titulo, t.tentativas);
    }
    s
}

fn write_progress(repo: &Repo, cfg: &Config) {
    let s = format!("# Progresso do harness\n\nAtualizado: {}\n\n{}", stamp(now(), cfg.tz_offset_h), status(repo));
    atomic_write(&repo.p("progress.md"), s.as_bytes());
}

fn cmd_add(repo: &Repo, a: &[String]) -> i32 {
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let (Some(projeto), Some(titulo)) = (get("--projeto"), get("--titulo")) else {
        eprintln!("faltou --projeto ou --titulo"); return 2;
    };
    let mut ts = repo.tasks();
    let ordem = ts.tasks.iter().map(|x| x.ordem).max().unwrap_or(0) + 1;
    let id = get("--id").unwrap_or_else(|| format!("t{ordem}"));
    // --instrucao-stdin: o próprio código grava o texto do André byte a byte, sem passar por modelo
    let instr = if a.iter().any(|x| x == "--instrucao-stdin") {
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf).ok();
        let rel = format!("instrucoes/{id}.md");
        let _ = fs::create_dir_all(repo.p("instrucoes"));
        atomic_write(&repo.p(&rel), &buf);
        rel
    } else if let Some(x) = get("--instrucao") { x } else { eprintln!("faltou --instrucao ou --instrucao-stdin"); return 2; };
    ts.tasks.push(Task {
        id: id.clone(), projeto, instrucao: instr, titulo, descricao: get("--descricao").unwrap_or_default(),
        tipo: get("--tipo").unwrap_or_else(|| "construir".into()), dificuldade: get("--dificuldade").unwrap_or_else(|| "media".into()),
        gate: get("--gate"), deps: get("--deps").map(|d| d.split(',').map(String::from).collect()).unwrap_or_default(),
        status: Status::Pendente, tentativas: 0, session_id: None, feedback: None, ordem,
    });
    repo.save_tasks(&ts);
    repo.journal("adicionada", json!({"tarefa": id}));
    println!("{id}");
    0
}

#[cfg(test)]
mod t {
    use super::*;
    fn cfg() -> Config {
        serde_json::from_value(json!({
            "projects": {"ultra-blender": {"dir": ".", "priority": 1}, "ultra-web": {"dir": ".", "priority": 2}},
            "routes": [{"tipo":"construir","dificuldade":"media","model":"sonnet","effort":"medium"},
                       {"tipo":"","dificuldade":"","model":"haiku","effort":"low"}],
            "evaluator": {"model":"opus","effort":"medium"}
        })).unwrap()
    }
    fn task(id: &str, p: &str, ordem: u64) -> Task {
        Task { id: id.into(), projeto: p.into(), instrucao: "i".into(), titulo: id.into(), descricao: String::new(),
               tipo: "construir".into(), dificuldade: "media".into(), gate: None, deps: vec![], status: Status::Pendente,
               tentativas: 0, session_id: None, feedback: None, ordem }
    }
    #[test]
    fn blender_first_then_order() {
        let ts = Tasks { tasks: vec![task("w", "ultra-web", 1), task("b2", "ultra-blender", 3), task("b1", "ultra-blender", 2)] };
        assert_eq!(ts.tasks[pick(&cfg(), &ts).unwrap()].id, "b1");
    }
    #[test]
    fn deps_block() {
        let mut b = task("b2", "ultra-blender", 1);
        b.deps = vec!["b1".into()];
        let mut b1 = task("b1", "ultra-blender", 2);
        b1.status = Status::PrecisaAndre;
        let ts = Tasks { tasks: vec![b, b1, task("w", "ultra-web", 3)] };
        assert_eq!(ts.tasks[pick(&cfg(), &ts).unwrap()].id, "w");
    }
    #[test]
    fn escalation() {
        let c = cfg();
        let mut t = task("x", "ultra-web", 1);
        assert_eq!((route(&c, &t).model, route(&c, &t).effort), ("sonnet".into(), "medium".into()));
        t.tentativas = 1;
        assert_eq!(route(&c, &t).effort, "high");
        t.tentativas = 2;
        assert_eq!((route(&c, &t).model, route(&c, &t).effort), ("opus".into(), "medium".into()));
        t.tipo = "outro".into(); t.tentativas = 0;
        assert_eq!(route(&c, &t).model, "haiku");
    }
    #[test]
    fn verbatim_is_pasted_exactly() {
        let instr = "faz X\n  com \"aspas\" e acentuação — exatamente";
        let p = exec_prompt(instr, &task("x", "ultra-web", 1), &[]);
        assert!(p.contains(&format!("<<<INSTRUCAO\n{instr}\nINSTRUCAO>>>")));
        assert!(eval_prompt(instr, &task("x", "ultra-web", 1), "relato").contains(instr));
    }
}

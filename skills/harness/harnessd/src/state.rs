//! Estado em disco: tudo que o harness sabe mora aqui, gravado com fsync.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Route {
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub dificuldade: String,
    pub model: String,
    pub effort: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Project {
    pub dir: String,
    #[serde(default = "one")]
    pub priority: u32,
    #[serde(default)]
    pub commit: bool,
}
fn one() -> u32 { 1 }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Reviewer {
    pub name: String,
    /// comando; o prompt vai pela entrada padrão; a saída precisa ter {"aprovado": bool, ...}
    pub cmd: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    #[serde(default = "d_claude")]
    pub claude: String,
    #[serde(default = "d_tz")]
    pub tz_offset_h: i64,
    #[serde(default = "d_daily")]
    pub daily_budget_usd: f64,
    #[serde(default = "d_task")]
    pub task_budget_usd: f64,
    #[serde(default = "d_tto")]
    pub task_timeout_min: f64,
    #[serde(default = "d_eto")]
    pub eval_timeout_min: f64,
    #[serde(default = "d_gto")]
    pub gate_timeout_min: f64,
    #[serde(default = "d_hb")]
    pub heartbeat_s: u64,
    #[serde(default = "d_rep")]
    pub max_repairs: u32,
    #[serde(default = "d_ret")]
    pub retries: u32,
    #[serde(default = "d_pm")]
    pub permission_mode: String,
    #[serde(default)]
    pub bare: bool,
    pub projects: std::collections::BTreeMap<String, Project>,
    pub routes: Vec<Route>,
    pub evaluator: Route,
    #[serde(default)]
    pub external_reviewers: Vec<Reviewer>,
    #[serde(default = "d_k")]
    pub skills_top_k: usize,
    #[serde(default)]
    pub backoff_base_s: Option<u64>,
    #[serde(default)]
    pub metrics_csv: Option<String>,
    #[serde(default = "d_wm")]
    pub watchdog_margin_min: f64,
    #[serde(default = "d_bs")]
    pub budget_sleep_s: u64,
}
fn d_claude() -> String { "claude".into() }
fn d_tz() -> i64 { -3 }
fn d_daily() -> f64 { 30.0 }
fn d_task() -> f64 { 3.0 }
fn d_tto() -> f64 { 45.0 }
fn d_eto() -> f64 { 15.0 }
fn d_gto() -> f64 { 20.0 }
fn d_hb() -> u64 { 30 }
fn d_rep() -> u32 { 2 }
fn d_ret() -> u32 { 4 }
fn d_pm() -> String { "auto".into() }
fn d_k() -> usize { 4 }
fn d_wm() -> f64 { 10.0 }
fn d_bs() -> u64 { 600 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status { Pendente, Rodando, Aprovada, PrecisaAndre }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    pub id: String,
    pub projeto: String,
    /// arquivo com a instrução original do André, colada palavra por palavra
    pub instrucao: String,
    pub titulo: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default = "d_tipo")]
    pub tipo: String,
    #[serde(default = "d_dif")]
    pub dificuldade: String,
    #[serde(default)]
    pub gate: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
    #[serde(default = "d_status")]
    pub status: Status,
    #[serde(default)]
    pub tentativas: u32,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub feedback: Option<String>,
    #[serde(default)]
    pub ordem: u64,
}
fn d_tipo() -> String { "construir".into() }
fn d_dif() -> String { "media".into() }
fn d_status() -> Status { Status::Pendente }

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Tasks { pub tasks: Vec<Task> }

pub struct Repo { pub root: PathBuf }

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() }

/// Data/hora local legível, sem dependências.
pub fn stamp(ts: u64, tz_h: i64) -> String {
    let t = ts as i64 + tz_h * 3600;
    let (d, s) = (t.div_euclid(86400), t.rem_euclid(86400));
    let (y, m, dd) = civil(d);
    format!("{y:04}-{m:02}-{dd:02} {:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}
pub fn day(ts: u64, tz_h: i64) -> i64 { (ts as i64 + tz_h * 3600).div_euclid(86400) }
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

impl Repo {
    pub fn p(&self, rel: &str) -> PathBuf { self.root.join(rel) }

    pub fn config(&self) -> Result<Config, String> {
        let s = fs::read_to_string(self.p("harness.json")).map_err(|e| format!("harness.json: {e}"))?;
        serde_json::from_str(&s).map_err(|e| format!("harness.json: {e}"))
    }

    pub fn tasks(&self) -> Tasks {
        fs::read_to_string(self.p("tasks.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    /// Grava num temporário, fsync, e troca: uma queda nunca deixa tasks.json pela metade.
    pub fn save_tasks(&self, t: &Tasks) {
        atomic_write(&self.p("tasks.json"), serde_json::to_string_pretty(t).unwrap().as_bytes());
    }

    pub fn append(&self, rel: &str, v: &Value) {
        let mut f = OpenOptions::new().create(true).append(true).open(self.p(rel)).expect("append");
        let mut line = serde_json::to_vec(v).unwrap();
        line.push(b'\n');
        f.write_all(&line).expect("write");
        let _ = f.sync_data();
    }

    pub fn journal(&self, ev: &str, extra: Value) {
        let mut v = json!({"ts": now(), "ev": ev});
        if let (Some(o), Value::Object(e)) = (v.as_object_mut(), extra) { o.extend(e); }
        self.append("journal.jsonl", &v);
    }

    pub fn append_text(&self, rel: &str, s: &str) {
        let mut f = OpenOptions::new().create(true).append(true).open(self.p(rel)).expect("append");
        f.write_all(s.as_bytes()).unwrap();
        let _ = f.sync_data();
    }

    /// Gasto de hoje, somado do histórico de roteamento.
    pub fn spent_today(&self, tz: i64) -> f64 {
        let today = day(now(), tz);
        fs::read_to_string(self.p("routing.jsonl")).unwrap_or_default().lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v["ts"].as_u64().map(|t| day(t, tz) == today).unwrap_or(false))
            .map(|v| v["custo_usd"].as_f64().unwrap_or(0.0)).sum::<f64>() + 0.0
    }

    pub fn commit(&self, msg: &str) {
        if !self.p(".git").exists() { return; }
        let g = |a: &[&str]| std::process::Command::new("git").arg("-C").arg(&self.root).args(a)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let _ = g(&["add", "-A"]);
        let _ = g(&["-c", "user.name=harness", "-c", "user.email=harness@local", "commit", "-q", "-m", msg]);
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) {
    let tmp = path.with_extension("tmp");
    {
        let mut f = File::create(&tmp).expect("tmp");
        f.write_all(bytes).expect("write");
        f.sync_all().expect("fsync");
    }
    fs::rename(&tmp, path).expect("rename");
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn stamp_is_local() {
        // 2026-12-19 08:13:27 UTC = 05:13:27 em São Paulo
        assert_eq!(stamp(1797668007, -3), "2026-12-19 05:13:27");
    }
}

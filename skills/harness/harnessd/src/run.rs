//! Processos filhos: executor, avaliador, gate. Prazo duro, mata a árvore inteira.
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub struct Out {
    pub code: Option<i32>,
    pub timed_out: bool,
    pub stdout_lines: Vec<String>,
    pub stderr_tail: String,
    pub secs: u64,
}

fn cmd(argv: &[String]) -> Command {
    let mut c = Command::new(&argv[0]);
    c.args(&argv[1..]);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0000_0200 | 0x0800_0000); // NEW_PROCESS_GROUP | NO_WINDOW
    }
    c
}

pub fn kill_tree(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill").args(["-s", "KILL", "--", &format!("-{pid}")]).stderr(Stdio::null()).status();
        let _ = Command::new("kill").args(["-s", "KILL", &pid.to_string()]).stderr(Stdio::null()).status();
    }
    #[cfg(windows)]
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &pid.to_string()])
        .stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Roda `argv` com `input` na entrada padrão. `on_line` vê cada linha da saída assim que chega
/// (é assim que o session_id é gravado antes do fim). Só as linhas que `keep` aceita ficam na memória.
pub fn run(
    argv: &[String], dir: Option<&str>, env: &[(&str, &str)], input: &str, timeout: Duration,
    mut on_line: impl FnMut(&str), keep: impl Fn(&str) -> bool,
) -> Out {
    let start = Instant::now();
    let mut c = cmd(argv);
    if let Some(d) = dir { c.current_dir(d); }
    for (k, v) in env { c.env(k, v); }
    let mut child = match c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(ch) => ch,
        Err(e) => return Out { code: None, timed_out: false, stdout_lines: vec![], stderr_tail: format!("falha ao iniciar {}: {e}", argv[0]), secs: 0 },
    };
    let pid = child.id();
    let mut sin = child.stdin.take().unwrap();
    let inp = input.to_string();
    std::thread::spawn(move || { let _ = sin.write_all(inp.as_bytes()); });
    let (tx, rx) = mpsc::channel::<Option<String>>();
    let so = child.stdout.take().unwrap();
    let tx2 = tx.clone();
    std::thread::spawn(move || {
        for l in BufReader::new(so).lines().map_while(Result::ok) { if tx2.send(Some(l)).is_err() { break; } }
        let _ = tx2.send(None);
    });
    let mut se = child.stderr.take().unwrap();
    let errh = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = se.read_to_string(&mut s);
        let n = s.len();
        s.split_off(n.saturating_sub(4000).min(n))
    });
    drop(tx);
    let deadline = start + timeout;
    let mut lines = vec![];
    let mut timed_out = false;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() { timed_out = true; break; }
        match rx.recv_timeout(left.min(Duration::from_millis(500))) {
            Ok(Some(l)) => { on_line(&l); if keep(&l) { lines.push(l); } }
            Ok(None) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }
    if timed_out { kill_tree(pid); let _ = child.kill(); }
    let code = child.wait().ok().and_then(|s| s.code());
    let stderr_tail = if timed_out { String::from("tempo esgotado") } else { errh.join().unwrap_or_default() };
    Out { code, timed_out, stdout_lines: lines, stderr_tail, secs: start.elapsed().as_secs() }
}

/// Comando de gate na shell do sistema.
pub fn shell(line: &str) -> Vec<String> {
    if cfg!(windows) { vec!["cmd".into(), "/C".into(), line.into()] } else { vec!["sh".into(), "-c".into(), line.into()] }
}

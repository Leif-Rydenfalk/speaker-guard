//! `speaker-guard serve`: the speaker.guard cell behind this machine's door.
//! Know WHO said each line before you act: a line's speaker is what the channel's own
//! field, bubble side or header says — never a summary, never the words themselves.
//! Cannot tell? Verdict `unknown`, and the act gate (require_known) refuses to pass it.
//!
//! Thin cell over the parity-gated reference binary (repo:speaker-guard, the same one the
//! ce-dotcell membrane and the CLI use): every verdict comes from that binary's own output,
//! so the parity gate stays the single source of truth. This crate only routes typed ops,
//! contains filesystem access ($HOME or /tmp, no traversal), and fails closed.
//!
//! `speaker-guard-cell selftest [file]`: run the Check handler on a fixture without the door.

use speaker_guard_api::*;
use ce_wire::blocking::Server;
use ce_wire::Caller;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const MAX_LINES_BYTES: u64 = 8 * 1024 * 1024;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const DEFAULT_AUDIT_BYTES: u32 = 30_000_000;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// The reference binary, env override first; the bin/ copy before target/ (the fleet
/// disk-guard janitor reclaims stale cargo target/ dirs mid-run). None of these -> fail closed.
fn bin() -> PathBuf {
    if let Ok(p) = std::env::var("SPEAKER_GUARD_BIN") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let h = home();
    for p in [
        h.join("dev/speaker-guard/bin/speaker-guard"),
        h.join("dev/speaker-guard/target/release/speaker-guard"),
    ] {
        if p.is_file() {
            return p;
        }
    }
    h.join("dev/speaker-guard/bin/speaker-guard")
}

/// Fail-closed path containment, exactly the ce-dotcell membrane's rule: real path under
/// $HOME or /tmp, no traversal element, must be a file.
fn contained(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.split('/').any(|p| p == "..") {
        return Err("path rejected: empty or traversal".into());
    }
    let p = Path::new(raw);
    let p = shellexpand(p);
    let p = p
        .canonicalize()
        .map_err(|_| format!("path rejected: not a file ({})", p.display()))?;
    let h = home();
    let hs = h.to_string_lossy().to_string();
    let ps = p.to_string_lossy().to_string();
    if !(ps.starts_with(&format!("{hs}/")) || ps.starts_with("/tmp/")) {
        return Err(format!("path rejected: outside $HOME or /tmp ({ps})"));
    }
    if !p.is_file() {
        return Err(format!("path rejected: not a file ({ps})"));
    }
    Ok(p)
}

fn shellexpand(p: &Path) -> PathBuf {
    match p.to_str() {
        Some(s) if s == "~" => home(),
        Some(s) if s.starts_with("~/") => home().join(&s[2..]),
        _ => p.to_path_buf(),
    }
}

fn run(args: &[&str]) -> Result<std::process::Output, String> {
    let b = bin();
    if !b.is_file() {
        return Err(format!(
            "reference binary missing at {}; refusing to guess verdicts",
            b.display()
        ));
    }
    Command::new(b)
        .args(args)
        .output()
        .map_err(|e| format!("reference binary failed to run: {e}"))
}

fn str_of(v: &serde_json::Value, key: &str) -> String {
    match v.get(key) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) if !other.is_null() => other.to_string(),
        _ => String::new(),
    }
}

fn num_of(v: &serde_json::Value, key: &str) -> u32 {
    v.get(key).and_then(|x| x.as_u64()).unwrap_or(0) as u32
}

fn verdict_of(line: &str) -> Verdict {
    match serde_json::from_str::<serde_json::Value>(line) {
        Ok(v) => Verdict {
            i: num_of(&v, "i"),
            parse: str_of(&v, "parse"),
            schema: str_of(&v, "schema"),
            source: str_of(&v, "source"),
            speaker: str_of(&v, "speaker"),
            trust: str_of(&v, "trust"),
            verdict: str_of(&v, "verdict"),
            why: str_of(&v, "why"),
        },
        Err(_) => Verdict {
            i: 0,
            parse: String::new(),
            schema: String::new(),
            source: String::new(),
            speaker: String::new(),
            trust: String::new(),
            verdict: "unknown".into(),
            why: "unparseable verdict line".into(),
        },
    }
}

fn check(req: CheckReq) -> CheckResp {
    let t0 = Instant::now();
    let ms = || t0.elapsed().as_millis() as u64;
    let fail = |error: String| CheckResp {
        ok: false,
        error,
        total: 0,
        unknown: 0,
        act_gate: false,
        verdicts: vec![],
        stderr: String::new(),
        ms: ms(),
    };
    if req.lines.is_empty() && req.lines_file.is_empty() {
        return fail("provide 'lines' (list) or 'lines_file' (contained path)".into());
    }
    // Resolve the input to a file the reference binary reads.
    let (tmp, log_path): (Option<PathBuf>, String) = if !req.lines_file.is_empty() {
        match contained(&req.lines_file) {
            Ok(p) => (None, p.to_string_lossy().into_owned()),
            Err(e) => return fail(e),
        }
    } else {
        let blob = req.lines.join("\n") + "\n";
        if blob.len() as u64 > MAX_LINES_BYTES {
            return fail(format!("inline lines exceed {MAX_LINES_BYTES} bytes"));
        }
        let path = std::env::temp_dir().join(format!(
            "sg-wire-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        let mut f = match std::fs::File::create(&path) {
            Ok(f) => f,
            Err(e) => return fail(format!("temp file failed: {e}")),
        };
        if let Err(e) = f.write_all(blob.as_bytes()) {
            let _ = std::fs::remove_file(&path);
            return fail(format!("temp write failed: {e}"));
        }
        let log_path = path.to_string_lossy().into_owned();
        (Some(path), log_path)
    };
    let mut args = vec!["--format", "lines", "--log", log_path.as_str()];
    if req.require_known {
        args.push("--require-known");
    }
    let out = run(&args);
    if let Some(p) = &tmp {
        let _ = std::fs::remove_file(p);
    }
    let out = match out {
        Ok(o) => o,
        Err(e) => return fail(e),
    };
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut verdicts = Vec::new();
    let mut unknown = 0u32;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v = verdict_of(line);
        if v.verdict != "known" {
            unknown += 1;
        }
        verdicts.push(v);
    }
    let total = verdicts.len() as u32;
    let mut ok = out.status.success();
    if req.require_known {
        ok = ok && unknown == 0;
    }
    let stderr = if out.status.success() {
        String::new()
    } else {
        String::from_utf8_lossy(&out.stderr).chars().take(500).collect()
    };
    CheckResp {
        ok,
        error: String::new(),
        total,
        unknown,
        act_gate: req.require_known && !ok,
        verdicts,
        stderr,
        ms: ms(),
    }
}

fn audit(req: AuditReq) -> AuditResp {
    let t0 = Instant::now();
    let ms = || t0.elapsed().as_millis() as u64;
    let fail = |error: String| AuditResp {
        ok: false,
        error,
        exit: -1,
        summary: String::new(),
        ms: ms(),
    };
    let p = match contained(&req.log) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let bytes = if req.bytes == 0 {
        DEFAULT_AUDIT_BYTES
    } else {
        req.bytes
    };
    if bytes as u64 == 0 || bytes as u64 > MAX_FILE_BYTES {
        return fail(format!("bytes must be in (0, {MAX_FILE_BYTES}]"));
    }
    let bs = bytes.to_string();
    let ps = p.to_string_lossy().into_owned();
    let out = match run(&["--json", "--bytes", &bs, "--log", &ps]) {
        Ok(o) => o,
        Err(e) => return fail(e),
    };
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if serde_json::from_str::<serde_json::Value>(&stdout).is_err() {
        return fail("reference binary returned no JSON".into());
    }
    AuditResp {
        ok: out.status.success(),
        error: String::new(),
        exit: out.status.code().unwrap_or(-1),
        summary: stdout.trim().to_string(),
        ms: ms(),
    }
}

/// The node's gate: rights per op as declared, strangers refused fail-closed.
fn gate() -> Result<impl Fn(&ce_wire::Hello) -> Result<Caller, String> + Send + Sync + 'static, String> {
    let me = ce_gate::node_identity().map_err(|e| e.to_string())?;
    let g = ce_gate::Gate::<SpeakerGuard>::new(me.node_id(), ce_gate::mesh_roots()).into_fn();
    Ok(move |h: &ce_wire::Hello| g(h))
}

fn serve() -> Result<(), String> {
    let started = Instant::now();
    Server::<SpeakerGuard>::new(gate()?)
        .on::<HealthOp, _>(move |_: (), _| {
            Ok(Health {
                ok: bin().is_file(),
                version: env!("CARGO_PKG_VERSION").into(),
                uptime_s: started.elapsed().as_secs(),
            })
        })
        .on::<Check, _>(move |req: CheckReq, _c: &Caller| Ok(check(req)))
        .on::<Audit, _>(move |req: AuditReq, _c: &Caller| Ok(audit(req)))
        .serve_door()
        .map_err(|e| e.to_string())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let r = match a.get(1).map(String::as_str) {
        Some("serve") => serve(),
        // Local guardrail helper: run the Check handler on a fixture, print the response JSON.
        Some("selftest") => {
            let path = a.get(2).cloned().unwrap_or_else(|| {
                format!("{}/dev/speaker-guard/tests/fixtures/mailbox.jsonl", std::env::var("HOME").unwrap_or_default())
            });
            let resp = check(CheckReq {
                lines: vec![],
                lines_file: path,
                require_known: true,
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&resp).unwrap_or_else(|_| "{\"ok\":false}".into())
            );
            Ok(())
        }
        _ => Err("usage: speaker-guard-cell serve | selftest [file.jsonl]".into()),
    };
    if let Err(e) = r {
        eprintln!("speaker-guard-cell: {e}");
        std::process::exit(1);
    }
}
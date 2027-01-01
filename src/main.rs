//! speaker-guard — the field-derived speaker guard for every message, mail and chat line an agent reads.
//!
//! Rule (Leif's, and this lane's goal): know WHO said each line before acting on it. A line's speaker is
//! what the channel's own field, bubble side or header says — never a summary and never the words
//! themselves. If it cannot be told, the verdict is `unknown` and nothing may be drafted or done on it.
//!
//! Two formats:
//!   --format audit  (default)  byte-for-byte semantic parity with repo:talk-messages tools/audit-speakers.py
//!                              on the talk log: buckets ok/missing/suspect/review/broken, same verdict,
//!                              same exit codes (0 only on PASS: rows>0, missing==0, suspect==0).
//!   --format lines            per-line verdicts (JSONL) across schemas:
//!                              talk log `who` field, message.aggregate `speaker` object
//!                              (Known/SpeakerUnknown, source in ApiField|BubbleSide|Header — the exact
//!                              rules of repo:plan-work speaker_of, ground-truthed by whocheck/WHO.md),
//!                              mail `from_h` header field, talk.messages/foreman-feed rows (numeric `n`
//!                              row number: speaker is `who` if present, else the `lane` field; both blank =>
//!                              unknown; a text prefix like `[trana-soak-watch]` is NEVER a source),
//!                              mail.imap-reader Search rows (channel envelope `from` "Display <addr>"),
//!                              agent.thread-post/trana rows (cell-stamped `by` key, else its `label`), and
//!                              ce-fleet instance-mailbox rows (`instance`+`prompt`: speaker is the bus-written
//!                              `[sender: <who> · <trust> · proof: ...]` first line ONLY — repo:ce-fleet
//!                              lib/sender.py stamps it and quotes body header-lookalikes, so it IS the channel;
//!                              an unverified leif/transcriber claim is unknown; a header-less row whose body
//!                              opens "from x@y" is NEVER parsed from content: unknown, fail closed).
//!                              Legacy `person`/`direction` strings are NOT a source; text never overrides
//!                              the field. `--require-known` exits 1 when any line is unknown (the "do not
//!                              act on it" gate for a batch you must fully attribute).
//!
//! usage: speaker-guard [--bytes N] [--log PATH] [--json] [--format audit|lines] [--require-known]
//!
//! Lane: foreman/win-0459. Owner of this tool: foreman/win-0459 until cell-ified.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

/// Round-2 bounded change: parse only the three fields the guard needs instead of building a full
/// Value tree per row (talk-log rows carry ~8 fields we never read). Unknown fields ignored,
/// duplicate keys last-wins, non-object lines fail to parse -> broken: same semantics as the Value path.
#[derive(serde::Deserialize)]
struct Row {
    #[serde(default)] who: Option<Value>,
    #[serde(default)] text: Option<Value>,
    #[serde(default)] at: Option<Value>,
}


// ---------------------------------------------------------------- Python string semantics (parity)

/// Python str.isspace(): Unicode White_Space plus the four ASCII separators \x1c-\x1f.
fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

fn py_strip(s: &str) -> String {
    let a = s.find(|c: char| !py_space(c)).unwrap_or(s.len());
    // Round-13 fix: rfind yields the START byte of the last non-space char; `i + 1` lands
    // mid-char for multi-byte chars (CJK who values panicked the slice). Python strip() trims
    // these correctly; use the matched char's UTF-8 length (identical to i+1 for ASCII).
    let b = match s.rfind(|c: char| !py_space(c)) {
        None => 0,
        Some(i) => i + s[i..].chars().next().map_or(1, |c| c.len_utf8()),
    };
    if a >= b {
        String::new()
    } else {
        s[a..b].to_string()
    }
}

/// Round-3 bounded change: identical bounds as py_strip, returned as a borrowed slice.
/// The audit hot loop trims every line; this removes one String allocation per line.
fn py_strip_ref(s: &str) -> &str {
    let a = s.find(|c: char| !py_space(c)).unwrap_or(s.len());
    // Round-13 fix: rfind yields the START byte of the last non-space char; `i + 1` lands
    // mid-char for multi-byte chars (CJK who values panicked the slice). Python strip() trims
    // these correctly; use the matched char's UTF-8 length (identical to i+1 for ASCII).
    let b = match s.rfind(|c: char| !py_space(c)) {
        None => 0,
        Some(i) => i + s[i..].chars().next().map_or(1, |c| c.len_utf8()),
    };
    if a >= b {
        ""
    } else {
        &s[a..b]
    }
}

fn py_lstrip(s: &str) -> String {
    match s.find(|c: char| !py_space(c)) {
        None => String::new(),
        Some(i) => s[i..].to_string(),
    }
}

/// Python repr() of a JSON value's Python counterpart (only reached for exotic non-string who/text).
fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Number(n) => py_num_str(n),
        Value::String(s) => py_repr_str(s),
        Value::Array(a) => {
            let items: Vec<String> = a.iter().map(py_repr).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(o) => {
            let mut ks: Vec<&String> = o.keys().collect();
            ks.sort(); // Python dicts keep insertion order; BTreeMap sorts. Exotic path, documented.
            let items: Vec<String> = ks.iter().map(|k| format!("{}: {}", py_repr_str(k), py_repr(&o[*k]))).collect();
            format!("{{{}}}", items.join(", "))
        }
    }
}

fn py_repr_str(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// Python str() of a serde_json Number (int stays int, float gets repr rules).
fn py_num_str(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    py_float_str(n.as_f64().unwrap_or(0.0))
}

/// Python repr(float): shortest round-trip, integral floats get ".0", inf/nan spelled Python's way.
fn py_float_str(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf" } else { "-inf" }.into();
    }
    if f.fract() == 0.0 && f.abs() < 1e16 {
        return format!("{:.1}", f);
    }
    format!("{}", f)
}

/// `r.get(k) or ""` then str(): falsy JSON values become "", others become Python str().
fn py_field_str(v: Option<&Value>) -> String {
    let v = match v {
        None => return String::new(),
        Some(v) => v,
    };
    match v {
        Value::Null => String::new(),
        Value::Bool(false) => String::new(),
        Value::Bool(true) => "True".into(),
        Value::Number(n) => {
            // 0 and 0.0 are falsy in Python.
            if let Some(f) = n.as_f64() {
                if f == 0.0 {
                    return String::new();
                }
            }
            py_num_str(n)
        }
        Value::String(s) => {
            if s.is_empty() {
                String::new()
            } else {
                s.clone()
            }
        }
        Value::Array(a) => {
            if a.is_empty() {
                String::new()
            } else {
                py_repr(v)
            }
        }
        Value::Object(o) => {
            if o.is_empty() {
                String::new()
            } else {
                py_repr(v)
            }
        }
    }
}

// ---------------------------------------------------------------- talk-log envelope patterns (verbatim from audit-speakers.py)

fn envelopes() -> &'static [Regex] {
    static R: OnceLock<Vec<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        [
            r"^\[from [^\]\n]{1,80}?, an AI agent, not Leif\]",
            r"^\[from [A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+\]",
            r"^(?:Request |Message )?[Ff]rom (?:foreman|agent)/",
            r"^(?:foreman|agent)/[A-Za-z0-9_.\-]+ (?:asks|relays|says|wants|reports)\b",
            r"^\[standing wake ",
            r"^You are foreman/[A-Za-z0-9_.\-]+, the standing ",
            r"^Continue the recorded task",
            r"^\[sender: ",
            r"^\[forwarded by ",
        ]
        .iter()
        .map(|p| Regex::new(p).expect("envelope regex"))
        .collect()
    })
}

fn review_heads() -> &'static [Regex] {
    static R: OnceLock<Vec<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        [r"^<pasted_content[^>]*>", r"^(?:lead|business|ceo): "]
            .iter()
            .map(|p| Regex::new(p).expect("review regex"))
            .collect()
    })
}

// ---------------------------------------------------------------- JSON writer matching json.dumps(indent=2, ensure_ascii=True)

fn json_escape_into(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x7f => out.push(c),
            c if (c as u32) <= 0x7f => out.push(c), // DEL stays literal in Python json
            c => {
                // ensure_ascii: non-ASCII -> \uXXXX (surrogate pairs above BMP)
                let n = c as u32;
                if n <= 0xFFFF {
                    out.push_str(&format!("\\u{:04x}", n));
                } else {
                    let m = n - 0x10000;
                    out.push_str(&format!("\\u{:04x}\\u{:04x}", 0xD800 + (m >> 10), 0xDC00 + (m & 0x3FF)));
                }
            }
        }
    }
    out.push('"');
}

// ---------------------------------------------------------------- reading the tail (parity with the Python)

fn read_tail(path: &str, nbytes: u64) -> std::io::Result<(Vec<u8>, u64)> {
    use std::fs::File;
    let mut f = File::open(path)?;
    let size = f.metadata()?.len();
    let start = size.saturating_sub(nbytes);
    f.seek(SeekFrom::Start(start))?;
    // Round-12 bounded change: pre-size the tail buffer to the exact expected length so
    // read_to_end's doubling growth (realloc + ~2x-tail memcpy) never happens. Semantics
    // identical: same reads, same EOF handling; still grows if the file outpaces the stat.
    let mut blob = Vec::with_capacity(size.saturating_sub(start) as usize);
    f.read_to_end(&mut blob)?;
    Ok((blob, start))
}

/// Classify one parsed object the way audit-speakers.py does. Returns the bucket.
#[derive(PartialEq, Clone, Copy, Debug)]
enum Bucket {
    Ok,
    Missing,
    Suspect,
    Review,
}

/// Round-3 bounded change: identical classification, but the speaker rides as a Cow that borrows
/// straight out of the parsed row for the common non-empty-String case instead of allocating twice
/// per line (py_field_str clone + py_strip String). Exotic non-string who values take the exact
/// py_field_str + py_strip path and are owned. Callers never read the Missing bucket's who (they
/// sample the raw line), so its content is unconstrained.
fn classify_talk(r: &Row) -> (Bucket, std::borrow::Cow<'_, str>) {
    use std::borrow::Cow;
    // common path: who is a non-empty JSON string -> borrow it out of the row
    if let Some(Value::String(s)) = r.who.as_ref() {
        if !s.is_empty() {
            let who = py_strip_ref(s);
            if who.is_empty() || who == "?" {
                return (Bucket::Missing, Cow::Borrowed(""));
            }
            if who == "leif" {
                let text = py_lstrip(&py_field_str(r.text.as_ref()));
                if envelopes().iter().any(|rx| rx.is_match(&text)) {
                    return (Bucket::Suspect, Cow::Borrowed(who));
                }
                if review_heads().iter().any(|rx| rx.is_match(&text)) {
                    return (Bucket::Review, Cow::Borrowed(who));
                }
            }
            return (Bucket::Ok, Cow::Borrowed(who));
        }
    }
    // exotic path (missing / empty / non-string who): exact Python semantics, owned result
    let who = py_strip(&py_field_str(r.who.as_ref()));
    if who.is_empty() || who == "?" {
        return (Bucket::Missing, Cow::Owned(who));
    }
    if who == "leif" {
        let text = py_lstrip(&py_field_str(r.text.as_ref()));
        if envelopes().iter().any(|rx| rx.is_match(&text)) {
            return (Bucket::Suspect, Cow::Owned(who));
        }
        if review_heads().iter().any(|rx| rx.is_match(&text)) {
            return (Bucket::Review, Cow::Owned(who));
        }
    }
    (Bucket::Ok, Cow::Owned(who))
}

/// Round-11 bounded change: one contiguous chunk of rows, audited independently.
/// Order-stable merge reproduces sequential semantics exactly:
///  - who_order: chunks are contiguous in row order, so concatenating their first-sighting
///    orders and deduping keeps the global first-seen order (top_who tie order invariant);
///  - counts sum;
///  - first_at/last_at combine by the same <=/>= bound rule (equal strings interchangeable);
///  - samples: candidates carry their GLOBAL row index; sorting by index and replaying the
///    original shared caps (missing/suspect <5, review <8) reproduces the sequential push
///    sequence exactly — acceptance per kind is a prefix (the shared length is monotone), so
///    each chunk keeping its first 24 candidates per kind can never drop a candidate the
///    sequential run would have pushed (at most 8 are ever pushed in total).
struct ChunkResult {
    total: u64,
    missing: u64,
    suspect: u64,
    review: u64,
    broken: u64,
    who_order: Vec<String>,
    who_counts: HashMap<String, u64>,
    first_at: Option<String>,
    last_at: Option<String>,
    samples: Vec<(usize, u8, String)>, // (global row index, kind 0=missing 1=suspect 2=review, preview)
}

fn audit_slice(lines: &[&str], base: usize) -> ChunkResult {
    let mut r = ChunkResult {
        total: 0,
        missing: 0,
        suspect: 0,
        review: 0,
        broken: 0,
        who_order: Vec::new(),
        who_counts: HashMap::new(),
        first_at: None,
        last_at: None,
        samples: Vec::new(),
    };
    let mut kept = [0usize; 3];
    for (i, line0) in lines.iter().enumerate() {
        let line = py_strip_ref(line0); // round-3: borrowed trim
        if line.is_empty() {
            continue;
        }
        if !line.starts_with('{') {
            r.broken += 1;
            continue;
        }
        let row: Row = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => {
                r.broken += 1;
                continue;
            }
        };
        r.total += 1;
        if let Some(at) = row.at.as_ref() {
            if let Value::String(s) = at {
                if !s.is_empty() {
                    match &r.first_at {
                        Some(cur) if cur <= s => {}
                        _ => r.first_at = Some(s.clone()),
                    }
                    match &r.last_at {
                        Some(cur) if cur >= s => {}
                        _ => r.last_at = Some(s.clone()),
                    }
                }
            }
        }
        let (bucket, who) = classify_talk(&row);
        match bucket {
            Bucket::Missing => {
                r.missing += 1;
                if kept[0] < 24 {
                    kept[0] += 1;
                    let cut: String = line.chars().take(120).collect();
                    r.samples.push((base + i, 0, format!("missing: {cut}")));
                }
                continue;
            }
            Bucket::Ok | Bucket::Suspect | Bucket::Review => {
                match r.who_counts.get_mut(who.as_ref()) {
                    Some(c) => *c += 1,
                    None => {
                        r.who_order.push(who.to_string());
                        r.who_counts.insert(who.to_string(), 1);
                    }
                }
            }
        }
        match bucket {
            Bucket::Suspect => {
                r.suspect += 1;
                if kept[1] < 24 {
                    kept[1] += 1;
                    let text = py_lstrip(&py_field_str(row.text.as_ref()));
                    let cut: String = text.chars().take(120).collect();
                    r.samples.push((base + i, 1, format!("suspect: {cut}")));
                }
            }
            Bucket::Review => {
                r.review += 1;
                if kept[2] < 24 {
                    kept[2] += 1;
                    let text = py_lstrip(&py_field_str(row.text.as_ref()));
                    let cut: String = text.chars().take(120).collect();
                    r.samples.push((base + i, 2, format!("review: {cut}")));
                }
            }
            Bucket::Ok => {}
            Bucket::Missing => unreachable!("missing lines continue above"),
        }
    }
    r
}

// ---------------------------------------------------------------- mode A: audit parity

fn run_audit(path_arg: Option<&str>, nbytes: u64, as_json: bool) -> i32 {
    let path = match path_arg {
        Some(p) => p.to_string(),
        None => {
            if let Ok(v) = std::env::var("FOREMAN_TALK_LOG") {
                if !v.is_empty() {
                    v
                } else {
                    expand_tilde("~/dev/work-show/talk/log.jsonl")
                }
            } else {
                expand_tilde("~/dev/work-show/talk/log.jsonl")
            }
        }
    };
    let (blob, start) = match read_tail(&path, nbytes) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("speaker-guard: cannot read {path}: {e}");
            return 1;
        }
    };
    // Round-3 bounded change: decode in place when the tail is valid UTF-8 (the overwhelmingly
    // common case) - saves a full copy of the tail and ~30 MB RSS; the lossy fallback keeps the
    // exact prior semantics for invalid UTF-8.
    let lossy_fallback;
    let decoded: &str = match std::str::from_utf8(&blob) {
        Ok(s) => s,
        Err(_) => {
            lossy_fallback = String::from_utf8_lossy(&blob).into_owned();
            &lossy_fallback
        }
    };
    let mut lines: Vec<&str> = decoded.split('\n').collect();
    if start > 0 && !lines.is_empty() {
        lines.remove(0); // the first line may be cut mid-row
    }

    // Round-11 bounded change: audit contiguous chunks in parallel with an order-stable merge
    // (see ChunkResult). Small inputs stay sequential so tiny batches pay no thread cost.
    let np = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let workers = np.min(8);
    let nlines = lines.len();
    let results: Vec<ChunkResult> = if workers >= 2 && nlines >= workers * 4096 {
        let chunk = nlines.div_ceil(workers);
        std::thread::scope(|s| {
            let mut hs = Vec::with_capacity(workers);
            let mut off = 0usize;
            while off < nlines {
                let take = chunk.min(nlines - off);
                let sl = &lines[off..off + take];
                let base = off;
                hs.push(s.spawn(move || audit_slice(sl, base)));
                off += take;
            }
            hs.into_iter()
                .map(|h| h.join().expect("speaker-guard audit worker panicked"))
                .collect()
        })
    } else {
        vec![audit_slice(&lines, 0)]
    };

    let mut total: u64 = 0;
    let mut missing: u64 = 0;
    let mut suspect: u64 = 0;
    let mut review: u64 = 0;
    let mut broken: u64 = 0;
    let mut who_order: Vec<String> = Vec::new();
    let mut who_counts: HashMap<String, u64> = HashMap::new();
    let mut first_at: Option<String> = None;
    let mut last_at: Option<String> = None;
    let mut cand: Vec<(usize, u8, String)> = Vec::new();
    for cr in results {
        total += cr.total;
        missing += cr.missing;
        suspect += cr.suspect;
        review += cr.review;
        broken += cr.broken;
        for w in &cr.who_order {
            let c = cr.who_counts.get(w).copied().unwrap_or(0);
            match who_counts.get_mut(w) {
                Some(t) => *t += c,
                None => {
                    who_order.push(w.clone());
                    who_counts.insert(w.clone(), c);
                }
            }
        }
        if let Some(s) = cr.first_at {
            match &first_at {
                Some(cur) if cur.as_str() <= s.as_str() => {}
                _ => first_at = Some(s),
            }
        }
        if let Some(s) = cr.last_at {
            match &last_at {
                Some(cur) if cur.as_str() >= s.as_str() => {}
                _ => last_at = Some(s),
            }
        }
        cand.extend(cr.samples);
    }
    cand.sort_by_key(|c| c.0);
    let mut samples: Vec<String> = Vec::new();
    for (_, kind, s) in cand {
        let cap = if kind == 2 { 8 } else { 5 };
        if samples.len() < cap {
            samples.push(s);
        }
    }

    let verdict = if total == 0 {
        "FAIL-no-rows"
    } else if missing == 0 && suspect == 0 {
        "PASS"
    } else {
        "FAIL"
    };

    // top_who: stable sort by count desc (ties keep first-seen order), top 10 — Python sorted() is stable.
    let mut pairs: Vec<(String, u64)> = who_order
        .iter()
        .map(|w| (w.clone(), who_counts.get(w).copied().unwrap_or(0)))
        .collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs.truncate(10);

    if as_json {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str("  \"log\": ");
        json_escape_into(&mut out, &path);
        out.push_str(",\n");
        for (k, v) in [
            ("rows", total),
            ("missing_who", missing),
            ("suspect_leif", suspect),
            ("review_leif", review),
            ("broken_lines", broken),
        ] {
            out.push_str(&format!("  \"{k}\": {v},\n"));
        }
        for (k, v) in [("first_at", &first_at), ("last_at", &last_at)] {
            out.push_str(&format!("  \"{k}\": "));
            match v {
                Some(s) => json_escape_into(&mut out, s),
                None => out.push_str("null"),
            }
            out.push_str(",\n");
        }
        out.push_str("  \"top_who\": ");
        if pairs.is_empty() {
            out.push_str("[],\n");
        } else {
            out.push_str("[\n");
            for (i, (w, c)) in pairs.iter().enumerate() {
                out.push_str("    [\n      ");
                json_escape_into(&mut out, w);
                out.push_str(",\n      ");
                out.push_str(&c.to_string());
                out.push_str("\n    ]");
                if i + 1 < pairs.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("  ],\n");
        }
        out.push_str("  \"samples\": ");
        if samples.is_empty() {
            out.push_str("[],\n");
        } else {
            out.push_str("[\n");
            for (i, s) in samples.iter().enumerate() {
                out.push_str("    ");
                json_escape_into(&mut out, s);
                if i + 1 < samples.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("  ],\n");
        }
        out.push_str("  \"verdict\": ");
        json_escape_into(&mut out, verdict);
        out.push_str("\n}\n");
        print!("{out}");
    } else {
        let fa = first_at.as_deref().unwrap_or("None");
        let la = last_at.as_deref().unwrap_or("None");
        println!(
            "{path}: rows={total} missing_who={missing} suspect_leif={suspect} review_leif={review} broken={broken} range={fa}..{la} verdict={verdict}"
        );
        for s in &samples {
            println!("  {s}");
        }
    }
    if verdict == "PASS" {
        0
    } else {
        1
    }
}

fn expand_tilde(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("~/") {
        if let Ok(h) = std::env::var("HOME") {
            return format!("{h}/{rest}");
        }
    }
    p.to_string()
}

// ---------------------------------------------------------------- mode B: per-line schema verdicts

#[derive(PartialEq, Clone, Copy, Debug)]
enum Schema {
    Talk,
    Aggregate,
    Mail,
    Feed,
    MailApi,
    Thread,
    Mailbox,
    None_,
    Broken,
}

fn classify_line(v: &Value, parsed: bool) -> (Schema, bool, String, serde_json::Map<String, Value>) {
    // returns (schema, known, speaker_or_why, extra fields)
    let mut extra = serde_json::Map::new();
    if !parsed {
        return (Schema::Broken, false, "invalid JSON (treated as no speaker field)".into(), extra);
    }
    if let Some(sp) = v.get("speaker") {
        // message.aggregate schema — the exact rules of repo:plan-work speaker_of.
        if let Some(why) = sp.get("SpeakerUnknown").and_then(|x| x.as_str()) {
            extra.insert("parse".into(), Value::String("ok".into()));
            return (Schema::Aggregate, false, why.to_string(), extra);
        }
        if let Some(k) = sp.get("Known") {
            let name = k.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let channel = k.get("channel").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let source = k.get("source").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let direction = match k.get("direction").and_then(|x| x.as_str()) {
                Some("FromLeif") => "from_leif",
                Some("ToLeif") => "to_leif",
                _ => {
                    extra.insert("parse".into(), Value::String("ok".into()));
                    return (Schema::Aggregate, false, "no direction".into(), extra);
                }
            };
            let ok = !name.trim().is_empty()
                && !channel.trim().is_empty()
                && ["ApiField", "BubbleSide", "Header"].contains(&source.as_str());
            extra.insert("source".into(), Value::String(source));
            extra.insert("direction".into(), Value::String(direction.into()));
            extra.insert("parse".into(), Value::String("ok".into()));
            if ok {
                return (Schema::Aggregate, true, name, extra);
            }
            return (Schema::Aggregate, false, "name, channel or source missing".into(), extra);
        }
        extra.insert("parse".into(), Value::String("ok".into()));
        return (Schema::Aggregate, false, "speaker field is neither Known nor SpeakerUnknown".into(), extra);
    }
    if v.get("n").and_then(|x| x.as_u64()).is_some() {
        // talk.messages / foreman-feed row schema. Grounded in 300 real live rows sampled
        // 2026-12-31 (cell:talk.messages List): every row carries numeric `n`, `who` (full lane id
        // such as "foreman/win-5c02", or a system label such as "soak-canary"/"system") and `lane`
        // (the lane fragment). Field-first rule: `who` when present, else `lane`; text is NEVER
        // consulted - a "[trana-soak-watch]" prefix is a content marker, not a sender (ce.comms
        // audit win-b216 r3 canary-gap finding). Both blank => unknown, fail closed.
        extra.insert("parse".into(), Value::String("ok".into()));
        let who_val = py_strip(&py_field_str(v.get("who")));
        if !who_val.is_empty() && who_val != "?" {
            extra.insert("source".into(), Value::String("ApiField".into()));
            return (Schema::Feed, true, who_val, extra);
        }
        if let Some(lane) = v.get("lane").and_then(|x| x.as_str()) {
            let lane = lane.trim();
            if !lane.is_empty() {
                extra.insert("source".into(), Value::String("ApiField".into()));
                extra.insert("via".into(), Value::String("lane".into()));
                return (Schema::Feed, true, lane.to_string(), extra);
            }
        }
        return (Schema::Feed, false, "no who or lane field".into(), extra);
    }
    if v.get("who").is_some() {
        // talk log schema
        let who = py_strip(&py_field_str(v.get("who")));
        if who.is_empty() || who == "?" {
            extra.insert("parse".into(), Value::String("ok".into()));
            return (Schema::Talk, false, "no who".into(), extra);
        }
        let text = py_lstrip(&py_field_str(v.get("text")));
        if who == "leif" {
            if envelopes().iter().any(|rx| rx.is_match(&text)) {
                extra.insert("parse".into(), Value::String("ok".into()));
                return (Schema::Talk, false, "suspect: automation envelope, content-inferred leif".into(), extra);
            }
            if review_heads().iter().any(|rx| rx.is_match(&text)) {
                extra.insert("parse".into(), Value::String("ok".into()));
                return (Schema::Talk, false, "review: relay head, unconfirmed from a field".into(), extra);
            }
        }
        extra.insert("parse".into(), Value::String("ok".into()));
        return (Schema::Talk, true, who, extra);
    }
    if let Some(fh) = v.get("from_h").and_then(|x| x.as_str()) {
        if !fh.trim().is_empty() {
            extra.insert("source".into(), Value::String("Header".into()));
            extra.insert("parse".into(), Value::String("ok".into()));
            return (Schema::Mail, true, fh.to_string(), extra);
        }
    }
    if v.get("message_id").is_some() {
        // mail.imap-reader Search row schema. Grounded in 50 real live rows sampled
        // 2027-01-01 (cell:mail.imap-reader Search INBOX+Sent): every row carries the channel's
        // own envelope field `from` ("Display Name <addr>"), plus message_id/uid/to/subject.
        // The envelope field IS the identity; subject/body/text are NEVER consulted. Empty or
        // absent `from` => unknown, fail closed.
        extra.insert("parse".into(), Value::String("ok".into()));
        let fr = py_strip(&py_field_str(v.get("from")));
        if !fr.is_empty() && fr != "?" {
            extra.insert("source".into(), Value::String("Header".into()));
            return (Schema::MailApi, true, fr, extra);
        }
        return (Schema::MailApi, false, "no from field".into(), extra);
    }
    if v.get("at_ms").and_then(|x| x.as_u64()).is_some() {
        // agent.thread-post / trana thread row schema. Grounded in real cell-read-back rows
        // (agent.thread-read Read, 2027-01-01): every row carries the cell's own stamp `by`
        // (key-derived from the caller's verified key, TRUSTED tier per the attribution skill)
        // and its short `label`. Speaker is `by` when present, else `label`; text is NEVER a
        // source. Neither => unknown, fail closed.
        extra.insert("parse".into(), Value::String("ok".into()));
        let by = py_strip(&py_field_str(v.get("by")));
        if !by.is_empty() && by != "?" {
            extra.insert("source".into(), Value::String("ApiField".into()));
            return (Schema::Thread, true, by, extra);
        }
        let label = py_strip(&py_field_str(v.get("label")));
        if !label.is_empty() && label != "?" {
            extra.insert("source".into(), Value::String("ApiField".into()));
            extra.insert("via".into(), Value::String("label".into()));
            return (Schema::Thread, true, label, extra);
        }
        return (Schema::Thread, false, "no by or label stamp".into(), extra);
    }
    if v.get("prompt").and_then(|x| x.as_str()).is_some() && v.get("instance").is_some() {
        // ce-fleet instance-mailbox row schema. Grounded in 46 real live rows sampled 2027-01-01
        // read-only from ~/dev/ce-fleet/state/instances.sqlite3 messages (claim-body shape: id,
        // instance, sender, receipt, digest, prompt, state, token, deadline). The DB `sender`
        // column is the TRANSPORT actor (often principal:local-operator), not the speaker. The
        // speaker is only the bus-written header: prompt's FIRST line "[sender: <who> · <trust>
        // · proof: ...]" (repo:ce-fleet lib/sender.py render/stamp; quote_forgeries guarantees a
        // header-looking body line can never sit first). Rules, fail closed:
        //   - no well-formed header line => unknown (a body opening "from foreman/x ..." is text,
        //     never a source);
        //   - who == "someone claiming to be Leif" (unverified leif claim) => unknown;
        //   - unverified who starting "Leif"/"Leif's voice" (leif or transcriber claim) => unknown;
        //   - otherwise who verbatim is the speaker (agent/device/system kinds are identified by
        //     the bus stamp itself); trust recorded as verified|unsigned in the extras.
        extra.insert("parse".into(), Value::String("ok".into()));
        let prompt = v.get("prompt").and_then(|x| x.as_str()).unwrap_or("");
        let first = prompt.split('\n').next().unwrap_or("").trim_end();
        let inner = if first.starts_with("[sender: ") && first.ends_with(']') {
            Some(&first[8..first.len() - 1])
        } else {
            None
        };
        let two: Vec<&str> = match inner {
            Some(s) => s.split(" \u{00b7} ").take(2).collect(),
            None => vec![],
        };
        let (who, trust) = match two.as_slice() {
            [w, t] => (*w, *t),
            _ => ("", ""),
        };
        if inner.is_none() {
            return (Schema::Mailbox, false, "no bus header line; body text is never a source".into(), extra);
        }
        if who.is_empty() || trust.is_empty() {
            return (Schema::Mailbox, false, "malformed bus header line".into(), extra);
        }
        let who = py_strip(&who.to_string());
        let trust = py_strip(&trust.to_string());
        if who == "someone claiming to be Leif" {
            return (Schema::Mailbox, false, "unverified leif claim: speaker not established".into(), extra);
        }
        let leif_claim = !trust.starts_with("verified")
            && (who == "Leif" || who.starts_with("Leif (") || who.starts_with("Leif's"));
        if leif_claim {
            return (Schema::Mailbox, false, "unverified leif/transcriber claim: speaker not established".into(), extra);
        }
        if who.is_empty() {
            return (Schema::Mailbox, false, "header carries no sender name".into(), extra);
        }
        extra.insert("source".into(), Value::String("Header".into()));
        extra.insert("trust".into(), Value::String(
            if trust.starts_with("verified") { "verified" } else { "unsigned" }.into()));
        return (Schema::Mailbox, true, who, extra);
    }
    extra.insert("parse".into(), Value::String("ok".into()));
    let _ = v.get("person"); // legacy person/direction strings are NOT a source, never consulted
    (Schema::None_, false, "the row has no speaker field".into(), extra)
}

fn schema_name(s: Schema) -> &'static str {
    match s {
        Schema::Talk => "talk",
        Schema::Aggregate => "aggregate",
        Schema::Mail => "mail",
        Schema::Feed => "feed",
        Schema::MailApi => "mail-api",
        Schema::Thread => "thread",
        Schema::Mailbox => "mailbox",
        Schema::None_ => "none",
        Schema::Broken => "broken",
    }
}

fn run_lines(path_arg: Option<&str>, nbytes: u64, require_known: bool) -> i32 {
    let path = path_arg
        .map(|p| p.to_string())
        .unwrap_or_else(|| expand_tilde("~/dev/work-show/talk/log.jsonl"));
    let (blob, start) = match read_tail(&path, nbytes) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("speaker-guard: cannot read {path}: {e}");
            return 1;
        }
    };
    // Round-10 bounded change: decode in place when the tail is valid UTF-8 (identical pattern to
    // round 3's audit path) - removes a full copy of the tail (~30 MB alloc+memcpy per call) and
    // the per-line owned trim String; the lossy fallback keeps byte-identical semantics for
    // invalid UTF-8 (verified by tests/fixtures/badutf8.jsonl against the r9 baseline).
    let lossy_fallback;
    let decoded: &str = match std::str::from_utf8(&blob) {
        Ok(s) => s,
        Err(_) => {
            lossy_fallback = String::from_utf8_lossy(&blob).into_owned();
            &lossy_fallback
        }
    };
    let mut lines: Vec<&str> = decoded.split('\n').collect();
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    let mut n = 0u64;
    let mut unknown = 0u64;
    for line in lines {
        let line = py_strip_ref(line); // round-10: borrowed trim (was an owned String per line)
        if line.is_empty() {
            continue;
        }
        n += 1;
        let parsed = line.starts_with('{');
        let v: Value = if parsed {
            serde_json::from_str(&line).unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        let parsed_ok = parsed && v.is_object();
        let (schema, known, who, extra) = if parsed && !v.is_object() {
            // a JSON array/number line: whocheck-style, it carries no speaker field
            (Schema::None_, false, "the row has no speaker field".into(), serde_json::Map::new())
        } else {
            classify_line(&v, parsed_ok)
        };
        let mut row = serde_json::Map::new();
        row.insert("i".into(), Value::from(n));
        row.insert("schema".into(), Value::String(schema_name(schema).into()));
        row.insert("verdict".into(), Value::String(if known { "known" } else { "unknown" }.into()));
        if known {
            row.insert("speaker".into(), Value::String(who.clone()));
        } else {
            row.insert("why".into(), Value::String(who.clone()));
            unknown += 1;
        }
        for (k, val) in extra {
            row.insert(k, val);
        }
        let _ = serde_json::to_writer(&mut w, &Value::Object(row));
        let _ = w.write_all(b"\n");
    }
    let _ = w.flush();
    if require_known && unknown > 0 {
        eprintln!("speaker-guard: {unknown} of {n} lines unknown — nothing may be drafted or done on them");
        return 1;
    }
    0
}

// ---------------------------------------------------------------- main

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut nbytes: u64 = 30_000_000;
    let mut log: Option<String> = None;
    let mut as_json = false;
    let mut format = "audit";
    let mut require_known = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--bytes" => {
                i += 1;
                nbytes = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(nbytes);
            }
            "--log" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    log = Some(s.clone());
                }
            }
            "--json" => as_json = true,
            "--format" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    format = s.as_str();
                }
            }
            "--require-known" => require_known = true,
            "-h" | "--help" => {
                println!("speaker-guard [--bytes N] [--log PATH] [--json] [--format audit|lines] [--require-known]");
                return;
            }
            other => {
                eprintln!("speaker-guard: unknown argument {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let code = match format {
        "audit" => run_audit(log.as_deref(), nbytes, as_json),
        "lines" => run_lines(log.as_deref(), nbytes, require_known),
        other => {
            eprintln!("speaker-guard: unknown format {other}");
            std::process::exit(2);
        }
    };
    std::process::exit(code);
}
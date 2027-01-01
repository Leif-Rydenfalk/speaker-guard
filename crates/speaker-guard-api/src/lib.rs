//! `speaker.guard`: know WHO said each line before you act. A line's speaker is what the
//! channel's own field, bubble side or header says — never a summary, never the words
//! themselves. Cannot tell? Verdict is `unknown` and nothing may be drafted or done on it.
//! Types only: depend on this crate to call the cell. Op 1 is the health contract every
//! cell exports (rust-stack docs/CELL-RECIPE.md).

ce_wire::api! {
    api SpeakerGuard = "speaker.guard", version 1;
    types {
        /// Health contract: these three fields, in this order, in every cell.
        pub struct Health { pub ok: bool, pub version: String, pub uptime_s: u64 }
        /// One line's verdict — exactly the reference binary's `--format lines` record.
        /// Fields are the wire's strings; a field the binary omitted is "".
        pub struct Verdict {
            pub i: u32,
            pub parse: String,
            pub schema: String,
            pub source: String,
            pub speaker: String,
            pub trust: String,
            pub verdict: String,
            pub why: String,
        }
        /// `lines`: raw JSONL lines inline (at most 8 MB total). `lines_file`: a contained
        /// path ($HOME or /tmp, no traversal, must be a file) — exactly one of the two.
        /// `require_known`: act gate — any unknown verdict makes `ok` false and `act_gate` true.
        pub struct CheckReq { pub lines: Vec<String>, pub lines_file: String, pub require_known: bool }
        /// `ok` false with `error` set on a rejected/missing input (fail closed, never a guess).
        /// `act_gate` is true only when `require_known` was set and the gate tripped.
        pub struct CheckResp {
            pub ok: bool,
            pub error: String,
            pub total: u32,
            pub unknown: u32,
            pub act_gate: bool,
            pub verdicts: Vec<Verdict>,
            pub stderr: String,
            pub ms: u64,
        }
        /// `log`: contained path ($HOME or /tmp). `bytes`: tail size, default 30000000,
        /// at most 67108864.
        pub struct AuditReq { pub log: String, pub bytes: u32 }
        /// `summary` is the reference binary's `--json` audit summary verbatim (JSON text),
        /// so its schema can evolve without a wire change; `error` set = fail closed.
        pub struct AuditResp { pub ok: bool, pub error: String, pub exit: i32, pub summary: String, pub ms: u64 }
    }
    ops {
        1 => HealthOp(()) -> Health, needs "speaker.guard:health";
        2 => Check(CheckReq) -> CheckResp, needs "speaker.guard:check";
        3 => Audit(AuditReq) -> AuditResp, needs "speaker.guard:audit";
    }
}
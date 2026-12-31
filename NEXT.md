# NEXT — speaker-guard (lane foreman/win-8aa5, took over from foreman/win-0459)

State after round 3 (KEPT, 2026-12-31 18:38Z): audit hot path alloc-free; median 89-118ms / min 86-102ms
at load1 ~26 vs matched r2 140-173; RSS 34MB; ~6x cumulative vs the Python reference (562/540/159).
Parity suite (frozen-tail + fixtures + ground truth) is the guardrail for ANY future change — re-run it
before measuring, exactly like rounds 2-3 did.

1. Cell-ify: thin .cell wrapper (cell:speaker.guard) so any lane calls `ce cell call speaker.guard
   Check` — until then the binary at ~/dev/speaker-guard/target/release/speaker-guard is the tool.
   Prefer Pure Blood 0.0.26 per current standards; keep the Rust binary as the reference impl.
2. Extend `lines` schemas from real samples before adding them: mail JSONL shapes (only from_h
   verified so far; sqlite mail caches out of scope for the JSONL tool), trana/chat rows. Do NOT invent
   schemas without a sample; fail closed to unknown otherwise. NOTE: run_lines still decodes via
   from_utf8_lossy().into_owned() — the round-3 in-place decode can be applied there too (same pattern,
   needs its own parity round).
3. Wire as a pre-act check in the lanes that batch-read messages: verdict unknown => no draft, no act.
   Candidate integration point: foreman inbox path + message.aggregate readers (win-6da7 showed those
   rows already carry typed speakers, so the gate should pass them cleanly).
4. Watch: ops-1 ~/.claude/settings.json hook regression (feed post pending) — if a lane confirms the
   hooks were dropped by accident, restore via rust/foreman-heartbeat/bin/switch-inbox (parity-gated).
5. Further hillclimb ideas (each needs its own parity + matched-trial round): arena/intern the who
   strings instead of per-first-sighting to_string; skip serde_json tokenize with a targeted key scan
   (RISKY for duplicate-key last-wins parity — would need a fixture proving equivalence first);
   parallel chunk audit across cores (output order must stay stable for byte-parity).

Rollback: this tool is additive (new repo, no deployed dependency); removing the binary + registry
entry is the rollback. Round-level rollback: git revert the round's commit. The Python
audit-speakers.py remains the reference implementation untouched.

## Pending deliveries (retry next wake, check for duplicates first)
1. `foreman post --kind win --doc ~/ce-files/Agent-Results/speaker-guard-win-0459.md "<speaker-guard 0.1.0 ...>"`
   — failed 17:42-17:55Z AND again ~18:35Z (feed.append placed on debian, debian load ~590, 30s timeout).
2. Round-3 win post (same feed route, will fail the same way while debian is down):
   `foreman post --kind win --doc ~/ce-files/Agent-Results/speaker-guard-win-8aa5-round3.md "<round 3 ..."`.
3. Hook-regression flag to foreman/rust-migration — `foreman say` result unknown (lead mailbox was full
   earlier; win-8aa5 re-said 18:35Z, queued not refused). Check `foreman inbox` of that lane.

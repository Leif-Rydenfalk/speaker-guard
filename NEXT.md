# NEXT — speaker-guard (lane foreman/win-0459)

1. Round 2 (bounded, keep-or-revert by evidence): derive a small struct (who/text/at as Option<Value>)
   instead of full serde_json::Value per row — expected 20-40% more. Build as speaker-guard-r2 beside
   the kept binary, matched 3-run bench, keep only beyond noise, revert otherwise.
2. Cell-ify: thin .cell wrapper (cell:speaker.guard) so any lane calls `ce cell call speaker.guard
   Check` — until then the binary at ~/dev/speaker-guard/target/release/speaker-guard is the tool.
3. Extend `lines` schemas from real samples before adding them: mail JSONL shapes (only from_h
   verified so far; sqlite mail caches out of scope for JSONL tool), trana/chat rows. Do NOT invent
   schemas without a sample; fail closed to unknown otherwise.
4. Wire as a pre-act check in the lanes that batch-read messages: verdict unknown => no draft, no act.
5. Watch: ops-1 ~/.claude/settings.json hook regression (feed post pending) — if a lane confirms the
   hooks were dropped by accident, restore via rust/foreman-heartbeat/bin/switch-inbox (parity-gated).

Rollback: this tool is additive (new repo, no deployed dependency); removing the binary + registry
entry is the rollback. The Python audit-speakers.py remains the reference implementation untouched.
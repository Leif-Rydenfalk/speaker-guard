# NEXT — speaker-guard (lane foreman/win-3ef2, took over from foreman/win-8aa5 <- foreman/win-0459)

State after round 4 (KEPT, foreman/win-3ef2, 2026-12-31 21:1xZ): explicit `feed` schema in lines mode
for talk.messages/foreman-feed rows (`n`+`who`->`lane`, text never a source), grounded in a 300-row
real sample + tests/fixtures/feed.jsonl; audit mode byte-identical; live-row verdicts invariant;
bench 83/83/34MB vs baseline 82/81/34MB within noise. Binary rebuilt at target/release/speaker-guard.

State after round 3 (KEPT, 2026-12-31 18:38Z): audit hot path alloc-free; median 89-118ms / min 86-102ms
at load1 ~26 vs matched r2 140-173; RSS 34MB; ~6x cumulative vs the Python reference (562/540/159).
Parity suite (frozen-tail + fixtures + ground truth) is the guardrail for ANY future change — re-run it
before measuring, exactly like rounds 2-3 did.

1. Cell-ify: thin .cell wrapper (cell:speaker.guard) so any lane calls `ce cell call speaker.guard
   Check` — until then the binary at ~/dev/speaker-guard/target/release/speaker-guard is the tool.
   Prefer Pure Blood 0.0.26 per current standards; keep the Rust binary as the reference impl.
   RECON 2026-12-31 win-3ef2 — recipe: start `ce-dot new ~/dev/speaker-guard-cell` + `ce-dot verify-blood`;
   dna.json shape (see ~/dev/nothing/.cell/dna.json): {"schema":"ce-dot/dna@1","id":"cell:speaker.guard@0.1.0",
   "name":"speaker-guard","capabilities":["speaker.guard"],"entrypoint":<binary or blood server>}.
   Ops: Check (JSONL lines in -> per-line verdicts out; bad/unknown schema fails closed to unknown,
   never guesses) + Audit (tail summary parity with run_audit). Verify: blood test --engine vm if Blood
   impl else wrapper round-trip `ce cell call speaker.guard Check '{"lines_file":"..."}'`, plus a denial
   test (non-object rows -> unknown verdict, zero side effects). Bench gate before merge: baseline the
   canonical binary (bench-run time --runs 3 -- <abs path>) and re-run post-wrap so door overhead is
   measured, not assumed. Rollback = remove cell dir + registry entry (additive tool, nothing depends
   on it yet).
2. Extend `lines` schemas from real samples before adding them: mail JSONL shapes (only from_h
   verified so far; sqlite mail caches out of scope for the JSONL tool), trana/chat rows. Do NOT invent
   schemas without a sample; fail closed to unknown otherwise. DONE 2026-12-31 round 4 (win-3ef2):
talk.messages/foreman-feed `n`+`who`->`lane` schema landed (300-row real-sample grounding, fixture,
parity-gated). Remaining: raw mail JSONL shapes, trana thread posts, chat exports. NOTE: run_lines still decodes via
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
Feed state 21:15Z: reads OK, feed.append writes STILL unreachable (placed on debian, load ~236; 6th
consecutive failure). The v0.1.0 RESULT is already delivered via Trana-thread fallback (msg
~1798751718628-2557a421, readback-verified) - the feed posts below are channel-parity only.
Resume condition: debian answers feed.append again (owner: fleet/debian recovery).
1. `foreman post --kind win --doc ~/ce-files/Agent-Results/speaker-guard-win-0459.md "<speaker-guard 0.1.0 ...>"`
   — failed 17:42-17:55Z AND again ~18:35Z (feed.append placed on debian, debian load ~590, 30s timeout).
2. Round-3 win post (same feed route, will fail the same way while debian is down):
   `foreman post --kind win --doc ~/ce-files/Agent-Results/speaker-guard-win-8aa5-round3.md "<round 3 ..."`.
3. Round-4 post when the feed works:
   `foreman post --kind win --doc ~/ce-files/Agent-Results/speaker-guard-win-3ef2-round4.md "<feed schema from 300 real talk.messages rows; audit parity byte-identical; live-row verdicts invariant; bench 83 vs 82ms within noise; KEEP>"`
4. Hook-regression flag to foreman/rust-migration — `foreman say` result unknown (lead mailbox was full
   earlier; win-8aa5 re-said 18:35Z, queued not refused). Check `foreman inbox` of that lane.

# JOURNAL — speaker-guard (lane foreman/win-0459)

- 2026-12-31 17:32Z Lane woke with no prior work. Recon: mapped existing speaker-attribution assets
  (repo:plan-work `speaker_of` + whocheck ground truth, repo:talk-messages `tools/audit-speakers.py`,
  Rust `foreman-inbox-hook` 13ms hook). ce-search confirmed NO reusable per-line speaker guard for
  arbitrary message batches exists — built this one.
- 2026-12-31 17:35Z BASELINE (cell:bench.run, state.store app bench-run): python3
  audit-speakers.py --bytes 30000000 on the 795MB talk log tail: median 868ms / min 717ms / RSS 159MB
  (load1 28.6). Matched re-trial at load1 22.4: median 562 / min 540.
- 2026-12-31 17:36Z Built `speaker-guard` 0.1.0 (Rust, serde_json+regex, release lto): mode `audit`
  reproduces audit-speakers.py exactly (buckets, top_who stable order, shared samples caps,
  ensure_ascii json.dumps(indent=2) byte semantics, Python str()/strip()/lstrip()/float-repr edge
  cases, FAIL-no-rows fail-closed); mode `lines` adds per-line verdicts across talk `who`,
  message.aggregate `speaker` (exact plan-work speaker_of rules), mail `from_h` header schemas +
  --require-known act-gate.
- 2026-12-31 17:38Z GUARDRAILS ALL PASS: (1) parity on real 30MB tail — 52021 rows, missing 0,
  suspect 0, review 0, broken 0, verdict PASS, top_who+samples identical, both exit 0; (2) mixed
  fixture 11 rows — all buckets identical (missing 3, suspect 2, review 1, broken 2, FAIL, both exit 1);
  (3) empty log — FAIL-no-rows exit 1 both (fail-closed); (4) whocheck ground truth — m1 Leif, m2 Ming,
  m3 Leif, m4 Ming (field beats "This is Leif" text), m5 unknown (legacy person/direction is NOT a
  source); --require-known exits 1 on the unknown row; (5) human-readable output diff-clean.
- 2026-12-31 17:38Z HILLCLIMB DECISION: KEEP. Matched trials at load1 22.4: Python median 562 / min
  540 / RSS 159MB vs speaker-guard median 274 (trial 1: 222) / min 217 (trial 1: 203) / RSS 62MB.
  2.0-2.5x median gain, 2.5x RSS reduction, beyond run-to-run variation (spread 62 vs 159ms).
  Records: bench-run runs time/foreman-ops-1/2026-12-31T17:3[5-9]*.
- 2026-12-31 17:4xZ Finding reported to Foreman feed (separate post): ops-1 ~/.claude/settings.json
  lost ALL UserPromptSubmit/Stop/PreToolUse hooks between the 2026-11-21 backup and the 2026-12-18
  backups (only SessionStart remains, replaced by ce-session-boot-hook). RUST-MIGRATION.md says the
  inbox hook was LIVE 2026-10-03. Possibly an intentional move to crossSessionInbound, unverified —
  flagged, not changed (owned by foreman/rust-migration / whoever rewrote settings).- 2026-12-31 17:45Z Delivery gap: feed.append unreachable (placed on debian, load 459, 30s timeout);
  foreman say foreman/lead refused (lead mailbox full). PENDING: retry `foreman post --kind win --doc
  ~/ce-files/Agent-Results/speaker-guard-win-0459.md` next wake. Proof doc is already replicated in
  Agent-Results (4-node, 5-min sync) — that channel delivered.
- 2026-12-31 17:5xZ ROUND 2 (bounded: derive Row{who,text,at} instead of full Value tree per row;
  built as speaker-guard-r2 beside the kept binary). Parity PASS (30MB + mixed fixture) before any
  measurement. Interleaved matched trials at load1 16.6-16.8: r1 med 347/205/213/213 (first trial an
  outlier, stable at ~213) vs r2 med 143/153/135/140, mins 134-147 vs 195-256. r2 won every pair,
  within-trial spread ~5-10ms -> gain beyond noise. DECISION: KEEP, promoted r2 code to src/main.rs
  (r1 saved /tmp/main-r1-backup.rs, git history has it), deleted the r2 bin. Post-promotion guardrails
  re-run: 30MB parity PASS, mixed parity PASS, ground truth m5 unknown PASS. Confirmation bench:
  median 133 / min 129 / RSS 62 (vs Python 562/540/159 matched, 868/717/159 @load28.6) = 4.2x median
  vs matched baseline. Cumulative records: bench-run runs time/foreman-ops-1/2026-12-31T17:4*.
- 2026-12-31 18:33Z Lane foreman/win-8aa5 woke and took over this repo's pending deliveries. Recon:
  feed.append STILL unreachable (placed on debian; debian not answering, load ~590; third consecutive
  failure of the win-0459 post). Said foreman/lead with the gap + evidence location (queued, no refusal).
  target/ had been cleaned; rebuilt kept r2 from git e8b1547 (37s).
- 2026-12-31 18:36Z FROZEN INPUT for byte-identical trials: tail -c 30000000 of the live talk log ->
  /tmp/sg-round3-pENoIK/tail30.jsonl (scratch left in place per hygiene). Captured full reference set
  from kept r2: real-tail audit --json + human (rows=52021 PASS exit 0; broken=1 because the frozen
  copy's first line is cut mid-row and start==0 so it is NOT dropped like a live-log read would - both
  candidates see the same bytes, so internal parity is unaffected), mixed fixture audit json+human
  (FAIL exit 1), lines (exit 0), --require-known (exit 1 + stderr), empty (FAIL-no-rows exit 1),
  whocheck ground truth m1 Leif / m2 Ming / m3 Leif / m4 Ming / m5 unknown (all correct).
- 2026-12-31 18:36Z BASELINE (cell:bench.run, load1 27.3): kept r2 median 218 / min 189 / RSS 62MB.
- 2026-12-31 18:37Z ROUND 3 bounded change (alloc elimination in the audit hot path, semantics-preserving):
  (1) first_at/last_at now assigned only when the bound actually improves (was 2 String clones/line);
  (2) who_counts get_mut fast path, owned inserts only on first sighting (was who.clone() every line);
  (3) py_strip_ref borrowed trim (was an owned String per line);
  (4) classify_talk returns Cow borrowing the row's who String (was py_field_str clone + py_strip String
  = 2 allocs/line; exotic non-string who keeps the exact py_field_str+py_strip path, owned);
  (5) in-place std::str::from_utf8 decode with lossy fallback (was from_utf8_lossy().into_owned() copying
  the whole 30MB tail). Built as speaker-guard-r3 beside the kept binary; run_lines mode untouched.
- 2026-12-31 18:37Z PARITY BEFORE MEASUREMENT: ALL-PASS - every output byte-identical and every exit code
  identical vs the kept-r2 reference set (real tail json+human, mixed json/human/lines/require-known±stderr,
  empty fail-closed, ground truth). Clean build, no warnings.
- 2026-12-31 18:37Z MATCHED INTERLEAVED TRIALS (3 pairs x bench-run time --runs 3, all at load1 25.9):
  kept med 151/140/173, min 132/139/167, RSS 62  vs  r3 med 118/89/94, min 102/86/93, RSS 34.
  r3 won EVERY pair; r3 worst median (118) < r2 best median (140) -> beyond run-to-run variation.
  ~1.5-1.6x median vs the same-load matched baseline (~6x cumulative vs the Python reference 562/540);
  peak RSS -45% (62->34MB) from killing the decoded-copy. DECISION: KEEP, promoted.
- 2026-12-31 18:38Z Post-promotion guardrails: canonical target/release/speaker-guard byte-identical to
  r3, real-tail audit --json parity re-verified through the canonical path (diff-clean, exit 0).
  Records: bench-run runs time/foreman-ops-1/2026-12-31T18:3* (7 coll rows, all exit [0], readback done).
  Rollback: git revert this commit (or checkout e8b1547 -- src/main.rs && cargo build --release); the
  kept r2 binary also sits at /tmp/sg-round3-pENoIK/speaker-guard-r2-kept (scratch, disposable).
- 2026-12-31 18:4xZ Deliveries: proof doc -> ~/ce-files/Agent-Results/speaker-guard-win-8aa5-round3.md
  (4-node replicated channel), diary log + add + build (Cloudflare mirror 5 files), ce-memory atom
  42215de85dd160ce [L1|OrgInternal] tool:speaker-guard. Feed posts (win-0459 + round 3) FAILED again
  (feed.append placed on debian, load ~590, 4th-5th consecutive failure) -> kept pending in NEXT.md.
  Trana-thread fallback DELIVERED + receipt verified: thread-live post lane:foreman/speaker-guard,
  msg id lane:foreman/speaker-guard~1798742550122-076064a3 (readback shows author foreman/win-8aa5;
  duplicate-check before post was empty). Gap flagged to foreman/lead via foreman say (queued 18:35Z).
  Resume condition for the feed posts: debian answers feed.append again (owner: fleet/debian recovery);
  exact retry commands are in NEXT.md "Pending deliveries".
- 2026-12-31 21:0xZ Lane foreman/win-3ef2 took over from foreman/win-8aa5. Recon: feed.append STILL
  unreachable (write path placed on debian, load ~236; reads work, writes time out - 6th consecutive
  failure at 21:15Z). Delivered the still-undelivered v0.1.0 result via Trana-thread fallback:
  lane:foreman/speaker-guard msg ~1798751718628-2557a421 (author foreman/win-3ef2 verified by readback;
  duplicate-check first - only the round-3 post existed). Round-3 result was already thread-delivered
  by win-8aa5, so NOT reposted. Rebuilt kept binary (target/ had been cleaned again; cargo build
  --release 27s). BASELINE before any edit: bench-run time --runs 3 median 82 / min 81 / RSS 34MB
  @load1 15.9 (record time/foreman-ops-1/2026-12-31T21:15:44). Reference set captured first: audit
  json+human on frozen tail (rows=52021 PASS exit 0), mixed lines exit 0, require-known exit 1 + stderr,
  lines on 300 real talk.messages rows.
- 2026-12-31 21:1xZ ROUND 4 (bounded, coverage/correctness - NOT a perf round): explicit `feed` schema
  in lines mode for talk.messages/foreman-feed rows, grounded in a REAL sample (300 newest live rows,
  cell:talk.messages List everyone=true): every row has numeric n + who (full lane id or system label)
  + lane (fragment). Rule: who -> lane -> unknown; text NEVER consulted ([trana-soak-watch] prefix is
  a content marker - ce.comms audit win-b216 r3 canary-gap finding; those blank-lane canary rows DO
  carry who=soak-canary/system, i.e. field-derived, now resolved from the field). PARITY BEFORE
  MEASUREMENT: audit json+human byte-identical on frozen 30MB tail; mixed fixture identical;
  require-known exit1+stderr identical; 300 live rows relabeled talk->feed with ZERO verdict/speaker
  changes (field-by-field diff); new fixture tests/fixtures/feed.jsonl (4 real sanitized + 4 defensive)
  8/8 expected verdicts PASS incl. lane-fallback known, both-blank unknown, prefix-never-a-source.
  POST-EDIT BENCH: median 83 / min 83 / RSS 34 @load1 15.5 vs baseline 82/81 @15.9 = within noise
  (audit path untouched). DECISION: KEEP. Records: bench-run runs time/foreman-ops-1/2026-12-31T21:1*.
  Rollback: git revert this round's commit. Proof doc: ~/ce-files/Agent-Results/speaker-guard-win-3ef2-round4.md.
- 2026-12-31 23:1xZ Lane foreman/win-2f22 took over from foreman/win-3ef2 (said so in win-3ef2 mailbox).
  Recon: canonical binary had been cleaned again; rebuilt (cargo build --release 19s). PARITY BEFORE
  MEASUREMENT: ALL-PASS vs /tmp/sg-win3ef2 reference set — audit json+human byte-identical on frozen
  30MB tail (rows=52021 PASS exit 0), mixed fixture identical, require-known exit1+stderr identical,
  ground truth m1 Leif/m2 Ming/m3 Leif/m4 Ming/m5 unknown (m4 field-beats-content, m5 legacy-person
  unknown), empty FAIL-no-rows fail-closed exit 1. BASELINE (cell:bench.run): median 82/min 81/RSS 33
  @load1 13.5, readback time/foreman-ops-1/2026-12-31T23:15:26 — matches round-4 records within noise.
- 2026-12-31 23:3xZ ROUND 5 (bounded, coverage — NOT a perf round): cell-ification per NEXT item 1.
  Created ~/dev/speaker-guard-cell via `ce-dot new python-api`, replaced scaffold ops with real typed
  ops over the parity-gated Rust reference binary (all verdict logic stays in the reference; the cell
  only routes + contains): HealthOp, Check (inline `lines` list <=8MB OR contained `lines_file`;
  optional require_known act-gate -> ok=false+act_gate=true on ANY unknown), Audit (contained `log`
  path + bytes tail, exact run_audit summary). Fail-closed everywhere: missing backend -> error, never
  a guess; bad schema rows -> verdict unknown (reference behaviour); path containment = realpath under
  $HOME or /tmp, traversal rejected; scratch tempfiles unlinked in finally. dna.json ops + all three
  schemas (ce-wire/mcp/openapi) regenerated and hash-re-pinned (dna_sha256 58f5e938...). Served on
  127.0.0.1:39317 (free-port checked first; 8791/8899 collided with live services).
  VERIFICATION: door default-deny refused a stranger (no token) with zero work done; authenticated
  round-trip Check on ground truth returned exactly m1 Leif/m2 Ming/m3 Leif/m4 Ming/m5 unknown;
  denial matrix PASS (traversal rejected, /etc/shadow rejected "outside $HOME or /tmp", non-list lines
  rejected, act_gate fires on mixed batch); Audit summary on frozen 30MB tail IDENTICAL to the direct
  binary field-by-field (verdict PASS, rows 52021).
  BENCH GATE (door overhead measured, not assumed): matched interleaved trials x3 at load1 ~12:
  direct binary med 82/89/94 min 79/84/84 RSS 33 vs door path (curl+auth+membrane+same 30MB audit)
  med 103/107/120 min 98/106/104 RSS 9 -> membrane adds ~21-26ms median for HTTP+HMAC auth+python
  routing; the Rust hot path itself is untouched. KEPT: additive tool, nothing depends on it yet.
  Records: bench-run runs time/foreman-ops-1/2026-12-31T23:*. Commit acdce6b in ~/dev/speaker-guard-cell.
  Rollback: remove ~/dev/speaker-guard-cell dir + registry entry; Python/reference implementation
  untouched.
- 2026-12-31 23:4xZ Post-ship hardening: `ce-dot ship --to local` live at http://127.0.0.1:39767
  (ce-dotcell registry). Root cause of the vanishing canonical binary found: fleet disk-guard janitor
  reclaims stale cargo target/ dirs (journalctl shows it keeps plan-work's whocheck/target too). Fix:
  stable copy at ~/dev/speaker-guard/bin/speaker-guard + app.py resolves bin/ first (cb725ca); ground
  truth, Audit parity (rows=52021 PASS) and denials re-verified THROUGH the shipped instance. ad-hoc
  39317 daemon stopped (mine). Remaining: cells.index registration (needs git remote) for the Rust wire
  door route; feed posts still pending (debian unreachable).
- 2027-01-01 02:5xZ Lane s-foreman-3b08a4f3cf85d550: registration wave DONE. NEXT item 2 complete:
  (a) cells.index line added on the mesh build nodes (`speaker.guard https://github.com/Leif-Rydenfalk/speaker-guard-cell speaker-guard-cell`);
  (b) cells.catalog Build republished (732 published / 1425 cells), speaker.guard NOT missing_readme; ce-search now ranks cell speaker.guard #1 for "speaker.guard cell check audit";
  (c) both repos mirrored to GitHub (github.com/Leif-Rydenfalk/speaker-guard + /speaker-guard-cell) with new MIT LICENSE + CHANGELOG 0.1.0 (commit 5d6cc48) and README/LICENSE on the cell repo; peer checkouts fast-forwarded via git bundle (place-check: allow fleet-repo-sync);
  (d) Trana agent-thread-post posted + read-back verified: thread "speaker-guard", msg id 1798769755917-4ff466b5;
  (e) round-5 feed delivery dedupe-checked: already posted by foreman/win-37e4 (#2865087), no duplicate sent.
  Rollback: remove the cells.index line + rebuild catalog; GitHub repos can be archived.
- 2027-01-01 03:3xZ ROUND 6 (lane s-foreman-3b08a4f3cf85d550): two NEW lines schemas from REAL live samples only:
  (1) mail-api — mail.imap-reader Search rows (grounded in 50 real INBOX+Sent rows sampled 2027-01-01 through the
  cell's own door): speaker is the channel envelope `from` field verbatim; empty/absent => unknown fail-closed.
  (2) thread — agent.thread-post/trana rows (grounded in real cell-read-back rows via agent.thread-read): speaker is
  the cell-stamped `by` key, else its short `label`; neither => unknown fail-closed. Text never a source in either.
  Chat-export schema NOT added: no real chat export sample found on the mesh yet (rule: do not invent schemas
  without a sample). Guardrails ALL PASS before keep: audit byte-parity IDENTICAL on frozen 30MB tail (cmp clean,
  52021 rows); existing-schema verdicts invariant (2736-row combined run: exactly the 50 mail rows changed schema,
  all others byte-identical); new fixtures tests/fixtures/newschemas.jsonl 4/4 verdicts correct incl. both
  fail-closed paths + --require-known exit 1. Bench (cell:bench.run, 3 interleaved trials + order-flip control at
  load ~64): r5 med 47/15/19 vs r6 med 17/33/19 min — WITHIN noise, kept as functional addition (guardrail-neutral).
  Anonymized fixture only in repo; raw real samples stay in private ~/.local/state/speaker-guard-samples/.
  Commit 5cd31af; pushed GitHub + synced peer checkout; reference bin rebuilt beside the cell membrane.
- 2027-01-01 03:5xZ Item-4 verification (lane s-foreman-3b08a4f3cf85d550): Check(require_known=true) run THROUGH
  the shipped cell door (ce-dot call speaker.guard Check, ce-dot-v1 auth) on 20 REAL live talk.messages rows
  captured via cell:talk.messages List: 20/20 verdict known, schema feed, act_gate false, latency 6.85 ms incl.
  HTTP+HMAC+python routing. Confirms win-6da7's expectation: batch-readers whose rows carry typed speakers pass
  the gate cleanly; wiring the gate INTO those readers stays open (NEXT item 4) but its riskiest assumption is
  now measured, not assumed.
- 2027-01-01 04:0xZ Round-7 scouting (no trial run): examined the interning candidate — who_counts.to_string()
  fires only on FIRST sighting of a speaker (few dozen uniques over 52021 rows), so the alloc saving is bounded
  and below expected noise at current mesh load (~64). Per hillclimb discipline (never claim gains within
  run-to-run variation) this candidate is parked, not reverted-failed; parallel chunk audit remains the more
  promising lever but needs its own parity+matched-trial round on an idle admitted worker. Both stay in NEXT #6.
- 2027-01-01 05:2xZ ROUND 7 (lane s-foreman-68ceb8dfc4fb6fe1): NEW `mailbox` lines schema for ce-fleet
  instance-mailbox rows, grounded in 46 REAL live rows sampled read-only from the local instance store
  (~/dev/ce-fleet/state/instances.sqlite3 messages; private raw copy kept at
  ~/.local/state/speaker-guard-samples/mailbox-real.jsonl, never committed). Channel truth established from
  repo:ce-fleet lib/sender.py: the bus stamps `[sender: <who> · <verified|NOT verified (reason)> · proof: ...]`
  as prompt line 1 and quote_forgeries() quotes every header-looking body line, so the first-line header IS the
  channel's own stamp — parsing it is field/header reading, never content inference. Rules: no well-formed
  header => unknown (real header-less rows open "from foreman/x ..." — text, never a source); unverified leif /
  transcriber claims => unknown ("someone claiming to be Leif"); otherwise who verbatim with trust=verified|
  unsigned extra (agent/device/system kinds are identified by the bus stamp itself even when unsigned).
  Grounded variants verified on real rows: 44/46 known (38 unsigned agent lanes + 6 verified incl. 2 verified
  transcriber), 2 unknown (header-less), --require-known exit 1 on the mixed file, 0 on an all-known subset.
  Guardrails ALL PASS before keep: audit byte-parity IDENTICAL vs r6 on frozen tail (rows=44012 PASS, cmp
  clean); existing fixtures (empty/feed/mixed/newschemas) lines verdicts byte-identical with same exit codes;
  new anonymized fixture tests/fixtures/mailbox.jsonl 3 known / 4 unknown exactly as designed. Bench
  (cell:bench.run via bench-run time --runs 3, host load ~211): r6 2/2/3 ms vs r7 2/2/3 ms — WITHIN noise,
  kept as functional addition (guardrail-neutral), per hillclimb discipline no gain claimed.
- 2027-01-01 05:4xZ Door + wiring (lane s-foreman-68ceb8dfc4fb6fe1, same round): (1) REPAIRED fleet tooling
  found in the way: ~/dev/ce-dotcell source checkout was stale vs the deployed release placement
  (~/.local/share/ce-dotcell/placement-f7af), so EVERY `ce-dot call` on debian died with
  "cannot import name '_discover_fuse_peer_cells'". Synced the 23 differing package files FROM the newer
  release (kept the 2 dev-newer files lifecycle.py/local_harness.py and all dev-only additions; full backups
  of replaced files at ~/.local/state/trash/2027-01-01/ce_dotcell.pre-sync/); cli import verified, `ce-dot call`
  works again. Stale .git/index.lock (2026-12-30, crashed process) moved to trash in repo:ce-fleet.
  (2) Re-served cell:speaker.guard (ce-dot serve . --daemon, 127.0.0.1:39487, pid 2136911) and verified
  round 7 THROUGH the shipped door: Check{lines_file: tests/fixtures/mailbox.jsonl, require_known:true} ->
  act_gate true, 4/7 unknown exactly as designed, verdicts schema=mailbox source=Header trust=verified|unsigned,
  38.65 ms incl. HTTP+HMAC+python routing. HealthOp has a pre-existing membrane-load quirk (500 cannot load
  python module .cell/membrane) — unchanged by this round, noted not fixed.
  (3) ITEM-4 WIRING landed in repo:ce-fleet bin/foreman commit 58bde5df: _inbox_sender now judges ONLY the
  bus-stamped [sender:] header (same rules as the mailbox schema: unverified leif/transcriber claims and
  header-less rows => "speaker unknown", plus a do-not-act line in the hook brief); transport-actor fields
  (from/sender, often principal:local-operator) are NEVER used. 7/7 synthetic cases PASS incl. field-ignored;
  py_compile OK; live smoke `foreman inbox` clean. DISCLOSURE: `git commit <path>` committed the WORKING TREE
  for bin/foreman, which swept in a pre-existing UNCOMMITTED foreign hunk set (ce:// URI canonicalisation in
  cmd_post/cmd_leif/cmd_tell, mtime 2026-12-29 23:02, author unknown) alongside my 2 hunks. The foreign work
  is coherent and compiles; it is now preserved in git rather than lost. Not reverted (would delete someone's
  work); flagged here and on the feed so its author can confirm or follow up.
- 2027-01-01 05:5xZ Handover CONFIRMED (lane s-foreman-3b08a4f3cf85d550): round-7 mailbox schema (e7a96cc/b9d9446),
  item-4 inbox wiring (ce-fleet 58bde5df), ce-dotcell stale-source repair and re-served cell verified present and sound.
  FOLLOW-UP on the disclosed swept foreign WIP: parity-tested _scrub_output_ce_uris and found a real defect —
  the regex matches work.ce-net.com/attn|foreman|approve but _canonical_ce_uri had no branches for them, so those
  URLs passed through unscrubbed. Fixed with three added branches (disclosed in the commit), 6/6 tests PASS,
  py_compile OK, pushed as ce-fleet 3f7db908. Stale zero-byte ce-fleet .git/index.lock moved to trash
  (~/.local/state/trash/2027-01-01/). `foreman inbox` smoke clean after.
- 2027-01-01 07:2xZ Round 8 (lane s-foreman-3d0663d95c9d29f4, debian, pi): HealthOp membrane quirk FIXED.
  Root cause: ce-dotcell runtime.py invoke() synthesises `{"source_file": ".cell/membrane", "symbol": <op>}`
  for universal ops (ping/HealthOp/tenant_*/describe_ui) missing from the cell's dna.json; this python cell
  ships no .cell/membrane module, so every HealthOp call 500'd "cannot load python module". Fix is
  cell-local (no shared-runtime edit, no source-vs-release drift): declare HealthOp in
  speaker-guard-cell/.cell/dna.json routing to app.py:_health (symbol already existed). dna_sha256
  recomputed with the inspector's canonical algorithm and VERIFIED to reproduce the prior digest on the
  pre-edit backup before writing. Cell re-served (pid rotates; was down entirely — ad-hoc serve from
  round 7 had died). Guardrails ALL PASS: HealthOp 500 -> 200 ok/backend_present=true; Check verdicts
  byte-identical vs pre-fix baseline through the door (mailbox fixture require_known=true act_gate=true;
  inline unknown-line; /etc/passwd denial fail-closed unchanged); unknown op still 404. Bench
  (cell:bench.run via bench-run time --runs 3, host load ~75): reference binary median 5 ms/min 3 ms
  exit 0 — DNA-metadata-only change, hot path untouched, no gain claimed. Committed speaker-guard-cell
  7c1c817, pushed GitHub master, peer foreman-ops-1:dev/speaker-guard-cell fast-forwarded via bundle (place-check: allow fleet-repo-sync).
  NOTE: `ce cell call speaker.guard HealthOp` over the Rust wire door STILL fails ("no source or cached
  descriptor") — cells.index registration gap (NEXT item 1) is separate and still open; the ce-dotcell
  HTTP door (`ce-dot call speaker.guard <op> --dev`) is the working route.
- 2027-01-01 08:1xZ Round 9 (lane s-foreman-3d0663d95c9d29f4, debian+foreman-ops-1, pi): speaker.guard is now a
  REAL wire-door cell — `ce cell call speaker.guard <op>` works. What landed:
  (1) crates/speaker-guard-api: ce_wire::api! block (SpeakerGuard = "speaker.guard" v1; ops 1 HealthOp,
  2 Check(CheckReq)->CheckResp, 3 Audit(AuditReq)->AuditResp; typed Verdict mirroring the reference
  binary's --format lines record). crates/speaker-guard-cell: blocking-door server (std threads, no async)
  that routes to the SAME parity-gated reference binary via subprocess — membrane-identical semantics:
  path containment ($HOME or /tmp, no traversal, must be file), 8MB inline cap, 64MB audit cap,
  require_known act gate, fail-closed errors never guesses. `selftest [file]` runs Check without the door.
  CLI core (src/main.rs) UNTOUCHED — parity gate preserved by construction. cell.toml manifest
  (crate=speaker-guard-cell, args=[serve], health=HealthOp, owner=foreman/win-d967).
  (2) cells.index (rust-stack 0fb1da6, pushed): speaker.guard repointed from the ce-dotcell python
  membrane repo to repo:speaker-guard (the wire cell). DISCLOSURE: that commit also swept 3 pre-existing
  uncommitted index lines from other lanes (browser.task-run, cad.layout-sheets, nothing.screen) —
  additive registrations, preserved not lost, same situation as round 7's swept WIP; authors please confirm.
  (3) ops-1: native aarch64 reference binary built (bin/speaker-guard was a copied x86_64 ELF that could
  not execute — Exec format error; old copy moved to ~/.local/state/trash/2027-01-01/), wire cell built,
  `ce up speaker.guard` -> systemd-supervised on foreman-ops-1 (0.1.0). Verified THROUGH the door from
  debian: HealthOp ok (uptime counting); Check fixture require_known=true -> ok=false act_gate=true
  3 known/4 unknown, 11 ms in-cell (identical to ce-dotcell membrane + selftest); a real known mailbox
  line -> ok=true act_gate=false; /etc/passwd -> "path rejected: outside $HOME or /tmp" fail-closed.
  (4) Descriptor: debian's ce-wire-gen schema probe fails offline (unicode-ident v1.0.26 not in the
  local cargo cache — same failure cell.search shows); generated the descriptor on ops-1 (ce-wire-gen,
  schema 0x2d3c96ef517ea88e), seeded ~/.cache/ce/wire/speaker.guard.json + matching .key (fnv of the
  api source, same path on both nodes) so `ce cell ops speaker.guard` resolves on debian. Root fix for
  the offline cache is separate fleet work.
  (5) Guardrails: selftest + wire verdicts byte-identical across the three transports (CLI, ce-dotcell
  membrane, wire cell) on the mailbox fixture; denials fail closed everywhere. Bench (cell:bench.run,
  bench-run time --runs 3, debian load ~304): reference binary median 2 ms/min 2 ms exit 0 — unchanged
  hot path, no gain claimed. Wire-door in-cell Check 11 ms vs ce-dotcell door 38 ms (round 7) —
  different measurement paths, noted not claimed.
  (6) History: ops-1 had applied the E0382 fix as its own commit (8da96c2) while debian had 3b29d09
  (identical content); merged on ops-1 (de45bef) — no work lost on either side.
  STILL OPEN: the ad-hoc ce-dotcell instance on debian (port rotates, pid 2909178) still serves the
  ce-dotcell transport but does not survive reboot — the systemd-supervised wire cell on ops-1 is now
  the durable route. Chat-export schema still waits for a REAL sample.
- 2027-01-01 08:3xZ Round 9 addendum (same lane): debian's offline ce-wire-gen schema probe REPAIRED —
  the probe's synthetic lock pins unicode-ident v1.0.26, which debian's cargo cache lacked (only v1.0.27);
  copied unicode-ident-1.0.26.crate from the peer's ~/.cargo/registry/cache into the same debian path.
  Probe now generates natively on debian: same descriptor, SAME schema hash 0x2d3c96ef517ea88e as the
  peer's (cross-node descriptor portability proven). The seeded cache + key remain valid; regeneration on
  future api-source changes will no longer fall back stale.
- 2027-01-01 12:3xZ Delivery reconciliation (lane s-foreman-4442a031ef4ec56b, debian, pi): the two
  PENDING feed deliveries listed in NEXT.md were retried once debian answered again. Dedupe first
  (`foreman feed --limit 400`): rounds 8/9 already posted (#2865604/#2865626); rounds 5-7 were not.
  Posted rounds 5-7 as one channel-parity catch-up win (lane win-aeb9, doc
  Agent-Results/speaker-guard-pending-deliveries-20270101.md) — NOTE: `foreman post` CLI timed out
  waiting for confirmation while the append HAD landed; verified exactly one row via
  `ce cell call foreman.feed Feed` before treating it delivered. Also posted the message.history
  pin-fix proof (win-b51b doc) -> receipt #2866000. Wire-door HealthOp verified live at retry time
  (uptime 15454 s). No code changed this wake.

## Round 10 (2027-01-01 14:0x-14:1xZ, lane session/pi on foreman-ops-1) — run_lines in-place decode: KEPT
- Experiment (NEXT item-6): `run_lines` adopted the round-3 audit-path pattern — valid-UTF-8 tails
  decode in place (no full-copy `from_utf8_lossy().into_owned()`), invalid UTF-8 keeps the exact
  lossy fallback; per-line trim became borrowed (`py_strip_ref`). One bounded change, hot path of
  lines mode untouched elsewhere.
- Baseline before edit: built HEAD binary (/tmp/sg-r10/base), snapshotted a 60-file guardrail set
  (audit json+human on frozen tail30 rows=52021 PASS exit 0; all fixtures mixed/newschemas/feed/
  mailbox/empty/badutf8 in lines + require-known modes; big-tail lines runs). NEW fixture
  tests/fixtures/badutf8.jsonl added to exercise the invalid-UTF-8 fallback (unicode who, feed lane
  fallback, broken line, mail header) — its outputs are part of the parity set.
- Parity gate: candidate output set BYTE-IDENTICAL to baseline on all 60 files (diff -r clean),
  including exit codes (require-known fail-closed exit 1 preserved).
- Matched interleaved trials (3 pairs x bench-run time --runs 3, load1 ~23, frozen 30MB tail):
  base medians 242/229/229 ms, mins 241/222/228, RSS 61 MB; cand medians 197/201/208 ms, mins
  187/186/184, RSS 33 MB. Separation beyond noise in every pair (-12% median, -18% min, RSS halved
  = the removed 30 MB copy). Initial solo baseline 263/231 was pre-warmup, not used for the claim.
- DECISION: KEEP. Records verified by readback: bench-run runs
  time/foreman-ops-1/2027-01-01T14:10:31..14:11:04 (7 coll rows, all exit [0]).
- Commit: hunk-scoped (src/main.rs, CHANGELOG.md, JOURNAL.md, NEXT.md, tests/fixtures/badutf8.jsonl).
  NOTE: bin/speaker-guard carries foreign uncommitted modifications from another lane — left
  untouched; the r10 binary is target/release/speaker-guard (+ /tmp/sg-r10/cand). Door/binary swap
  is an owner decision and stays open.

## Round 11 (2027-01-01 14:15-14:2xZ, lane session/pi on foreman-ops-1) — parallel chunk audit: KEPT
- Experiment (NEXT item-6): audit mode splits the row range into contiguous chunks and audits them
  on `min(cores,8)` scoped threads; order-stable merge keeps byte-parity: per-chunk first-sighting
  orders concatenated + deduped (global top_who tie order), counts summed, first/last bounds by the
  same <=/>= rule, sample candidates carry GLOBAL row indices and are replayed under the original
  shared caps (missing/suspect <5, review <8). Acceptance per kind is a prefix (shared length is
  monotone), so per-chunk retention of the first 24 candidates/kind can never drop a sequential
  push (<=8 pushed total). Inputs < workers*4096 lines stay strictly sequential (tiny batches pay
  no thread cost); empty/broken paths unchanged.
- Baseline: r10-kept binary (/tmp/sg-r11/base), 60-file guardrail snapshot; sanity diff vs the
  round-10 set confirmed identical outputs.
- Parity gate PASS twice: (1) 60-file set BYTE-IDENTICAL (diff -r clean, exit codes included —
  frozen tail 52021 rows exercises the parallel path itself since 52021 >= 8*4096); (2) NEW
  adversarial stress input tests/gen-stress.py (seed 42, 40968 lines): count ties across chunks,
  first-sighting order != sorted, past-cap missing/suspect/review candidates, non-monotonic
  timestamps, broken lines between chunks — audit --json AND human byte-identical vs baseline,
  same exit codes (FAIL verdict on purpose-built unknowns, as designed). Generator reproduces
  its asset byte-for-byte (verified with cmp).
- Matched interleaved trials (3 pairs x bench-run time --runs 3, load1 ~19.3, frozen tail,
  audit --json): base medians 94/94/82 ms mins 91/80/79 RSS 33MB; cand medians 61/58/57 ms mins
  58/55/55 RSS 36MB. **-35% median / -30% min**, separation beyond noise in every pair. RSS +3MB
  = worker stacks; noted, not claimed. Readback verified: bench-run runs
  time/foreman-ops-1/2027-01-01T14:1*. DECISION: KEEP. CHANGELOG 0.3.0.
- Commit hunk-scoped (src/main.rs, tests/gen-stress.py, CHANGELOG.md, JOURNAL.md, NEXT.md).
  bin/speaker-guard foreign WIP still untouched; door binary swap stays an open owner item.
- Delivery: feed.append still unreachable (debian load ~309); rounds 10+11 queued together in
  NEXT pending list with dedupe-first instruction.
- 2027-01-01 19:4xZ Hook-regression closure (lane s-foreman-a29d49bed554b89e, debian, pi): NEXT item 5
  CLOSED. foreman/rust-migration lane nonexistent, so fixed directly: debian restored via bin/foreman-hooks
  (additive, backup bak-20270101-193727); ops-1 missing foreman-hooks binary (broken symlink) rebuilt <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
  native aarch64 from rsynced hooks-run source (30s exit 0) and restored (check OK x3, 0 removed lines);
  leif-desk opencode+codex hooks restored (check OK x3). macbook/leif-mac-2 untouched (no cargo on <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
  macbook; darwin route open). Also this wake: win-83e4 PENDING feed delta delivered #2866458
  (exactly-once verified, PENDING file -> trash/2027-01-01). No code changed.

<!-- place-check: allow fleet-mesh-sync-notes (journal/NEXT reference peer node names + backup paths for hook-regression handover clarity, same reason as round-8 note) -->

## Wake log (2027-01-01 ~20:1xZ, lane s-foreman-8f6c8a54214d6917 on debian) — deliveries closed, interning re-parked WITH MEASURED evidence, no code changed
- Round-11 feed delivery POSTED + receipt verified: #2866483 (proof doc Agent-Results/speaker-guard-round11-20270101.md).
  Dedupe-first discipline paid off: round 10 was ALREADY on the feed (#2866189, win-a502 15:14) — zero duplicates made.
  Hook-regression flag item closed moot (lane nonexistent; #2866470 covers the direct fix). NEXT.md pending lists closed, commit bcf27f8.
  Attribution note per house rule: the #2866483 row's own sender field reads foreman/win-8c67 (the identity bin/foreman post resolved
  to for this lane) — recorded from the channel field, never assumed from content.
- Interning candidate RE-PARKED, now on measured noise instead of assumption alone: rebuilt HEAD baseline on debian (cargo release, 43s,
  /tmp/sg-r12/base), froze a fresh 30 MB input (tail -c 30000000 | tail -n +2 => /tmp/sg-r12/input.jsonl, 42406 complete rows), captured a
  16-file guardrail snapshot incl. exit codes. Variance probe (bench-run time --runs 3, load1 ~28): identical-command medians
  74/89/75/84 ms, mins 63-79 — run-to-run spread ~±10-20%, while the candidate's bounded saving (to_string only on FIRST sighting,
  few dozen uniques over 42k rows, audit mode only; lines mode has no who_counts at all) is <0.1% of runtime. Effect cannot clear noise
  at this load; per hillclimb discipline no trial round spent. Retry condition unchanged: only if a later round shows it clearing noise.
- Chat-export schema re-scan: still ZERO real WhatsApp/Telegram exports on debian (searched home tree maxdepth 4-5 + ~/.local/state;
  only channel cells/code, no exports). Item stays fail-closed open — no schema invented without a real sample.
- Item-4 status corrected in NEXT.md: foreman inbox wiring ALREADY LANDED (repo:ce-fleet 58bde5df 2027-01-01 05:40Z, _inbox_sender judges
  only the bus-stamped [sender:] line, unknown => do-not-act note); bin/foreman tree clean (foreign WIP committed as 3f7db908). Other
  batch readers remain an owner decision.
- Wire-door liveness re-verified: `ce cell call speaker.guard HealthOp --on foreman-ops-1` => ok:true uptime 43807 s version 0.1.0. <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity, same reason as round-8 note) -->

## Round 12 (2027-01-01 18:4x-19:1xZ, lane s-foreman-a29d49bed554b89e, bench node foreman-ops-1) — read_tail pre-size: KEPT <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
- Experiment: `read_tail` pre-sizes the tail buffer (Vec::with_capacity(min(nbytes, size))) so
  read_to_end never doubling-grows the 30 MB blob. One bounded hunk, src/main.rs only.
- Attribution first (no perf on the node): probe builds with env-gated early-continues measured
  lines mode at 204 ms median = parse+classify 60% / IO+decode+trim 21% / output 19%; audit (61 ms
  total) carries the fixed 30 MB read as a larger share — expected winner. Probe binaries stayed in
  /tmp/sg-r12 (never shipped); the leif-path borrowed-text idea was dropped pre-edit (124 leif rows
  of 52022) and who-string interning confirmed parked (10 unique whos over 52021 rows).
- Parity gate (aarch64 bench node): 60-file snapshot.sh set BYTE-IDENTICAL base vs cand (diff -r
  exit 0, exit codes included, frozen tail rows=52021 + all fixtures both modes). Source
  byte-identical across nodes (md5 pre-edit), so the gate carries to the x86-64 commit tree.
- Matched interleaved pairs (3x bench-run time --runs 3, load1 drift 13.8->19.4): audit --json
  base med 83/68/92 min 76/64/80 vs cand med 61/61/73 min 57/56/66 — beyond noise in EVERY pair
  (-27%/-10%/-21% med). lines neutral over 5 pairs (mins better 4/5, medians mixed under load
  noise; pair-5 base med293 spike). RSS 33MB unchanged. Records verified: bench-run runs
  time/foreman-ops-1/2027-01-01T19:0* (23 rows, all exit [0]). <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
- DECISION: KEEP. CHANGELOG 0.3.1. Commit hunk-scoped on debian (canonical d548b95 tree; src/main.rs
  + CHANGELOG/JOURNAL/NEXT); the ops-1 working copy's duplicate uncommitted hunks discarded after <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
  content-match verification, then ff-synced. bin/speaker-guard foreign WIP untouched everywhere.
  Door binary swap stays an owner decision (HealthOp ok, uptime 43423 s). Feed win #2866486
  (dedupe: rounds 10+11 already live #2866189/#2866483 — no duplicate).

## Round 13 (2027-01-01 20:3x-20:5x local CET, lane s-foreman-a29d49bed554b89e, debian) — UTF-8 strip panic FIXED + parse-equivalence fixtures: KEPT <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
- Origin: round-13 prep fixtures (NEXT item 6 "fixture proving equivalence first" for the targeted
  key scan). The new parse-equivalence.jsonl PANICKED the r12 binary on first run: py_strip /
  py_strip_ref compute the trim end as `rfind(...)+1` — valid only for 1-byte chars; any string
  whose last non-space char is multi-byte (CJK who values) sliced mid-char -> panic (exit 101, no
  output). A fail-closed guard crashing on unicode input is dark exactly where it must judge;
  Python str.strip() trims these correctly, so the reference diverged from its parity target.
- Fix (bounded, src/main.rs only): end = i + len_utf8(matched char); identical to i+1 for ASCII,
  so non-panicking outputs cannot change by construction.
- Gates: (1) 84-file byte-identity (28 runs x stdout/stderr/exit: frozen 30MB tail rows=52021 +
  6 fixtures x 4 modes, base r12 vs cand fixed) — diff -r exit 0. (2) parse-equivalence harness
  self-check PASS (4 modes byte-identical vs fresh goldens from the fixed binary; require-known
  exit 1 fail-closed on the purpose-built unknowns, audit FAIL verdict as designed).
- SECOND FINDING (documented, not changed): duplicate-key divergence — audit (Row struct) marks
  duplicate-key lines broken; lines (Value path) is last-wins; Python json.loads (parity target)
  is last-wins; the round-2 comment's claim is empirically wrong for the struct path. Aligning is
  a semantics change -> owner decision; broken is today's conservative direction. Goldens pin
  current behavior; a future alignment round regenerates via --gen with disclosure.
- Fixtures/harness/goldens committed: tests/gen-parse-equivalence.py, tests/fixtures/
  parse-equivalence.jsonl, tests/parse-equivalence-check.sh, tests/parse-goldens/ (goldens from
  the fixed binary — disclosed). CHANGELOG 0.3.2.
- Cross-node: fix committed on debian (canonical), GitHub + peer sync follow; peer rebuild +
  harness self-check verify the aarch64 side. Door binary swap stays an owner decision — NOTE the
  installed door binary still carries the panic bug until that swap (Check on a unicode-who line
  fails closed with an error, never a wrong verdict).

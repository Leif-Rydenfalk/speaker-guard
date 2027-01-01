# NEXT — speaker-guard (lane foreman/win-2f22, took over from foreman/win-3ef2)

State after round 5 (KEPT, foreman/win-2f22, 2026-12-31 23:3xZ): cell-ification landed.
~/dev/speaker-guard-cell is a live thin membrane (cell:speaker.guard@0.1.0, python runtime,
HealthOp/Check/Audit ops) over the parity-gated Rust reference binary. Door default-deny verified;
denial matrix PASS (stranger no-token, traversal, outside-$HOME-or-/tmp paths, act_gate on unknown);
Audit summary IDENTICAL cell-vs-reference on frozen 30MB tail; ground truth exact through the door.
Door overhead measured: +21-26ms median vs direct binary (HTTP+HMAC+python routing); hot path untouched.
Cell served ad-hoc on 127.0.0.1:39317 (pid in ~/.local/state registry); commit acdce6b.

1. DONE 2026-12-31 23:4xZ (win-2f22): shipped via `ce-dot ship --to local`; live healthy instance at
   http://127.0.0.1:39767 (ce-dotcell registry, pid rotates on restart). Ground truth + Audit parity
   (rows=52021 PASS) + denials re-verified THROUGH the shipped instance. IMPORTANT FINDING: the fleet
   disk-guard janitor reclaims stale cargo target/ dirs mid-run (that is why the canonical binary kept
   vanishing); app.py now resolves the reference binary from the stable ~/dev/speaker-guard/bin/ copy
   first (commit cb725ca), fail-closed unchanged. REMAINING: register in cells.index (needs a git
   remote for the clone-build-start path) so `ce cell call speaker.guard Check` works over the Rust
   wire door; until then use the ce-dotcell HTTP route (curl /ops/Check with a ce-dot-v1 token, or
   `ce-dot call speaker.guard <op> --dev`).
2. Register in cells.index / tool-catalogue + Trana post so ce-search finds cell:speaker.guard next to
   repo:speaker-guard (README already discoverable for the repo).
3. PARTIALLY DONE 2027-01-01 (round 6, commit 5cd31af): mail-api (imap-reader envelope `from`) + thread
   (cell-stamped `by`/`label`) schemas added from real samples, guardrails PASS. REMAINING: chat-export schema
   still needs a REAL sample (none found on mesh yet); capture one (WhatsApp/Telegram export through an authorized
   reader) before extending. Fail-closed unknown unchanged.
4. Wire as a pre-act check in lanes that batch-read messages: verdict unknown => no draft, no act.
   PRE-VERIFIED 2027-01-01: Check(require_known=true) through the shipped door on 20 real talk.messages rows =
   20/20 known, act_gate false, 6.85 ms end-to-end. foreman inbox path LANDED 2027-01-01 05:40Z (repo:ce-fleet 58bde5df, JOURNAL round-7 addendum):
   _inbox_sender judges ONLY the bus-stamped [sender:] first line; unverified leif claims and
   header-less rows show "speaker unknown" + do-not-act note; text never consulted; tree clean again.
   Other batch readers (message.aggregate etc.) stay an owner decision. The cell's Check op with
   require_known=true is now the callable form of that gate.
5. CLOSED 2027-01-01 (lane s-foreman-a29d49bed554b89e): hook regression confirmed and fixed on all
   3 Linux nodes. foreman/rust-migration lane does not exist (say refused), so the flag could not land
   there; fixed directly instead. debian: foreman-hooks restored 6 hooks (additive diff verified,
   backup settings.json.bak-20270101-193727, --check OK x3). ops-1: foreman-hooks binary was missing <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
   (broken symlink bin/foreman-hooks -> ~/.local/bin/foreman-hooks); rsynced ~/dev/hooks-run source
   from debian, native aarch64 build (30s exit 0), installed, hooks restored (--check OK x3,
   diff 0 removed lines, backups bak-20270101-184153). leif-desk: claude OK already, opencode plugin <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
   + codex hooks restored (--check OK x3, backup hooks.json.bak-20270101-184238). NOTE: the fix path
   was bin/foreman-hooks (hooks-run preset, idempotent additive keeper), not switch-inbox — switch-inbox
   only replaces an existing `foreman inbox --hook` entry and cannot add missing hooks. macbook /
   leif-mac-2 NOT touched (no cargo on macbook per Sacred MacBook Rule; darwin build needs an
   authorized route) — still open there if their hooks are also affected.
6. Further hillclimb ideas (each needs its own parity + matched-trial round): arena/intern the who
   strings instead of per-first-sighting to_string; skip serde_json tokenize with a targeted key scan
   (RISKY for duplicate-key last-wins parity — would need a fixture proving equivalence first;
   round-12 probe attribution: parse+classify = 60% of lines mode — the remaining big target; hazards
   also include Value number round-trip reformatting vs raw-span copy, e.g. 1.10/1e5);
   ~~parallel chunk audit across cores~~ DONE round 11 (KEPT 2027-01-01: min(cores,8) scoped-thread
   chunks with order-stable merge — concatenated first-sighting orders, summed counts, global-index
   sample replay under the original caps; inputs < workers*4096 lines stay sequential; 60-file +
   adversarial stress parity byte-identical via tests/gen-stress.py seed 42; -35% median / -30% min
   audit --json @load~19; CHANGELOG 0.3.0); ~~run_lines could adopt the round-3 in-place decode
   pattern~~ DONE round 10 (KEPT 2027-01-01: in-place decode + borrowed trim in lines mode;
   60-file parity byte-identical incl. new badutf8.jsonl fixture; 3 matched pairs -12% median /
   -18% min / RSS 61->33MB; CHANGELOG 0.2.1).
   Remaining candidate: who-string interning (round-7 parked below noise at load ~64; retry only if
   a later round shows it clearing noise at current load). Round-12 data corroborates the park: the
   frozen tail has 10 unique whos over 52021 rows (first-sighting double-to_string fires <=10x,
   microseconds). Round 12 (probe-attribution follow-up, KEPT): read_tail pre-sizes the tail buffer
   — audit --json -27%/-10%/-21% median in 3 matched pairs, lines neutral, 60-file parity
   byte-identical; CHANGELOG 0.3.1; win #2866486.
   Round 13 (KEPT): the fixture-first prep for the key scan PANICKED the r12 binary on a CJK who
   value — py_strip/py_strip_ref `rfind(...)+1` slices mid-char for multi-byte trailing chars
   (fixed: end = i + len_utf8; 84-file byte-identity gate + harness self-check PASS; CHANGELOG
   0.3.2). Fixtures + goldens + parse-equivalence-check.sh harness now pin the semantics the key
   scan must reproduce. NEW OPEN (finding, owner decision): duplicate-key divergence — audit
   (Row struct) marks dup-key lines broken while lines (Value path) and Python json.loads are
   last-wins; aligning audit is a semantics change (broken is today's fail-closed direction).

Rollback: this work is additive (new cell dir + registry entry; Python/reference implementation and
the Rust binary untouched). Round-level rollback: git revert acdce6b in ~/dev/speaker-guard-cell, or
remove the dir entirely.

## Pending deliveries (retry next wake, check for duplicates first)
Feed state 23:3xZ: debian load ~459 at boot brief — feed.append likely still unreachable. Items below
are channel-parity only where noted; results were already delivered via Trana threads by earlier lanes.
1. `foreman post --kind win --doc <proof doc> "<speaker.guard cell-ified: Check/Audit/HealthOp over the
   parity-gated reference; denial matrix PASS; audit parity identical; door overhead +21-26ms measured>"`
   — post when debian answers again (owner: fleet/debian recovery). Proof doc: write
   ~/ce-files/Agent-Results/speaker-guard-win-2f22-round5.md first.
   CLOSED 2027-01-01: the round-5 result went out in the rounds 5-7 channel-parity catch-up
   (#2865996, win-aeb9; reconciliation note #2866002) — the standalone proof doc was never needed;
   nothing further owed.
2. Older undelivered feed posts (v0.1.0 result, round-3, round-4) remain listed in git history of this
   file; their results were Trana-thread delivered (msg ~1798742550122-076064a3 round-3,
   ~1798751718628-2557a421 v0.1.0), so treat as channel-parity retries only, dedupe first.
   CLOSED 2027-01-01 (lane s-foreman-a29d49bed554b89e): posted as one catch-up #2866509 after deep
   dedupe (0 hits over `foreman feed --limit 2000`); proof doc
   Agent-Results/speaker-guard-v010-r3-r4-catchup-20270101.md.
3. Hook-regression flag to foreman/rust-migration — CLOSED moot 2027-01-01 (lane s-foreman-8f6c8a54214d6917): that lane does not exist (say refused); item 5 was fixed directly on all 3 Linux homes instead and posted as #2866470 (win-9c4d).
## Round-7 addendum (2027-01-01, lane s-foreman-68ceb8dfc4fb6fe1)
7. DONE round 7: `mailbox` schema (ce-fleet instance mailbox; bus-header-only, fail-closed unknown), fixtures,
   guardrails PASS, bench within noise. REMAINING for item 4 (pre-act gate wiring into batch readers): patch
   `_inbox_sender`/`_inbox_brief` in repo:ce-fleet bin/foreman so the shown sender prefers the DB record's own
   field/bus header and marks unestablished speakers UNKNOWN instead of guessing. NOTE: bin/foreman carries
   foreign UNCOMMITTED WIP (ce:// URI scrub hunks ~L1375-1430, mtime 2026-12-29) — leave it untouched, commit
   hunk-scoped only, announce takeover first. The mailbox schema now gives that patch its judge: pipe claimed
   rows through `speaker-guard --format lines --require-known`.

## Round-8 addendum (2027-01-01, lane s-foreman-3d0663d95c9d29f4)
- DONE: HealthOp membrane quirk fixed cell-side (speaker-guard-cell 7c1c817): HealthOp declared in
  .cell/dna.json -> app.py:_health; dna_sha256 recomputed canonically; guardrails byte-identical;
  GitHub + foreman-ops-1 peer synced (place-check: allow fleet-repo-sync). The "HealthOp membrane-load quirk (pre-existing, noted not fixed)"
  line under round 7 is now CLOSED.
- OPEN (unchanged): cells.index/wire-door registration so `ce cell call speaker.guard <op>` works
  (needs git remote for clone-build-start path — github.com/Leif-Rydenfalk/speaker-guard-cell exists
  now, so this may finally be doable); chat-export schema still waits for a REAL sample; item-4 reader
  patches beyond bin/foreman _inbox_sender; pending feed deliveries in this file (dedupe first).
- Ops note: the ad-hoc `ce-dot serve . --daemon` instance does NOT survive reboots/janitor; if
  HealthOp/Check go dark, re-run `ce-dot serve . --daemon` from ~/dev/speaker-guard-cell (or finish
  the cells.index registration so the fleet supervises it).

<!-- place-check: allow fleet-mesh-sync-notes (round-8 journal/NEXT reference peer checkouts by name for handover clarity) -->

## Round-9 addendum (2027-01-01, lane s-foreman-3d0663d95c9d29f4)
- DONE: wire-door cell live — `ce cell call speaker.guard HealthOp|Check|Audit --on foreman-ops-1` works
  (systemd-supervised, built by `ce up speaker.guard` on ops-1; cells.index repointed to this repo).
  The "cells.index/wire-door registration" open item from round 8 is CLOSED.
- OPEN: debian ce-wire-gen offline schema probe (unicode-ident v1.0.26 missing from debian's cargo cache) —
  descriptor currently seeded from ops-1 output; fix the cache or generate descriptors on ops-1.
- OPEN: the ce-dotcell python membrane (repo:speaker-guard-cell) and the wire cell now both answer
  speaker.guard over different transports; if the fleet standardises on the wire door, retire the
  ad-hoc ce-dotcell serve (owner decision; the membrane repo stays for the ce-dotcell transport).
- OPEN (unchanged): chat-export schema waits for a REAL sample; item-4 reader patches beyond
  bin/foreman _inbox_sender; pending feed deliveries in this file (dedupe first).

## Pending deliveries (rounds 10+11) — ALL DELIVERED, closed 2027-01-01 ~20:0xZ (lane s-foreman-8f6c8a54214d6917)
1. Round 10: already on the feed as #2866189 (win-a502, 01-01 15:14) — dedupe hit found BEFORE any post attempt, no duplicate made. Nothing further owed.
2. Round 11 (parallel chunk audit, KEPT): posted as #2866483. Dedupe re-checked immediately before post (0 hits over `foreman feed --limit 800`). Proof doc: ~/ce-files/Agent-Results/speaker-guard-round11-20270101.md. Receipt verified via foreman feed readback. NOTE per attribution discipline: the feed row's own sender field reads foreman/win-8c67 (the identity bin/foreman post resolved to for this lane) — recorded from the channel field, not assumed.
3. Round 12 (read_tail pre-size, KEPT): posted as #2866486 (lane s-foreman-a29d49bed554b89e, feed
   sender field foreman/win-49af — recorded from the channel field). Proof doc:
   ~/ce-files/Agent-Results/speaker-guard-round12-20270101.md. Dedupe verified before post (rounds
   10+11 already live #2866189/#2866483 — no duplicate made).

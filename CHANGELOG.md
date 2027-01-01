# Changelog

All notable changes to this project are documented here. Format follows semver.

## [0.3.2] - 2027-01-01
### Fixed
- Round 13: `py_strip` / `py_strip_ref` UTF-8 end-boundary panic — `rfind(...)+1` lands mid-char when a string's last non-space char is multi-byte (e.g. a CJK who value): the slice panicked ("end byte index N is not a char boundary") instead of trimming. Python `str.strip()` handles these correctly, so the reference diverged from its parity target (crash = guard dark on exactly the inputs it should judge). Fix: end = `i + len_utf8(matched char)`; identical to `i+1` for ASCII, so non-panicking outputs cannot change (proven: 84-file byte-identity gate).
### Added
- `tests/gen-parse-equivalence.py` + `tests/fixtures/parse-equivalence.jsonl` (56 lines, 8 hazard classes: duplicate keys last-wins, escape sequences incl. surrogate pairs + NUL, numeric formats 1.10/1e5/-0.0/huge-int, exotic who types bool/null/array/object, unicode + whitespace edges incl. BOM-not-whitespace, at-field boundaries, leif suspect/review/case/lstrip paths, structural edges) — the equivalence proof NEXT item 6 demands BEFORE any targeted-key-scan implementation.
- `tests/parse-equivalence-check.sh` harness (4 modes x stdout/stderr/exit vs `tests/parse-goldens/`, `--gen` regeneration is a disclosure event) and goldens from the fixed 0.3.2 binary (self-check PASS).
### Findings (documented, NOT changed — open items)
- Duplicate-key divergence: audit mode (Row struct path) marks duplicate-key lines `broken` (serde struct parse rejects them), while lines mode (Value path) is last-wins and Python `json.loads` (the parity target) is also last-wins. The round-2 comment's "duplicate keys last-wins — same semantics as the Value path" is empirically wrong for the struct path. Aligning audit to last-wins is a semantics change (owner decision; note broken is the conservative/fail-closed direction today).
- Goldens pin the CURRENT behavior including this divergence; a future alignment round regenerates them via `--gen` with disclosure.

## [0.3.1] - 2027-01-01
### Changed
- Round 12: `read_tail` pre-sizes the tail buffer to the exact expected length (min(nbytes, size)) so `read_to_end` never doubling-grows a 30 MB blob (realloc + ~2x-tail memcpy). Semantics identical: same reads, same EOF handling; still grows if the file outpaces the stat.
### Guardrails (all PASS before keep)
- 60-file output set BYTE-IDENTICAL vs the r11 baseline (audit json+human frozen tail rows=52021 PASS, all fixtures both modes, exit codes; `diff -r` exit 0) — gate run on the aarch64 bench node; source byte-identical across nodes (md5 verified pre-edit).
- Probe attribution (measurement-only builds, not shipped): lines mode on the frozen tail = parse+classify 60% / IO+decode+trim 21% / output+serialize 19% of 204 ms median — audit carries the fixed 30 MB read as a larger share, the expected winner.
- Bench (cell:bench.run, bench-run time --runs 3, 3 matched interleaved pairs, frozen 30MB tail, load1 drift 13.8->19.4): audit --json base medians 83/68/92 min 76/64/80 vs cand medians 61/61/73 min 57/56/66 — **-27%/-10%/-21% median, -25%/-12%/-18% min, separation beyond noise in EVERY pair**. lines mode neutral (5 pairs: mins better 4/5, medians mixed under load noise; no regression claimed). RSS 33MB unchanged. Records: bench-run runs time/foreman-ops-1/2027-01-01T19:0* (23 rows, all exit [0]). KEPT. <!-- place-check: allow fleet-mesh-sync-notes (peer node names for handover clarity) -->
- Closed with data (no code): who-string interning stays parked (frozen tail has 10 unique whos over 52021 rows — first-sighting double-to_string fires <=10x, microseconds; corroborates the d548b95 measured-variance re-park); leif-path borrowed text dropped pre-edit (124 leif rows of 52022, suspect/review_leif=0).
- Door binary swap remains an owner decision (systemd cell runs the installed cells-dir binary; HealthOp ok, uptime 43423 s at commit time). Feed win #2866486.

## [0.3.0] - 2027-01-01
### Changed
- Round 11: audit mode audits contiguous row chunks in parallel (`min(cores,8)` workers via scoped threads) with an order-stable merge: per-chunk first-sighting orders concatenated (global tie order invariant), counts summed, first/last bounds combined by the same rule, and sample candidates replayed in global row order under the original shared caps. Inputs below `workers*4096` lines stay strictly sequential.
### Added
- `tests/gen-stress.py`: deterministic multi-chunk stress generator (seed 42) forcing the parallel path with count ties, boundary first-sightings, past-cap missing/suspect/review candidates, non-monotonic timestamps and broken lines; reproduces its parity asset byte-for-byte.
### Guardrails (all PASS before keep)
- 60-file output set BYTE-IDENTICAL vs the r10 baseline (audit json+human frozen tail rows=52021 PASS, all fixtures both modes, exit codes).
- Adversarial stress input (40968 lines > parallel threshold): audit --json AND human byte-identical vs baseline, same exit codes (FAIL on purpose-built unknowns).
- Bench (cell:bench.run, bench-run time --runs 3, 3 matched interleaved pairs, load1 ~19.3, frozen 30MB tail, audit --json): base medians 94/94/82 min 91/80/79 RSS 33MB vs cand medians 61/58/57 min 58/55/55 RSS 36MB — **-35% median / -30% min**, separation beyond noise in every pair; RSS +3MB (worker stacks) noted, not claimed. Records: bench-run runs time/foreman-ops-1/2027-01-01T14:1*. KEPT.

## [0.2.1] - 2027-01-01
### Changed
- Round 10: `lines` mode adopted the round-3 in-place decode pattern (valid-UTF-8 tails decode without a full copy; lossy fallback unchanged for invalid UTF-8) and a borrowed per-line trim. Removes one ~30 MB alloc+memcpy and one String allocation per line per call.
### Added
- `tests/fixtures/badutf8.jsonl`: invalid-UTF-8 fallback fixture (proves the lossy path is byte-identical to the r9 baseline, incl. unicode `who`, feed lane fallback, broken line and mail header rows).
### Guardrails (all PASS before keep)
- 60-file output set byte-IDENTICAL vs the r9 baseline binary (audit json+human on frozen 30MB tail rows=52021 PASS exit 0, every fixture in both modes, all exit codes incl. require-known fail-closed).
- Bench (cell:bench.run, bench-run time --runs 3, 3 matched interleaved pairs, load1 ~23): base medians 242/229/229 min 241/222/228 RSS 61MB vs cand medians 197/201/208 min 187/186/184 RSS 33MB — gain beyond noise in every pair, RSS halved. Records: bench-run runs time/foreman-ops-1/2027-01-01T14:1*. KEPT.

## [0.2.0] - 2027-01-01
### Added
- Round 7: `mailbox` lines schema for ce-fleet instance-mailbox rows (id/instance/sender/prompt/state claim-body shape), grounded in 46 real live rows sampled read-only from the local instance store. Speaker is ONLY the bus-written `[sender: <who> · <trust> · proof: ...]` first line (repo:ce-fleet lib/sender.py render/stamp; body header-lookalikes are quoted by quote_forgeries so the parsed header IS the channel stamp, never content-inferred). Fail closed: no well-formed header => unknown (a body opening "from x ..." is never parsed); unverified leif/transcriber claims ("someone claiming to be Leif", unverified "Leif ...") => unknown; otherwise who verbatim with trust recorded verified|unsigned. Anonymized fixtures tests/fixtures/mailbox.jsonl (3 known / 4 unknown incl. both fail-closed paths, require-known exit 1 on mixed, 0 on all-known).
### Guardrails (all PASS before keep)
- audit-format byte-parity IDENTICAL vs r6 on the frozen talk-log tail (rows=44012 verdict=PASS, cmp clean).
- Existing-schema lines verdicts invariant: empty/feed/mixed/newschemas fixtures byte-identical, same exit codes.
- Bench (cell:bench.run, bench-run time --runs 3, host load ~211): r6 min/med/max 2/2/3 ms vs r7 2/2/3 ms — within noise; kept as functional addition (guardrail-neutral).

## [0.1.0] - 2026-12-31
### Added
- `audit` mode: field-derived per-line speaker verdicts over talk logs, message.aggregate rows, mail headers; byte-parity with audit-speakers.py (52021 real rows).
- `lines` mode with `--require-known` act-gate (fail-closed on unknown speaker).
- Round 2: derive-only Row parse (~4.2x faster than Python baseline).
- Round 3: allocation-free audit hot path (~6x cumulative vs Python, RSS 62->34MB).
- Round 4: explicit feed schema for talk.messages/foreman-feed rows (who -> lane -> unknown, text never a source).
- Round 5: shipped via ce-dot ship; stable bin/ reference binary resolution (disk-guard janitor workaround).
- whocheck ground truth fixtures; FAIL-no-rows fail-closed semantics.

# Changelog

All notable changes to this project are documented here. Format follows semver.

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

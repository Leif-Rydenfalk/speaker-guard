# Changelog

All notable changes to this project are documented here. Format follows semver.

## [0.1.0] - 2026-12-31
### Added
- `audit` mode: field-derived per-line speaker verdicts over talk logs, message.aggregate rows, mail headers; byte-parity with audit-speakers.py (52021 real rows).
- `lines` mode with `--require-known` act-gate (fail-closed on unknown speaker).
- Round 2: derive-only Row parse (~4.2x faster than Python baseline).
- Round 3: allocation-free audit hot path (~6x cumulative vs Python, RSS 62->34MB).
- Round 4: explicit feed schema for talk.messages/foreman-feed rows (who -> lane -> unknown, text never a source).
- Round 5: shipped via ce-dot ship; stable bin/ reference binary resolution (disk-guard janitor workaround).
- whocheck ground truth fixtures; FAIL-no-rows fail-closed semantics.

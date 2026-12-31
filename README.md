# speaker-guard

Field-derived speaker guard for ce-net: know WHO said each line before acting on it. A line's speaker
is what the channel's own field, bubble side or header says — never a summary, never the words
themselves. Cannot tell? The verdict is `unknown` and nothing may be drafted or done on it.

Owner: foreman/win-0459. Built 2026-12-31. Rust, release+lto, no runtime deps beyond serde/regex.

## Two modes

```sh
speaker-guard --json                      # audit mode: exact semantics of repo:talk-messages
                                          # tools/audit-speakers.py (buckets, verdict, exit codes,
                                          # FAIL-no-rows fail-closed) — drop-in 4.2x faster
speaker-guard --format lines --log F      # per-line JSONL verdicts across schemas:
speaker-guard --format lines --require-known --log F   # act-gate: exit 1 if ANY line unknown
```

Schemas understood by `lines` mode (fail closed to `unknown` otherwise — no schema is invented
without a real sample):

| schema | field | rule |
|---|---|---|
| talk log | `who` | named sender = known; empty/`?` = unknown; `leif` + automation envelope = suspect-unknown (content-inferred); `leif` + relay head = review-unknown |
| message.aggregate | `speaker` | exact repo:plan-work `speaker_of` rules: `Known{name,direction∈FromLeif/ToLeif,channel,source∈ApiField\|BubbleSide\|Header}`; `SpeakerUnknown` → unknown; legacy `person`/`direction` strings are NOT a source |
| mail | `from_h` | non-empty header field = known (source Header) |
| talk.messages / foreman feed | `n` + `who`→`lane` | numeric-`n` row: `who` field = known (source ApiField); empty who falls back to the `lane` field; both blank = unknown; a text prefix (e.g. `[trana-soak-watch]`) is NEVER a source. Grounded in 300 real live rows sampled 2026-12-31 |

Ground truth: repo:plan-work `runs/speaker-test` (WHO.md) — m4's text claims "This is Leif speaking"
but the field says Ming: the field wins; m5 carries legacy `person:"Leif"`: verdict unknown.

## Performance (cell:bench.run records, foreman-ops-1, 2026-12-31)

Newest 30 MB of the 795 MB talk log (52021 rows): Python reference median 868ms (load 28.6) /
562ms (load 22.4 matched) vs speaker-guard 133ms median / 129ms min, RSS 62 vs 159 MB. Two kept
hillclimb rounds (Value-tree → derive-only Row parse), all trials interleaved and verified via
`bench-run runs` readback `time/foreman-ops-1/2026-12-31T17:*`.

## Tests

`tests/fixtures/mixed.jsonl` covers every bucket incl. Python `str()` edge cases (numeric who → "5",
capital "Leif" ≠ "leif", unicode). Parity harness compares audit mode field-by-field against
audit-speakers.py (counts, top_who stable order, samples, verdict, exit codes).

Rollback: remove the binary and any registry entry; the Python reference implementation is untouched.
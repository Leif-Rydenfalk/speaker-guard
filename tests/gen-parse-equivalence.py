#!/usr/bin/env python3
"""Deterministic generator for the parse-equivalence fixture (speaker-guard round-13 prep).

Why: the remaining big perf target is skipping serde_json tokenisation with a targeted key scan
(NEXT item 6, flagged RISKY). Before any scanner is written, this fixture pins the EXACT current
behaviour of the Value-path binary on the hazard classes a hand-rolled scanner must reproduce:

  1. duplicate keys            -> serde_json last-wins
  2. escape sequences          -> \\uXXXX, surrogate pairs, \\", \\\\, \\n, \\u0000 control chars
  3. numeric formats           -> 1.10 / 1e5 / -0.0 / 0.0 / huge ints (py_num_str + falsy-zero)
  4. exotic who types          -> bool / null / array / object (py_field_str + py_repr paths)
  5. unicode + whitespace      -> non-ASCII who, tabs, \\x1c-\\x1f separators, BOM (not whitespace),
                                  py_strip both-ends, explicit "?" Missing
  6. at-field boundaries       -> non-string / empty at ignored; non-monotonic first/last rule
  7. classification paths      -> leif envelope (Suspect) / review head / lstrip before match /
                                  case-sensitive who
  8. structural edges          -> non-object lines, broken JSON, empty/whitespace lines, deep
                                  nesting, missing text, long text (sample cut at 120 chars)

The fixture file is emitted byte-exact (raw JSON text, no re-serialisation). Goldens are produced
by tests/parse-equivalence-check.sh from the shipped binary; round 13's scanner must match them
byte-for-byte (audit json+human, lines, lines --require-known incl. exit codes).

Usage: python3 tests/gen-parse-equivalence.py   (writes tests/fixtures/parse-equivalence.jsonl)
"""
import os

LINES = [
    # --- class 1: duplicate keys (last-wins) ---
    r'{"who": "alpha", "who": "beta", "text": "dup keys last wins", "at": "2027-01-01 00:00:01"}',
    r'{"who": "leif", "who": "zed", "text": "dup leif becomes zed", "at": "2027-01-01 00:00:02"}',
    r'{"text": "t1", "text": "t2", "who": "w", "at": "2027-01-01 00:00:03"}',
    r'{"who": "dup", "who": "", "text": "last-wins empty who is Missing", "at": "2027-01-01 00:00:04"}',
    r'{"at": "2020-01-01 00:00:00", "at": "2027-01-01 00:00:05", "who": "w"}',
    # --- class 2: escape sequences ---
    r'{"who": "\u0041nton", "text": "escaped A", "at": "2027-01-01 00:00:06"}',
    r'{"who": "emoji\ud83d\ude00face", "text": "surrogate pair", "at": "2027-01-01 00:00:07"}',
    r'{"who": "quote\"slash\\back", "text": "escapes", "at": "2027-01-01 00:00:08"}',
    r'{"who": "tab\there", "text": "internal tab kept", "at": "2027-01-01 00:00:09"}',
    r'{"who": "nl\nhere", "text": "internal newline kept", "at": "2027-01-01 00:00:10"}',
    r'{"who": "ctrl\u0000x", "text": "null char in who", "at": "2027-01-01 00:00:11"}',
    r'{"who": "L\u00e9if", "text": "non-ascii who is NOT leif", "at": "2027-01-01 00:00:12"}',
    r'{"text": "a\u0000b", "who": "w", "at": "2027-01-01 00:00:13"}',
    r'{"who": "\u0041", "who": "\u0042", "text": "escaped dup keys", "at": "2027-01-01 00:00:14"}',
    # --- class 3: numeric formats (exotic who) ---
    r'{"who": 42, "text": "int who", "at": "2027-01-01 00:00:15"}',
    r'{"who": 1.10, "text": "float trailing zero", "at": "2027-01-01 00:00:16"}',
    r'{"who": 1e5, "text": "exponent form", "at": "2027-01-01 00:00:17"}',
    r'{"who": -0.0, "text": "negative zero is falsy", "at": "2027-01-01 00:00:18"}',
    r'{"who": 0.0, "text": "zero falsy Missing", "at": "2027-01-01 00:00:19"}',
    r'{"who": 12345678901234567890, "text": "huge int beyond f64", "at": "2027-01-01 00:00:20"}',
    r'{"who": true, "text": "bool who", "at": "2027-01-01 00:00:21"}',
    r'{"who": false, "text": "false falsy Missing", "at": "2027-01-01 00:00:22"}',
    r'{"who": null, "text": "null who Missing", "at": "2027-01-01 00:00:23"}',
    r'{"who": ["a", "b"], "text": "array who", "at": "2027-01-01 00:00:24"}',
    r'{"who": {"k": 1, "j": 2}, "text": "object who sorted keys", "at": "2027-01-01 00:00:25"}',
    # --- class 4: unicode + whitespace + Missing markers ---
    r'{"who": "  padded  ", "text": "strip both ends", "at": "2027-01-01 00:00:26"}',
    r'{"who": "\tlean\t", "text": "tab strip", "at": "2027-01-01 00:00:27"}',
    r'{"who": "\u001csep\u001f", "text": "ascii separators are whitespace", "at": "2027-01-01 00:00:28"}',
    r'{"who": "CJK\u6f22\u5b57", "text": "cjk who", "at": "2027-01-01 00:00:29"}',
    r'{"who": "?", "text": "explicit question mark Missing", "at": "2027-01-01 00:00:30"}',
    r'{"who": " ? ", "text": "stripped question mark Missing", "at": "2027-01-01 00:00:31"}',
    '{"who": "\ufeffx", "text": "BOM is NOT python whitespace", "at": "2027-01-01 00:00:32"}',
    # --- class 5: at-field boundaries ---
    r'{"who": "w", "at": 123, "text": "non-string at ignored"}',
    r'{"who": "w", "at": "", "text": "empty at ignored"}',
    r'{"who": "w", "at": "2027-01-02 00:00:00", "text": "non-monotonic first"}',
    r'{"who": "w", "at": "2027-01-01 00:00:00", "text": "earlier at keeps first_at"}',
    r'{"who": "w", "at": "2027-01-03 00:00:00", "text": "later at updates last_at"}',
    # --- class 6: classification paths (leif suspect/review, case, lstrip) ---
    r'{"who": "leif", "text": "[from claude/win-x, an AI agent, not Leif] do the thing", "at": "2027-01-01 00:00:33"}',
    r'{"who": "leif", "text": "<pasted_content>x</pasted_content> please look", "at": "2027-01-01 00:00:34"}',
    r'{"who": "leif", "text": "   [from codex/win-y, an AI agent, not Leif] indented envelope", "at": "2027-01-01 00:00:35"}',
    r'{"who": "LEIF", "text": "case-sensitive who", "at": "2027-01-01 00:00:36"}',
    r'{"who": " leif ", "text": "stripped leif hits envelope path", "at": "2027-01-01 00:00:37"}',
    r'{"who": "leif", "text": "plain leif text ok bucket", "at": "2027-01-01 00:00:38"}',
    # --- class 7: structural edges ---
    r'[1, 2, 3]',
    r'42',
    r'"bare string"',
    r'true',
    r'{invalid json',
    r'{"unclosed": true',
    '',
    '   ',
    r'{"who": "w", "text": {"a": {"b": {"c": [1, 2, {"d": null}]}}}, "at": "2027-01-01 00:00:39"}',
    r'{"who": "w", "at": "2027-01-01 00:00:40"}',
    r'{"who": "longcut", "text": "' + 'x' * 400 + r'", "at": "2027-01-01 00:00:41"}',
    r'{"who": "w", "text": null, "at": "2027-01-01 00:00:42"}',
    r'{"who": "w", "text": 7, "at": "2027-01-01 00:00:43"}',
]


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    out = os.path.join(here, "fixtures", "parse-equivalence.jsonl")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        for line in LINES:
            f.write(line + "\n")
    print(f"wrote {out}: {len(LINES)} lines")


if __name__ == "__main__":
    main()
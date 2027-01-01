#!/usr/bin/env bash
# speaker-guard parse-equivalence harness (round-13 prep).
#
# Runs the 4 output modes over tests/fixtures/parse-equivalence.jsonl and diffs
# stdout/stderr/exit byte-for-byte against tests/parse-goldens/ (produced by the r12
# Value-path binary, commit 6cf7561). A future targeted-key-scan implementation must
# pass this harness unchanged — that is the equivalence proof NEXT item 6 demands
# BEFORE any scanner is written.
#
# Usage:
#   parse-equivalence-check.sh <binary>          # diff vs goldens (exit 0 = PASS)
#   parse-equivalence-check.sh <binary> --gen    # REGENERATE goldens from <binary>
#       (a semantics change is a disclosure event: regenerating goldens must be called
#        out in the commit, like the round-10 badutf8 fixture addition)
set -u
BIN="${1:?usage: parse-equivalence-check.sh <binary> [--gen]}"
GEN="${2:-}"
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
FX="$HERE/fixtures/parse-equivalence.jsonl"
G="$HERE/parse-goldens"
[ -f "$FX" ] || { echo "missing fixture $FX (run gen-parse-equivalence.py)"; exit 2; }
[ -x "$BIN" ] || { echo "missing binary $BIN"; exit 2; }
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
fail=0
run() { local name="$1"; shift; "$BIN" "$@" >"$TMP/$name.out" 2>"$TMP/$name.err"; echo $? >"$TMP/$name.exit"; }
run audit-json  --log "$FX" --bytes 30000000 --json
run audit-human --log "$FX" --bytes 30000000
run lines       --format lines --log "$FX" --bytes 30000000
run linesrk     --format lines --require-known --log "$FX" --bytes 30000000

if [ "$GEN" = "--gen" ]; then
  mkdir -p "$G"
  for name in audit-json audit-human lines linesrk; do
    cp "$TMP/$name.out" "$G/$name.out"; cp "$TMP/$name.err" "$G/$name.err"; cp "$TMP/$name.exit" "$G/$name.exit"
  done
  echo "goldens regenerated from $BIN into $G (DISCLOSE in the commit)"
  exit 0
fi

[ -d "$G" ] || { echo "missing goldens dir $G (run with --gen once)"; exit 2; }
for name in audit-json audit-human lines linesrk; do
  for ext in out err exit; do
    cmp -s "$TMP/$name.$ext" "$G/$name.$ext" || { echo "DIFF $name.$ext"; fail=1; }
  done
done
if [ $fail -eq 0 ]; then echo "parse-equivalence PASS (4 modes x stdout/stderr/exit byte-identical)"; else echo "parse-equivalence FAIL"; fi
exit $fail
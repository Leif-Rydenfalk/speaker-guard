#!/usr/bin/env python3
"""Deterministic multi-chunk audit stress generator (round-11 parity asset).

Writes a JSONL log sized to force the parallel chunk-audit path (>= workers*4096
lines) with the merge edges an order-stable parallel audit must preserve:
count ties across chunks, first-sighting order != sorted order, missing/suspect/
review candidates spread past the shared sample caps, non-monotonic timestamps
and broken lines between chunks. Usage: gen-stress.py OUT [N]  (default N=40960)
Parity gate: audit --json and human outputs of any build must be byte-identical
to the sequential reference on this file (exit codes included)."""
import json, random, sys
random.seed(42)
out = sys.argv[1] if len(sys.argv) > 1 else "stress.jsonl"
N = int(sys.argv[2]) if len(sys.argv) > 2 else 40960
speakers = [f"lane-{i:03d}" for i in range(23)]
random.shuffle(speakers)
lines = []
for i in range(N):
    sec = (i * 7919) % 86400
    r = {"at": f"2026-12-{(sec%28)+1:02d}T{(sec//3600)%24:02d}:{(sec//60)%60:02d}:00Z"}
    kind = i % 17
    if kind == 0:   r["who"] = "?"
    elif kind == 1: r["who"] = ""
    elif kind == 2: r["who"] = "leif"; r["text"] = "[from foreman/win-x, an AI agent, not Leif] hello"
    elif kind == 3: r["who"] = "leif"; r["text"] = "lead: review this"
    elif kind == 4: r["who"] = "  spaced-lane  "
    else:           r["who"] = random.choice(speakers)
    r.setdefault("text", "normal text line")
    lines.append(json.dumps(r, ensure_ascii=False))
    if i % 5000 == 4999:
        lines.append("NOT JSON <<<broken>>>")
with open(out, "w") as f:
    f.write("\n".join(lines) + "\n")
print(f"{out}: {len(lines)} lines")

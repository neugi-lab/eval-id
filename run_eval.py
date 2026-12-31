#!/usr/bin/env python3
"""NeuGI EVAL-ID scorer. Stdlib only, no downloads, no network.

Usage:
  python3 run_eval.py check seed_tasks.jsonl
  python3 run_eval.py score seed_tasks.jsonl predictions.jsonl
  python3 run_eval.py wer references.jsonl hypotheses.jsonl

predictions.jsonl: {"id": "...", "output": "...", "latency_s": 0.0,
                    "decode_tok_s": 0.0, "rss_mb": 0.0}   (metrics optional)
references/hypotheses: {"id": "...", "text": "..."}
A text task passes only if every must_include is present, no
must_not_include is present, every expected number appears (Indonesian
thousand separators understood), and max_words is respected. This is a
floor check, not a quality judgment: human adjudication stays in the
protocol (EVAL-ID.md section 6).
"""
import json, re, sys
from pathlib import Path

REGISTERS = {"formal_id", "jaksel", "code_switch_id_en"}

def load(path):
    rows = []
    for n, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        if line.strip():
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError as e:
                sys.exit(f"{path}:{n}: invalid JSON: {e}")
    return rows

def check(tasks):
    ids = set()
    for t in tasks:
        for k in ("id", "track", "register", "category", "prompt", "expected", "source"):
            if k not in t:
                sys.exit(f"{t.get('id','?')}: missing field {k}")
        if t["id"] in ids:
            sys.exit(f"duplicate id {t['id']}")
        ids.add(t["id"])
        if t["register"] not in REGISTERS:
            sys.exit(f"{t['id']}: unknown register {t['register']}")
    from collections import Counter
    print(f"OK {len(tasks)} tasks; registers={dict(Counter(t['register'] for t in tasks))}; "
          f"categories={dict(Counter(t['category'] for t in tasks))}")

def numbers_in(text):
    """Numbers with Indonesian separators: 1.076.530 / 10.000 / 14,5 / 455000."""
    out = []
    for tok in re.findall(r"\d[\d.,]*", text):
        tok = tok.rstrip(".,")
        if re.fullmatch(r"\d{1,3}(\.\d{3})+(,\d+)?", tok):      # 1.076.530
            out.append(float(tok.replace(".", "").replace(",", ".")))
        elif re.fullmatch(r"\d+,\d+", tok):                       # 14,5
            out.append(float(tok.replace(",", ".")))
        elif re.fullmatch(r"\d+(\.\d+)?", tok):
            out.append(float(tok))
    return out

def score(tasks, preds):
    by_id = {p["id"]: p for p in preds}
    passed, rows = 0, []
    for t in tasks:
        p = by_id.get(t["id"])
        if p is None:
            rows.append((t["id"], t["register"], "MISSING", "")); continue
        out, low = p.get("output", ""), p.get("output", "").lower()
        exp, fails = t["expected"], []
        for s in exp.get("must_include", []):
            if s.lower() not in low:
                fails.append(f"missing:{s}")
        for s in exp.get("must_not_include", []):
            if s.lower() in low:
                fails.append(f"forbidden:{s}")
        nums = numbers_in(out)
        for n in exp.get("numeric", []):
            if not any(abs(x - n["value"]) < 0.51 for x in nums):
                fails.append(f"number:{n['value']}")
        if exp.get("max_words") and len(out.split()) > exp["max_words"]:
            fails.append(f"words:{len(out.split())}>{exp['max_words']}")
        ok = not fails
        passed += ok
        rows.append((t["id"], t["register"], "PASS" if ok else "FAIL", ";".join(fails)))
    for r in rows:
        print("\t".join(r))
    for reg in sorted(REGISTERS):
        sub = [r for r in rows if r[1] == reg]
        print(f"{reg}: {sum(r[2]=='PASS' for r in sub)}/{len(sub)}")
    print(f"TOTAL: {passed}/{len(tasks)}")

def norm_words(text):
    return re.sub(r"[^\w\s]", " ", text.lower()).split()

def wer(ref, hyp):
    r, h = norm_words(ref), norm_words(hyp)
    d = [[0] * (len(h) + 1) for _ in range(len(r) + 1)]
    for i in range(len(r) + 1): d[i][0] = i
    for j in range(len(h) + 1): d[0][j] = j
    for i in range(1, len(r) + 1):
        for j in range(1, len(h) + 1):
            d[i][j] = min(d[i-1][j] + 1, d[i][j-1] + 1,
                          d[i-1][j-1] + (r[i-1] != h[j-1]))
    return d[len(r)][len(h)], len(r)

def wer_cmd(refs, hyps):
    by_id = {h["id"]: h for h in hyps}
    errs = words = 0
    for r in refs:
        h = by_id.get(r["id"])
        if h is None:
            print(f"{r['id']}\tMISSING"); continue
        e, w = wer(r["text"], h["text"])
        errs += e; words += w
        print(f"{r['id']}\terrors={e}\tref_words={w}\twer={e/w:.4f}" if w else f"{r['id']}\tsilence")
    if words:
        print(f"CORPUS WER: {errs}/{words} = {errs/words:.4f} "
              f"(silence utterances excluded; report false-alarm rate separately)")

if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "check" and len(sys.argv) == 3:
        check(load(sys.argv[2]))
    elif cmd == "score" and len(sys.argv) == 4:
        score(load(sys.argv[2]), load(sys.argv[3]))
    elif cmd == "wer" and len(sys.argv) == 4:
        wer_cmd(load(sys.argv[2]), load(sys.argv[3]))
    else:
        sys.exit(__doc__)

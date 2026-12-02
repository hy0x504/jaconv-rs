"""Where upstream jaconv spends its time, for kana2alphabet and alphabet2kana.

Usage (see bench/README.md):
    python bench/python/profile_upstream.py [--json OUT.json] [--pairs-out PAIRS.tsv]

Two questions, answered on the inputs from bench/gen_inputs.py:

1. kana2alphabet: what share of the time is the final `while 'っ' in text:` loop
   (a loop written in Python)? The function is timed whole, and again with the
   loop cut off. The cut-off version is built from upstream's own source, cut at
   the `while` line, so it runs exactly upstream's code up to the loop.

2. alphabet2kana: how the time splits between its stages: lower(), the chain of
   305 `str.replace` calls (C), `str.translate` (C), and the final per-character
   loop (Python). The replace pairs are read from upstream's source with `ast`,
   in source order, and the staged version is checked against
   jaconv.alphabet2kana before timing. Each replace call is timed on its own, and
   the calls are split into those that changed the text ("hit") and those that
   did not ("miss").

Timing: every run gets a fresh str object (as in bench.py), one warm-up run, then
the median over runs (per stage, for the staged version). Timing each stage with
time.perf_counter() adds a small overhead per stage, so the staged total is a
little higher than the whole-function time; both are reported.

--pairs-out writes alphabet2kana's replace pairs (tab-separated, in order) for
bench/replace-chain, which times the same chain in Rust.
"""

import argparse
import ast
import inspect
import json
import os
import platform
import statistics
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import fmt_time, fresh, measure  # noqa: E402

import jaconv  # noqa: E402
import jaconv.jaconv as upstream  # noqa: E402

RUNS = {"short": 2001, "medium": 201, "long": 7}


def read_input(inputs, name, size):
    with open(os.path.join(inputs, f"{name}-{size}.txt"), encoding="utf-8", newline="") as f:
        return f.read()


def kana2alphabet_before_loop():
    """upstream kana2alphabet, cut just before the `while 'っ' in text:` loop."""
    src = inspect.getsource(upstream.kana2alphabet)
    head, sep, _ = src.partition("    while 'っ' in text:")
    if not sep:
        sys.exit("kana2alphabet: the っ loop was not found in upstream's source")
    head = head.replace("def kana2alphabet(", "def kana2alphabet_before_loop(", 1)
    ns = dict(vars(upstream))
    exec(head + "    return text\n", ns)
    return ns["kana2alphabet_before_loop"]


def alphabet2kana_pairs():
    """The `text.replace(a, b)` pairs of upstream alphabet2kana, in source order."""
    pairs = []

    class Visitor(ast.NodeVisitor):
        def visit_Call(self, node):
            self.generic_visit(node)  # a chained call's left part runs first
            if isinstance(node.func, ast.Attribute) and node.func.attr == "replace":
                pairs.append((node.args[0].value, node.args[1].value))

    Visitor().visit(ast.parse(inspect.getsource(upstream.alphabet2kana)))
    return pairs


def bytes_per_char(s):
    """CPython's internal width of a str (PEP 393): 1, 2 or 4 bytes per character."""
    m = max(map(ord, s), default=0)
    return 1 if m < 0x100 else 2 if m < 0x10000 else 4


def alphabet2kana_staged(text, pairs, rec):
    """upstream alphabet2kana, stage by stage, appending (stage, seconds, hit) to rec."""
    pc = time.perf_counter
    t = pc()
    text = text.lower()
    if text.endswith("h") and len(text) >= 2:
        text = text[:-1] + "う"
    rec.append(("lower", pc() - t, None))
    for a, b in pairs:
        t = pc()
        new = text.replace(a, b)
        rec.append(("replace", pc() - t, new != text))
        text = new
    t = pc()
    text = upstream._convert(text, upstream.HEP2KANA)
    rec.append(("translate", pc() - t, None))
    t = pc()
    ret = []
    for i, char in enumerate(text):
        if char in upstream.consonants:
            char = "っ"
        ret.append(char)
    text = "".join(ret)
    rec.append(("loop", pc() - t, None))
    return text


def profile_kana2alphabet(inputs, sizes):
    before = kana2alphabet_before_loop()
    rows = []
    for size in sizes:
        text = read_input(inputs, "kana2alphabet", size)
        whole, n1, r1 = measure(jaconv.kana2alphabet, text, size)
        head, n2, r2 = measure(before, text, size)
        row = {
            "size": size, "chars": len(text), "sokuon": text.count("っ"),
            "whole_s": whole, "before_loop_s": head, "loop_share": (whole - head) / whole,
            "runs": f"{n1}x{r1} / {n2}x{r2}",
        }
        rows.append(row)
        print(f"kana2alphabet {size:6} whole={fmt_time(whole):>10}  before loop={fmt_time(head):>10}  "
              f"っ loop={row['loop_share']:.0%}", flush=True)
    return rows


def profile_alphabet2kana(inputs, sizes, pairs):
    rows = []
    for size in sizes:
        text = read_input(inputs, "alphabet2kana", size)
        if alphabet2kana_staged(fresh(text), pairs, []) != jaconv.alphabet2kana(text):
            sys.exit(f"alphabet2kana {size}: the staged version differs from upstream")
        whole, n, r = measure(jaconv.alphabet2kana, text, size)

        # Which replace calls hit, and the str width before each one (one run).
        widths, s = [], text.lower()
        for a, b in pairs:
            widths.append(bytes_per_char(s))
            s = s.replace(a, b)

        runs = []
        alphabet2kana_staged(fresh(text), pairs, [])  # warm-up
        for _ in range(RUNS[size]):
            rec = []
            alphabet2kana_staged(fresh(text), pairs, rec)
            runs.append(rec)
        steps = [statistics.median(run[i][1] for run in runs) for i in range(len(runs[0]))]
        labels = runs[0]

        def total(pred):
            return sum(t for t, lab in zip(steps, labels) if pred(lab))

        staged_total = sum(steps)
        stages = {
            "lower": total(lambda lab: lab[0] == "lower"),
            "replace_hit": total(lambda lab: lab[0] == "replace" and lab[2]),
            "replace_miss": total(lambda lab: lab[0] == "replace" and not lab[2]),
            "translate": total(lambda lab: lab[0] == "translate"),
            "loop": total(lambda lab: lab[0] == "loop"),
        }
        hits = sum(1 for lab in labels if lab[0] == "replace" and lab[2])
        row = {
            "size": size, "chars": len(text), "whole_s": whole, "whole_runs": f"{n}x{r}",
            "staged_total_s": staged_total, "staged_runs": RUNS[size],
            "replace_calls": len(pairs), "replace_hits": hits, "replace_misses": len(pairs) - hits,
            "bytes_per_char_before_each_replace": sorted(set(widths)),
            "bytes_per_char_from_replace_2_on": sorted(set(widths[1:])),
            "stages_s": stages,
            "stages_share": {k: v / staged_total for k, v in stages.items()},
        }
        row["miss_scan_by_width"] = miss_scan_by_width(text, pairs, labels, RUNS[size])
        rows.append(row)
        print(f"alphabet2kana {size:6} whole={fmt_time(whole):>10}  staged={fmt_time(staged_total):>10}  "
              f"hits={hits}/{len(pairs)}  str width from replace 2 on: {row['bytes_per_char_from_replace_2_on']}",
              flush=True)
        for k, v in stages.items():
            print(f"    {k:13} {fmt_time(v):>10}  {v / staged_total:6.1%}", flush=True)
        w = row["miss_scan_by_width"]
        print(f"    misses on 1-byte vs 2-byte str ({w['pairs']} pairs): "
              f"{fmt_time(w['one_byte_s'])} vs {fmt_time(w['two_byte_s'])}", flush=True)
    return rows


def miss_scan_by_width(text, pairs, labels, runs):
    """Does the 2-byte width slow the missed replace calls down?

    After the first replace, the text is a 2-byte str (it holds kana). This times
    the pairs that missed in the chain on the lowercased input as a 1-byte str,
    and on the same text with its last character replaced by 'あ' (a 2-byte str
    of the same length). Only pairs that also miss on that text are used.
    """
    one = text.lower()
    two = one[:-1] + "あ"
    misses = [p for p, lab in zip(pairs, labels[1:]) if not lab[2] and p[0] not in one]
    out = {}
    for key, s in (("one_byte_s", one), ("two_byte_s", two)):
        assert bytes_per_char(s) == (1 if key == "one_byte_s" else 2)
        times = []
        for _ in range(runs):
            start = time.perf_counter()
            for a, b in misses:
                s.replace(a, b)
            times.append(time.perf_counter() - start)
        out[key] = statistics.median(times)
    out["pairs"] = len(misses)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--inputs", default=os.path.join("target", "bench-inputs"))
    ap.add_argument("--json")
    ap.add_argument("--pairs-out", help="write alphabet2kana's replace pairs here (TSV)")
    args = ap.parse_args()

    pairs = alphabet2kana_pairs()
    if len(pairs) != 305:
        sys.exit(f"expected 305 replace pairs in upstream alphabet2kana, found {len(pairs)}")
    if args.pairs_out:
        with open(args.pairs_out, "w", encoding="utf-8", newline="\n") as f:
            for a, b in pairs:
                f.write(f"{a}\t{b}\n")

    # kana2alphabet long takes about a minute per call, so it is left out.
    k2a = profile_kana2alphabet(args.inputs, ["short", "medium"])
    a2k = profile_alphabet2kana(args.inputs, ["medium", "long"], pairs)

    env = {
        "python": sys.version.split()[0],
        "platform": platform.platform(),
        "machine": platform.machine(),
        "jaconv": jaconv.__version__,
        "method": "fresh str object per call; whole: as bench.py; staged: median per stage over runs",
        "load_average_at_end": os.getloadavg(),
    }
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump({"env": env, "kana2alphabet": k2a, "alphabet2kana": a2k}, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()

"""Compare upstream jaconv 0.5.0 with jaconv_rs on the same inputs.

Usage (see bench/README.md):
    python bench/python/bench.py [--inputs target/bench-inputs] [--json OUT.json]

Both packages must be installed in the running interpreter. Inputs come from
bench/gen_inputs.py. Every function is called with its default arguments.

Method (median of repeats, with warm-up):
  1. Check that both libraries return the same output for the input.
  2. Warm up: one call of each library.
  3. Pick `number` with timeit.Timer.autorange() (total >= 0.2 s per repeat),
     separately for each library.
  4. Run `repeat` repeats (7 for short/medium, 5 for long; 3 if one call takes
     longer than 10 s) and report the median time per call.

Every call gets a fresh str object with the same content (built before the timed
loop, so building it is not timed). Reusing one str object for every call would
favour jaconv_rs now that it is built for abi3 >= 3.11: CPython caches the UTF-8
form inside the str object after the first call, so later calls on the same object
skip the conversion. Real code usually converts each text once. --same-object
restores the earlier method (one str object reused), for comparison.

--rs-only times jaconv_rs only and takes the jaconv times from --jaconv-json
(a previous --json output, e.g. bench/results/python-baseline.json). jaconv's
own speed does not change, and its long inputs take about a minute per call.
"""

import argparse
import json
import os
import platform
import statistics
import sys
import time
import timeit

import jaconv
import jaconv_rs

FUNCTIONS = [
    "hira2kata", "hira2hkata", "kata2hira", "enlarge_smallkana", "h2z", "z2h", "normalize",
    "kana2alphabet", "kata2alphabet", "alphabet2kana", "alphabet2kata", "hiragana2julius",
]
SIZES = ["short", "medium", "long"]


def fresh(text):
    """A new str object with the same content (no cached UTF-8 form yet)."""
    h = len(text) // 2
    s = text[:h] + text[h:]
    assert s == text and (s is not text or len(text) < 2)
    return s


def measure(fn, text, size, same_object=False):
    make = (lambda: text) if same_object else (lambda: fresh(text))
    fn(make())  # warm-up
    arg = make()
    start = time.perf_counter()
    fn(arg)
    one = time.perf_counter() - start
    if one > 10:
        number, repeat = 1, 3
    else:
        number, _ = timeit.Timer(lambda: fn(text)).autorange()  # only picks the count
        repeat = 5 if size == "long" else 7
    times = []
    for _ in range(repeat):
        args = [make() for _ in range(number)]
        start = time.perf_counter()
        for a in args:
            fn(a)
        times.append((time.perf_counter() - start) / number)
        del args
    return statistics.median(times), number, repeat


def fmt_time(sec):
    if sec >= 1:
        return f"{sec:.2f} s"
    if sec >= 1e-3:
        return f"{sec * 1e3:.2f} ms"
    if sec >= 1e-6:
        return f"{sec * 1e6:.2f} µs"
    return f"{sec * 1e9:.0f} ns"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--inputs", default=os.path.join("target", "bench-inputs"))
    ap.add_argument("--json")
    ap.add_argument("--only", nargs="*", help="limit to these functions")
    ap.add_argument("--rs-only", action="store_true", help="time jaconv_rs only (see module docstring)")
    ap.add_argument("--jaconv-json", default=os.path.join("bench", "results", "python-baseline.json"))
    ap.add_argument("--no-check", action="store_true", help="skip the output comparison with jaconv")
    ap.add_argument("--same-object", action="store_true", help="reuse one str object (the earlier method)")
    args = ap.parse_args()
    prev = {}
    if args.rs_only:
        with open(args.jaconv_json, encoding="utf-8") as f:
            prev = {(r["function"], r["size"]): r for r in json.load(f)["rows"]}

    rows = []
    for name in args.only or FUNCTIONS:
        for size in SIZES:
            path = os.path.join(args.inputs, f"{name}-{size}.txt")
            with open(path, encoding="utf-8", newline="") as f:
                text = f.read()
            up, rs = getattr(jaconv, name), getattr(jaconv_rs, name)
            if not args.no_check and up(text) != rs(text):
                sys.exit(f"output mismatch: {name} {size}")
            if args.rs_only:
                p = prev[(name, size)]
                t_up, (n_up, r_up) = p["jaconv_s"], p["jaconv_runs"].split("x")
            else:
                t_up, n_up, r_up = measure(up, text, size, args.same_object)
            t_rs, n_rs, r_rs = measure(rs, text, size, args.same_object)
            row = {
                "function": name, "size": size, "chars": len(text), "bytes": len(text.encode("utf-8")),
                "jaconv_s": t_up, "jaconv_rs_s": t_rs, "speedup": t_up / t_rs,
                "jaconv_runs": f"{n_up}x{r_up}", "jaconv_rs_runs": f"{n_rs}x{r_rs}",
            }
            rows.append(row)
            print(f"{name:18} {size:6} jaconv={fmt_time(t_up):>10}  jaconv_rs={fmt_time(t_rs):>10}  "
                  f"x{row['speedup']:.2f}", flush=True)

    env = {
        "python": sys.version.split()[0],
        "implementation": platform.python_implementation(),
        "platform": platform.platform(),
        "machine": platform.machine(),
        "jaconv": jaconv.__version__,
        "jaconv_rs": jaconv_rs.__version__,
        "method": "same str object" if args.same_object else "fresh str object per call",
    }
    print()
    print("| function | size | jaconv | jaconv_rs | speedup (jaconv ÷ jaconv_rs) |")
    print("|---|---|---:|---:|---:|")
    for r in rows:
        print(f"| {r['function']} | {r['size']} | {fmt_time(r['jaconv_s'])} | {fmt_time(r['jaconv_rs_s'])} "
              f"| {r['speedup']:.2f}x |")
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump({"env": env, "rows": rows}, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()

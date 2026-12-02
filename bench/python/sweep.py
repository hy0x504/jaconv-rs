"""Time kana2alphabet on prefixes of the long input, to show how the time grows.

Usage (see bench/README.md):
    python bench/python/sweep.py [--function kana2alphabet] [--rs-only] [--label NAME] [--json OUT.json]

The input is target/bench-inputs/<function>-long.txt (from bench/gen_inputs.py).
It is cut into prefixes of 1/16, 1/8, 1/4, 1/2 and 1/1 of its characters, the
same prefixes as OPTIMIZE.md, change 1.

Each prefix is timed with bench.py's method: a fresh str object per call, a
warm-up call, then the median of 5 repeats (3 when one call takes over 10 s).

Before timing, the output of jaconv_rs is compared with jaconv for every prefix.
--rs-only skips timing jaconv (it is still run once per prefix for the check).
"""

import argparse
import json
import os
import platform
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import fmt_time, measure  # noqa: E402

import jaconv  # noqa: E402
import jaconv_rs  # noqa: E402

FRACTIONS = [16, 8, 4, 2, 1]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--inputs", default=os.path.join("target", "bench-inputs"))
    ap.add_argument("--function", default="kana2alphabet")
    ap.add_argument("--rs-only", action="store_true", help="time jaconv_rs only")
    ap.add_argument("--label", default="jaconv_rs", help="name of the jaconv_rs build, for the JSON")
    ap.add_argument("--json")
    args = ap.parse_args()

    path = os.path.join(args.inputs, f"{args.function}-long.txt")
    with open(path, encoding="utf-8", newline="") as f:
        full = f.read()
    up, rs = getattr(jaconv, args.function), getattr(jaconv_rs, args.function)

    rows = []
    for k in FRACTIONS:
        text = full[: len(full) // k]
        if up(text) != rs(text):
            sys.exit(f"output mismatch: {args.function} 1/{k}")
        t_rs, n_rs, r_rs = measure(rs, text, "long")
        row = {
            "prefix": f"1/{k}", "chars": len(text), "bytes": len(text.encode("utf-8")),
            "sokuon": text.count("っ") + text.count("ッ"),
            "jaconv_rs_s": t_rs, "jaconv_rs_runs": f"{n_rs}x{r_rs}",
        }
        if not args.rs_only:
            t_up, n_up, r_up = measure(up, text, "long")
            row.update({"jaconv_s": t_up, "jaconv_runs": f"{n_up}x{r_up}", "speedup": t_up / t_rs})
        rows.append(row)
        line = f"1/{k:<3} {row['chars']:>8} chars {row['sokuon']:>6} っ  {args.label}={fmt_time(t_rs):>10}"
        if not args.rs_only:
            line += f"  jaconv={fmt_time(row['jaconv_s']):>10}  x{row['speedup']:.2f}"
        print(line, flush=True)

    env = {
        "python": sys.version.split()[0],
        "platform": platform.platform(),
        "machine": platform.machine(),
        "jaconv": jaconv.__version__,
        "jaconv_rs": jaconv_rs.__version__,
        "label": args.label,
        "function": args.function,
        "method": "fresh str object per call; median of 5 repeats (3 if one call > 10 s)",
        "load_average_at_end": os.getloadavg(),
    }
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump({"env": env, "rows": rows}, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()

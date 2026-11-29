"""Print a markdown table of criterion results (median time per call).

Usage: python3 -I bench/summarize_criterion.py [CRITERION_DIR]   (default: bench/criterion/target/criterion)
"""

import json
import os
import sys

FUNCTIONS = [
    "hira2kata", "hira2hkata", "kata2hira", "enlarge_smallkana", "h2z", "z2h", "normalize",
    "kana2alphabet", "kata2alphabet", "alphabet2kana", "alphabet2kata", "hiragana2julius",
]
SIZES = ["short", "medium", "long"]


def fmt_time(ns):
    if ns >= 1e9:
        return f"{ns / 1e9:.2f} s"
    if ns >= 1e6:
        return f"{ns / 1e6:.2f} ms"
    if ns >= 1e3:
        return f"{ns / 1e3:.2f} µs"
    return f"{ns:.0f} ns"


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.join("bench", "criterion", "target", "criterion")
    inputs = os.path.join("target", "bench-inputs")
    print("| function | short | medium | long | long ÷ medium (bytes ratio ≈ 1024) | throughput (long) |")
    print("|---|---:|---:|---:|---:|---:|")
    for name in FUNCTIONS:
        t, nbytes = {}, {}
        for size in SIZES:
            with open(os.path.join(root, name, size, "new", "estimates.json")) as f:
                t[size] = json.load(f)["median"]["point_estimate"]
            nbytes[size] = os.path.getsize(os.path.join(inputs, f"{name}-{size}.txt"))
        growth = t["long"] / t["medium"]
        mbps = nbytes["long"] / (t["long"] / 1e9) / 1e6
        print(f"| {name} | {fmt_time(t['short'])} | {fmt_time(t['medium'])} | {fmt_time(t['long'])} "
              f"| {growth:,.0f}x | {mbps:,.1f} MB/s |")


if __name__ == "__main__":
    main()

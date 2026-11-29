# Optimization log

Baseline: [RESULTS.md](RESULTS.md) (PR #3). Same machine and settings.

Every change keeps all parity tests passing: Rust `cargo test`, and Python
`bindings/python/tests` (fixture parity, API, and upstream's test_jaconv.py).

For each change, "before" and "after" are measured right before and after the
commit, for the functions it touches:
- criterion: `cargo bench --bench convert -- --save-baseline <label> '^(<fn>|...)/'`
- Python: `bench/python/bench.py --rs-only` (jaconv_rs only; the jaconv times come from
  `bench/results/python-baseline.json`)

Python-level times of a few µs vary by about ±5% between runs, so small
differences on short and medium inputs are within noise. Use the criterion
column for those.

## 1. Resolve っ in one pass (kana2alphabet, kata2alphabet)

Upstream's loop takes the first remaining っ each time and looks at the char that
follows it. Everything before that っ is already resolved, and everything after it
is still the original text. So one left-to-right pass that looks at the original
next char gives the same result in O(n). The direct port searched from the start
and shifted the string for every っ, which is O(number of っ × n).

Checked: all parity tests. In addition, 100,000 random strings dense in っ were
compared with upstream jaconv, and all were equal.

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| kana2alphabet/short | 2.12 µs → 2.08 µs (1.02x) | 2.22 µs → 2.27 µs (0.98x) | 1.62x → 1.58x |
| kana2alphabet/medium | 37.97 µs → 37.93 µs (1.00x) | 38.88 µs → 40.39 µs (0.96x) | 2.71x → 2.61x |
| kana2alphabet/long | 214.07 ms → 65.19 ms (3.28x) | 212.70 ms → 64.85 ms (3.28x) | 294.15x → 964.82x |
| kata2alphabet/short | 2.54 µs → 2.53 µs (1.00x) | 2.69 µs → 2.76 µs (0.98x) | 1.73x → 1.69x |
| kata2alphabet/medium | 36.81 µs → 37.07 µs (0.99x) | 38.11 µs → 44.14 µs (0.86x) | 2.21x → 1.91x |
| kata2alphabet/long | 219.42 ms → 70.58 ms (3.11x) | 222.65 ms → 69.78 ms (3.19x) | 287.71x → 917.98x |

Scaling (kana2alphabet from Python, prefixes of the long input, median of 5).
Linear growth means about 2.0x per row.

| input (prefix of the long input) | chars | っ | before | after | before: × vs previous row | after: × vs previous row |
|---|---:|---:|---:|---:|---:|---:|
| 1/16 | 22,310 | 756 | 4.40 ms | 3.77 ms | — | — |
| 1/8 | 44,621 | 1,448 | 9.88 ms | 7.79 ms | 2.25x | 2.07x |
| 1/4 | 89,242 | 2,835 | 25.65 ms | 15.99 ms | 2.59x | 2.05x |
| 1/2 | 178,484 | 5,555 | 78.53 ms | 31.93 ms | 3.06x | 2.00x |
| 1/1 | 356,969 | 11,081 | 217.12 ms | 64.07 ms | 2.76x | 2.01x |

The quadratic growth is gone: each doubling now costs 2.00–2.07x, against 2.25–3.06x
before. Short and medium inputs are unchanged, because they contain few っ.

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

## 2. Python ⇔ Rust boundary (investigated; nothing adopted yet)

How PyO3 0.30 receives `text`:

- **Now (`String`, abi3-py39):** `PyUnicode_AsUTF8String` encodes the str into a new
  bytes object, which is then copied into a Rust `String`. That is one conversion
  plus one copy.
- **`PyBackedStr` (abi3-py39):** the same conversion, but the bytes object is borrowed
  instead of copied.
- **abi3-py310:** `PyUnicode_AsUTF8AndSize` is available. CPython stores the UTF-8
  form inside the str object after the first conversion, so passing the same object
  again needs no conversion. Pure-ASCII strings need none even the first time.

The output side (`String` → new Python str) decodes UTF-8 in every variant.

### 2a. `PyBackedStr` with abi3-py39: tried, not adopted

Before → after (criterion is unaffected; it does not go through Python):

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| hira2kata/short | 202 ns → 202 ns (1.00x) | 372 ns → 351 ns (1.06x) | 1.34x → 1.42x |
| hira2kata/medium | 3.79 µs → 3.79 µs (1.00x) | 4.98 µs → 4.93 µs (1.01x) | 1.52x → 1.53x |
| hira2kata/long | 3.86 ms → 3.88 ms (1.00x) | 5.25 ms → 5.19 ms (1.01x) | 1.44x → 1.45x |
| alphabet2kana/short | 2.08 µs → 2.18 µs (0.96x) | 2.26 µs → 2.22 µs (1.02x) | 3.73x → 3.79x |
| alphabet2kana/medium | 58.93 µs → 58.68 µs (1.00x) | 60.40 µs → 60.11 µs (1.00x) | 4.78x → 4.81x |
| alphabet2kana/long | 102.74 ms → 101.88 ms (1.01x) | 101.24 ms → 101.67 ms (1.00x) | 4.17x → 4.15x |
| kana2alphabet/short | 2.08 µs → 2.12 µs (0.98x) | 2.28 µs → 2.31 µs (0.98x) | 1.58x → 1.56x |
| kana2alphabet/medium | 38.63 µs → 38.60 µs (1.00x) | 40.69 µs → 39.64 µs (1.03x) | 2.59x → 2.66x |
| kana2alphabet/long | 62.94 ms → 63.46 ms (0.99x) | 63.58 ms → 65.60 ms (0.97x) | 984.07x → 953.67x |
| h2z/short | 603 ns → 587 ns (1.03x) | 778 ns → 773 ns (1.01x) | 1.35x → 1.36x |
| h2z/medium | 14.10 µs → 14.06 µs (1.00x) | 15.43 µs → 15.27 µs (1.01x) | 1.22x → 1.23x |
| h2z/long | 21.93 ms → 22.04 ms (0.99x) | 23.96 ms → 24.41 ms (0.98x) | 1.16x → 1.14x |

All differences are within noise (≤ 6% on µs-scale Python timings, ≤ 3% elsewhere).
Removing one `memcpy` (about 50 µs for 1 MB) does not matter next to the UTF-8
conversions, so the change was reverted. All tests passed with it.

### 2b. abi3-py310: measured only, for the decision (not changed)

Experiment build: `PyBackedStr` + `pyo3/abi3-py310`, reverted after measuring. "same str"
passes one str object to every call, like `bench.py` does. "fresh str" passes a new
str object with the same content to every call, as when each text is converted once.
Median of 5 runs. The current build was measured again after the experiment,
to rule out drift.

| function / size | same str: abi3-py39 (now) | same str: abi3-py310 | fresh str: abi3-py39 (now) | fresh str: abi3-py310 |
|---|---:|---:|---:|---:|
| hira2kata/short | 0.51 µs | 0.48 µs (1.07x) | 0.38 µs | 0.35 µs (1.08x) |
| hira2kata/medium | 4.90 µs | 4.40 µs (1.11x) | 4.93 µs | 5.08 µs (0.97x) |
| hira2kata/long | 5.05 ms | 4.49 ms (1.12x) | 5.05 ms | 5.09 ms (0.99x) |
| alphabet2kana/short | 2.20 µs | 2.16 µs (1.02x) | 2.20 µs | 2.14 µs (1.03x) |
| alphabet2kana/medium | 60.42 µs | 60.15 µs (1.00x) | 60.62 µs | 60.04 µs (1.01x) |
| alphabet2kana/long | 101.61 ms | 102.59 ms (0.99x) | 113.09 ms | 105.71 ms (1.07x) |
| hiragana2julius/short | 5.92 µs | 5.74 µs (1.03x) | 5.74 µs | 5.74 µs (1.00x) |
| hiragana2julius/medium | 86.08 µs | 77.92 µs (1.10x) | 79.22 µs | 78.88 µs (1.00x) |
| hiragana2julius/long | 124.96 ms | 124.82 ms (1.00x) | 130.97 ms | 125.07 ms (1.05x) |

Findings:

- **Same str object:** abi3-py310 makes `hira2kata` about 10% faster on medium and long
  inputs (5.05 → 4.49 ms at 1 MB), because the cached UTF-8 form is reused.
- **Fresh str objects:** no measurable difference. The str still has to be converted to
  UTF-8 once, and the result decoding is unchanged.
- **`alphabet2kana` and `hiragana2julius`:** no difference in either case. The conversion
  work dominates, and `alphabet2kana`'s ASCII input was already cheap to pass.
- **Noise:** some single cells differ by up to about 10% (`hiragana2julius` medium "same",
  `alphabet2kana` long "fresh"). These cells were not consistent between the two runs
  of the current build: 78.66 µs vs 86.08 µs, and 103.00 ms vs 113.09 ms. They are noise.
- **Short inputs:** "same" is slower than "fresh" in every build, including the current one.
  This is an artifact of the measuring loop, not of the build.
- **Cost of switching:** wheels would require Python ≥ 3.10. Python 3.9 reached end of
  life in October 2025.
- **Benchmark caveat:** `bench.py` reuses one str object, so with abi3-py310 it would
  show the cached case. It would overstate the gain for code that converts each text
  once.

# Benchmark results

Measured on 2026-11-29, on the machine and with the settings listed below.
How to reproduce: [bench/README.md](README.md).

- Sections 1–3: the baseline of the straight port, before any optimization (PR #3).
- Section 4: after the optimizations in PR #4. Each change and its own before/after
  numbers are in [OPTIMIZE.md](OPTIMIZE.md).

## Environment

| item | value |
|---|---|
| Machine | MacBook Pro (Mac15,3), on AC power, battery 100% |
| CPU | Apple M3, 8 cores (4 performance + 4 efficiency) |
| Memory | 16 GB |
| OS | macOS 26.6.1 (25G76), arm64 |
| Python | CPython 3.15.2 (Homebrew, clang 21.0.0) |
| Rust | rustc 1.100.0 (LLVM 23.1.5), aarch64-apple-darwin |
| jaconv | 0.5.0 from PyPI (pure Python; identical to upstream commit 4a1ea0b) |
| jaconv_rs | 0.1.0, `maturin build --release` (maturin 1.16.0, PyO3 0.30.1, abi3-py39) |
| Rust build | `release` / `bench` profile defaults: opt-level 3, no LTO, codegen-units 16, no `target-cpu` |
| criterion | 0.8.2 |

Inputs: `bench/gen_inputs.py` (seed 20261129, synthetic, no copyrighted text).
short = 20 characters, medium ≈ 1 KB, long ≈ 1 MB of UTF-8. Every function is
called with its default arguments (`h2z`/`z2h`: kana only; `normalize`: NFKC).
Both libraries returned identical output for every input.

## 1. Python level: jaconv vs jaconv_rs

Speedup = jaconv time ÷ jaconv_rs time (higher is better for jaconv_rs).

| function | short | medium | long |
|---|---:|---:|---:|
| hira2kata | 1.38x | 1.52x | 1.49x |
| hira2hkata | 1.25x | 1.46x | 1.28x |
| kata2hira | 1.36x | 1.49x | 1.45x |
| enlarge_smallkana | 1.31x | 1.28x | 1.23x |
| h2z | 1.40x | 1.27x | 1.19x |
| z2h | 1.26x | 1.41x | 1.24x |
| normalize | 1.98x | 1.99x | 1.43x |
| kana2alphabet | 1.59x | 2.72x | 292.09x |
| kata2alphabet | 1.78x | 2.23x | 290.92x |
| alphabet2kana | 3.79x | 4.89x | 4.21x |
| alphabet2kata | 4.18x | 4.59x | 3.97x |
| hiragana2julius | 2.37x | 2.44x | 1.61x |

jaconv_rs was faster than jaconv in all 36 cases, including every short input.
The smallest speedup was 1.19x (`h2z`, long).

Method: `timeit`, one warm-up call, `number` chosen by `Timer.autorange()` (≥ 0.2 s
per repeat), median of 7 repeats (short/medium) or 5 repeats (long). When one call
takes over 10 s (`jaconv.kana2alphabet` / `kata2alphabet` on long input), number = 1
and the median of 3 repeats is used.

<details>
<summary>Times per call</summary>

| function | size | input | jaconv | jaconv_rs | speedup |
|---|---|---:|---:|---:|---:|
| hira2kata | short | 20 chars / 58 B | 499 ns | 362 ns | 1.38x |
| hira2kata | medium | 373 chars / 1,023 B | 7.55 µs | 4.95 µs | 1.52x |
| hira2kata | long | 376,934 chars / 1,048,576 B | 7.54 ms | 5.06 ms | 1.49x |
| hira2hkata | short | 20 chars / 56 B | 541 ns | 432 ns | 1.25x |
| hira2hkata | medium | 371 chars / 1,023 B | 9.52 µs | 6.53 µs | 1.46x |
| hira2hkata | long | 376,980 chars / 1,048,574 B | 9.99 ms | 7.78 ms | 1.28x |
| kata2hira | short | 20 chars / 58 B | 495 ns | 363 ns | 1.36x |
| kata2hira | medium | 366 chars / 1,022 B | 7.26 µs | 4.87 µs | 1.49x |
| kata2hira | long | 377,324 chars / 1,048,574 B | 7.30 ms | 5.05 ms | 1.45x |
| enlarge_smallkana | short | 20 chars / 46 B | 392 ns | 300 ns | 1.31x |
| enlarge_smallkana | medium | 386 chars / 1,022 B | 6.17 µs | 4.80 µs | 1.28x |
| enlarge_smallkana | long | 397,099 chars / 1,048,575 B | 8.82 ms | 7.17 ms | 1.23x |
| h2z | short | 20 chars / 50 B | 1.05 µs | 752 ns | 1.40x |
| h2z | medium | 378 chars / 1,022 B | 18.82 µs | 14.85 µs | 1.27x |
| h2z | long | 381,106 chars / 1,048,574 B | 27.79 ms | 23.39 ms | 1.19x |
| z2h | short | 20 chars / 54 B | 528 ns | 418 ns | 1.26x |
| z2h | medium | 368 chars / 1,024 B | 9.52 µs | 6.77 µs | 1.41x |
| z2h | long | 376,939 chars / 1,048,575 B | 9.75 ms | 7.87 ms | 1.24x |
| normalize | short | 20 chars / 48 B | 1.38 µs | 697 ns | 1.98x |
| normalize | medium | 388 chars / 1,024 B | 24.89 µs | 12.51 µs | 1.99x |
| normalize | long | 402,613 chars / 1,048,574 B | 26.66 ms | 18.62 ms | 1.43x |
| kana2alphabet | short | 20 chars / 56 B | 3.60 µs | 2.27 µs | 1.59x |
| kana2alphabet | medium | 349 chars / 1,021 B | 105.33 µs | 38.77 µs | 2.72x |
| kana2alphabet | long | 356,969 chars / 1,048,575 B | 62.56 s | 214.19 ms | 292.09x |
| kata2alphabet | short | 20 chars / 60 B | 4.67 µs | 2.62 µs | 1.78x |
| kata2alphabet | medium | 348 chars / 1,022 B | 84.32 µs | 37.86 µs | 2.23x |
| kata2alphabet | long | 356,941 chars / 1,048,573 B | 64.06 s | 220.19 ms | 290.92x |
| alphabet2kana | short | 20 chars / 20 B | 8.43 µs | 2.23 µs | 3.79x |
| alphabet2kana | medium | 1,024 chars / 1,024 B | 288.85 µs | 59.07 µs | 4.89x |
| alphabet2kana | long | 1,048,575 chars / 1,048,575 B | 422.03 ms | 100.30 ms | 4.21x |
| alphabet2kata | short | 20 chars / 20 B | 9.83 µs | 2.35 µs | 4.18x |
| alphabet2kata | medium | 1,023 chars / 1,023 B | 311.03 µs | 67.71 µs | 4.59x |
| alphabet2kata | long | 1,048,576 chars / 1,048,576 B | 434.48 ms | 109.57 ms | 3.97x |
| hiragana2julius | short | 20 chars / 60 B | 13.43 µs | 5.66 µs | 2.37x |
| hiragana2julius | medium | 341 chars / 1,023 B | 188.53 µs | 77.18 µs | 2.44x |
| hiragana2julius | long | 349,525 chars / 1,048,575 B | 199.22 ms | 123.58 ms | 1.61x |

</details>

## 2. Rust level (criterion)

Median time per call of the core crate (`cargo bench --bench convert`). The long
input is about 1,024 times the medium input, so a function whose time grows
linearly shows "long ÷ medium" close to 1,024.

| function | short | medium | long | long ÷ medium (bytes ratio ≈ 1024) | throughput (long) |
|---|---:|---:|---:|---:|---:|
| hira2kata | 201 ns | 3.75 µs | 3.80 ms | 1,015x | 275.7 MB/s |
| hira2hkata | 250 ns | 5.28 µs | 6.33 ms | 1,200x | 165.6 MB/s |
| kata2hira | 198 ns | 3.70 µs | 3.84 ms | 1,037x | 273.3 MB/s |
| enlarge_smallkana | 136 ns | 3.67 µs | 5.60 ms | 1,525x | 187.2 MB/s |
| h2z | 583 ns | 13.98 µs | 22.07 ms | 1,578x | 47.5 MB/s |
| z2h | 246 ns | 5.55 µs | 6.37 ms | 1,148x | 164.5 MB/s |
| normalize | 527 ns | 11.50 µs | 16.37 ms | 1,424x | 64.1 MB/s |
| kana2alphabet | 2.06 µs | 38.19 µs | 213.89 ms | 5,600x | 4.9 MB/s |
| kata2alphabet | 2.53 µs | 36.92 µs | 218.36 ms | 5,915x | 4.8 MB/s |
| alphabet2kana | 2.06 µs | 57.71 µs | 100.22 ms | 1,737x | 10.5 MB/s |
| alphabet2kata | 2.23 µs | 65.67 µs | 105.77 ms | 1,611x | 9.9 MB/s |
| hiragana2julius | 5.50 µs | 76.68 µs | 121.96 ms | 1,591x | 8.6 MB/s |

### Cost of crossing the Python ⇔ Rust boundary

The difference between the Python-level jaconv_rs time and the criterion time is
the cost of the PyO3 call plus converting `str` to UTF-8 and back. The two numbers
come from separate runs, so the difference is approximate.

| function | size | Rust (criterion) | jaconv_rs from Python | difference | share of Python-level time |
|---|---|---:|---:|---:|---:|
| hira2kata | short | 201 ns | 362 ns | 162 ns | 45% |
| hira2kata | medium | 3.75 µs | 4.95 µs | 1.20 µs | 24% |
| hira2kata | long | 3.80 ms | 5.06 ms | 1.26 ms | 25% |
| h2z | short | 583 ns | 752 ns | 169 ns | 23% |
| h2z | medium | 13.98 µs | 14.85 µs | 864 ns | 6% |
| h2z | long | 22.07 ms | 23.39 ms | 1.31 ms | 6% |
| kana2alphabet | short | 2.06 µs | 2.27 µs | 209 ns | 9% |
| kana2alphabet | medium | 38.19 µs | 38.77 µs | 575 ns | 1% |
| kana2alphabet | long | 213.89 ms | 214.19 ms | 301.47 µs | 0% |
| hiragana2julius | short | 5.50 µs | 5.66 µs | 156 ns | 3% |
| hiragana2julius | medium | 76.68 µs | 77.18 µs | 504 ns | 1% |
| hiragana2julius | long | 121.96 ms | 123.58 ms | 1.61 ms | 1% |

## 3. Where the time goes (analysis)

**Verified** means measured with an extra experiment, described below. **Hypothesis** means
it is not verified yet and should be checked with a profiler before optimizing.

### Time grows faster than the input: `kana2alphabet`, `kata2alphabet` (verified)

- In the criterion table, long ÷ medium is 5,600x and 5,915x, against 1,024 for linear growth.
- Halving the 1 MB input made `kana2alphabet` 3.08x faster instead of 2x. Halving it again
  (half → quarter) made it another 2.74x faster.
- Removing the 11,081 `っ` from the long input cut the time from 216 ms to 52 ms.
  About three quarters of the time is spent resolving `っ`.
- Cause: the port keeps upstream's loop. For each `っ` it searches from the start of
  the string (`find`) and shifts the rest of the string (`replace_range`), so the cost
  is O(number of っ × length).
- jaconv rebuilds a Python list of the whole string for every `っ`, which takes
  61–64 s on the same input. That is why these two functions show about 290x at
  1 MB, even though the Rust side is itself quadratic.

### Small gains on per-character tables: `hira2kata`, `hira2hkata`, `kata2hira`, `enlarge_smallkana`, `z2h` (1.2–1.5x)

- jaconv already does the conversion in C (`str.translate`), so there is little
  interpreter overhead to remove.
- **Verified:** for `hira2kata`, crossing the boundary takes 25% of the Python-level time
  on medium and long inputs (1.2 µs / 1.3 ms), and 45% on short input (162 ns).
- **Hypothesis:** in Rust, each character does a binary search over a table of about
  90 entries (`translate`) and pushes a `&str`. A direct lookup by code point (or a
  match on ranges) should be faster.

### `h2z` (1.19x at long, the lowest)

- **Hypothesis:** before the table lookup, `h2z` runs the 26-pair dakuten replace chain
  (`replace_all`). Each pair scans the whole string (`contains`), and each match
  allocates a new string.
- At 47.5 MB/s, it is the slowest of the per-character functions in criterion.

### `normalize` (1.43x at long)

- **Hypothesis:** 23 full-string replace passes before normalizing, then NFKC in the
  `unicode-normalization` crate. jaconv does the same passes with C `str.replace`
  and uses CPython's C `unicodedata.normalize`.

### Long replace chains: `hiragana2julius` (1.61x at long), `alphabet2kana` / `alphabet2kata` (≈4x)

- **Verified:** time grows linearly. Halving the input halves the time (2.11x / 2.03x).
- **Hypothesis:** the cost is the number of passes. `hiragana2julius` runs 282 replace pairs
  plus five long-vowel passes, and `alphabet2kana` runs 305. Each pair scans the
  whole string and rebuilds it when it matches. jaconv does the same passes in C,
  so the ratio stays small.
- A single left-to-right pass that tries the patterns at each position is not
  always equivalent, because later pairs can match text produced by earlier ones.
  Any such rewrite must keep `tests/parity.rs` passing.

### Other growth

- The other functions show long ÷ medium of 1,015–1,737x, close to linear. The
  halving experiment showed exactly linear growth for `alphabet2kana` and `hira2kata`.
- **Hypothesis:** the excess above 1,024 comes from the 1 MB working set not fitting in
  cache, not from the algorithms.

## 4. After optimization (PR #4)

Same machine, settings and inputs as above. All parity tests pass. The full Python
run again checked that jaconv and jaconv_rs return identical output for all 36 inputs,
including the 1 MB ones. jaconv's own times in this run were within 0.97–1.06x of
the baseline run.

### Python level: speedup over jaconv, before → after

| function | short | medium | long |
|---|---:|---:|---:|
| hira2kata | 1.38x → **2.07x** | 1.52x → **2.85x** | 1.49x → **2.59x** |
| hira2hkata | 1.25x → **1.86x** | 1.46x → **3.38x** | 1.28x → **2.50x** |
| kata2hira | 1.36x → **1.99x** | 1.49x → **2.77x** | 1.45x → **2.51x** |
| enlarge_smallkana | 1.31x → **1.63x** | 1.28x → **2.62x** | 1.23x → **2.33x** |
| h2z | 1.40x → **3.32x** | 1.27x → **4.83x** | 1.19x → **5.46x** |
| z2h | 1.26x → **1.85x** | 1.41x → **3.37x** | 1.24x → **2.44x** |
| normalize | 1.98x → **2.51x** | 1.99x → **2.62x** | 1.43x → **1.99x** |
| kana2alphabet | 1.59x → **7.12x** | 2.72x → **17.14x** | 292.09x → **6643.66x** |
| kata2alphabet | 1.78x → **5.12x** | 2.23x → **12.09x** | 290.92x → **5831.32x** |
| alphabet2kana | 3.79x → **8.68x** | 4.89x → **8.23x** | 4.21x → **9.86x** |
| alphabet2kata | 4.18x → **8.55x** | 4.59x → **8.23x** | 3.97x → **9.48x** |
| hiragana2julius | 2.37x → **4.68x** | 2.44x → **4.72x** | 1.61x → **4.26x** |

jaconv_rs is faster than jaconv in all 36 cases. The smallest speedup is now 1.63x
(`enlarge_smallkana`, short); before, it was 1.19x (`h2z`, long). Raw results:
`bench/results/python-baseline.json` (before) and `bench/results/python-optimized.json`
(after).

### Rust level (criterion): median per call, before → after

| function | short | medium | long |
|---|---:|---:|---:|
| hira2kata | 201 ns → 92 ns (2.2x) | 3.75 µs → 1.56 µs (2.4x) | 3.80 ms → 1.65 ms (2.3x) |
| hira2hkata | 250 ns → 124 ns (2.0x) | 5.28 µs → 1.65 µs (3.2x) | 6.33 ms → 2.62 ms (2.4x) |
| kata2hira | 198 ns → 96 ns (2.1x) | 3.70 µs → 1.54 µs (2.4x) | 3.84 ms → 1.66 ms (2.3x) |
| enlarge_smallkana | 136 ns → 78 ns (1.7x) | 3.67 µs → 1.22 µs (3.0x) | 5.60 ms → 2.45 ms (2.3x) |
| h2z | 583 ns → 170 ns (3.4x) | 13.98 µs → 2.97 µs (4.7x) | 22.07 ms → 4.00 ms (5.5x) |
| z2h | 246 ns → 122 ns (2.0x) | 5.55 µs → 1.69 µs (3.3x) | 6.37 ms → 2.78 ms (2.3x) |
| normalize | 527 ns → 400 ns (1.3x) | 11.50 µs → 8.47 µs (1.4x) | 16.37 ms → 11.93 ms (1.4x) |
| kana2alphabet | 2.06 µs → 396 ns (5.2x) | 38.19 µs → 5.64 µs (6.8x) | 213.89 ms → 9.43 ms (22.7x) |
| kata2alphabet | 2.53 µs → 538 ns (4.7x) | 36.92 µs → 7.27 µs (5.1x) | 218.36 ms → 10.32 ms (21.2x) |
| alphabet2kana | 2.06 µs → 900 ns (2.3x) | 57.71 µs → 37.22 µs (1.6x) | 100.22 ms → 43.26 ms (2.3x) |
| alphabet2kata | 2.23 µs → 1.12 µs (2.0x) | 65.67 µs → 38.67 µs (1.7x) | 105.77 ms → 47.31 ms (2.2x) |
| hiragana2julius | 5.50 µs → 2.70 µs (2.0x) | 76.68 µs → 39.10 µs (2.0x) | 121.96 ms → 48.54 ms (2.5x) |

After optimization (full table):

| function | short | medium | long | long ÷ medium (bytes ratio ≈ 1024) | throughput (long) |
|---|---:|---:|---:|---:|---:|
| hira2kata | 92 ns | 1.56 µs | 1.65 ms | 1,062x | 634.5 MB/s |
| hira2hkata | 124 ns | 1.65 µs | 2.62 ms | 1,585x | 400.2 MB/s |
| kata2hira | 96 ns | 1.54 µs | 1.66 ms | 1,082x | 630.8 MB/s |
| enlarge_smallkana | 78 ns | 1.22 µs | 2.45 ms | 2,014x | 428.0 MB/s |
| h2z | 170 ns | 2.97 µs | 4.00 ms | 1,349x | 262.2 MB/s |
| z2h | 122 ns | 1.69 µs | 2.78 ms | 1,647x | 377.8 MB/s |
| normalize | 400 ns | 8.47 µs | 11.93 ms | 1,409x | 87.9 MB/s |
| kana2alphabet | 396 ns | 5.64 µs | 9.43 ms | 1,670x | 111.2 MB/s |
| kata2alphabet | 538 ns | 7.27 µs | 10.32 ms | 1,421x | 101.6 MB/s |
| alphabet2kana | 900 ns | 37.22 µs | 43.26 ms | 1,162x | 24.2 MB/s |
| alphabet2kata | 1.12 µs | 38.67 µs | 47.31 ms | 1,223x | 22.2 MB/s |
| hiragana2julius | 2.70 µs | 39.10 µs | 48.54 ms | 1,242x | 21.6 MB/s |

`kana2alphabet` and `kata2alphabet` no longer grow faster than the input: long ÷
medium is 1,670x and 1,421x, against 5,600x and 5,915x before. A size sweep is in
OPTIMIZE.md, change 1.

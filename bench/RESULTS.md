# Benchmark results

Measured on 2026-11-29, on the machine and with the settings listed below.
How to reproduce: [bench/README.md](README.md).

- Sections 1–3: the baseline of the straight port, before any optimization (PR #3).
- Section 4: after the optimizations in PR #4. Each change and its own before/after
  numbers are in [OPTIMIZE.md](OPTIMIZE.md).
- Section 5: the current numbers. The Python bindings require Python ≥ 3.11 (abi3-py311),
  and the Python benchmark passes a fresh str object to every call. **Use section 5 for
  Python-level comparisons;** sections 1 and 4 used the earlier method (one str object
  reused).
- Section 6: how `kana2alphabet`'s time grows with the input size, for jaconv, the
  straight port and the current build (measured on 2026-12-02).
- Section 7: where upstream jaconv spends its time in `kana2alphabet` and
  `alphabet2kana`, and the same replace chain in Rust (measured on 2026-12-02).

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

## 5. Python ≥ 3.11 build, and a fresh str object per call (current)

Same machine, settings and inputs as above. CPython 3.15.2 runs both libraries.

**What changed in the build.** The bindings target abi3-py311, and take `text` as `&str`.
With abi3 ≥ 3.10, PyO3 borrows the UTF-8 form that CPython keeps inside the str object
(`PyUnicode_AsUTF8AndSize`), instead of copying it into a Rust `String`. CPython still
builds that UTF-8 form the first time a str object is converted, except for ASCII-only
strings.

**What changed in the measurement, and why.** `bench/python/bench.py` now passes a fresh
str object with the same content to every call. The objects are built before the timed
loop. Before, every call reused one str object. With the new build, a reused object keeps
its cached UTF-8 form, so every call after the first skips the conversion. That would
favour jaconv_rs over real code, which usually converts each text once. Column (4) below
shows the size of that effect. `--same-object` keeps the old method available.

The full run checked again that jaconv and jaconv_rs return identical output for all 36
inputs.

### Python level: speedup over jaconv, section 4 → now

Section 4 used abi3-py39 and one reused str object. "Now" uses abi3-py311 `&str` and a
fresh str object per call.

| function | short | medium | long |
|---|---:|---:|---:|
| hira2kata | 2.07x → **2.40x** | 2.85x → **2.88x** | 2.59x → **2.59x** |
| hira2hkata | 1.86x → **2.21x** | 3.38x → **3.44x** | 2.50x → **2.47x** |
| kata2hira | 1.99x → **2.27x** | 2.77x → **2.81x** | 2.51x → **2.52x** |
| enlarge_smallkana | 1.63x → **1.99x** | 2.62x → **2.69x** | 2.33x → **2.28x** |
| h2z | 3.32x → **3.74x** | 4.83x → **4.86x** | 5.46x → **5.43x** |
| z2h | 1.85x → **2.10x** | 3.37x → **3.36x** | 2.44x → **2.41x** |
| normalize | 2.51x → **2.68x** | 2.62x → **2.62x** | 1.99x → **2.04x** |
| kana2alphabet | 7.12x → **7.61x** | 17.14x → **17.10x** | 6643.66x → **6697.58x** |
| kata2alphabet | 5.12x → **7.72x** | 12.09x → **11.18x** | 5831.32x → **5837.47x** |
| alphabet2kana | 8.68x → **9.18x** | 8.23x → **8.35x** | 9.86x → **9.89x** |
| alphabet2kata | 8.55x → **8.66x** | 8.23x → **7.56x** | 9.48x → **9.52x** |
| hiragana2julius | 4.68x → **4.94x** | 4.72x → **4.61x** | 4.26x → **4.15x** |

jaconv_rs is faster than jaconv in all 36 cases. The smallest speedup is 1.99x
(`enlarge_smallkana`, short).

Some cells moved for reasons unrelated to the build or the method:

- **`kata2alphabet` short (5.12x → 7.72x):** section 4's jaconv_rs time (0.93 µs) was an
  outlier. Both runs here gave 0.61–0.63 µs, and criterion gives 0.54 µs.
- **`enlarge_smallkana` medium:** jaconv itself measured 6.2 µs in some runs and 7.4 µs in
  one. Python-level times of a few µs vary by about ±5–20% between runs.

### Where the difference comes from (jaconv_rs time per call)

- (1) is section 4.
- (2) is the old build measured with the new method.
- (3) is the current build.
- (4) is the current build measured with the old method.

| function / size | (1) abi3-py39, same str | (2) abi3-py39, fresh str | (3) abi3-py311 `&str`, fresh str | (4) abi3-py311 `&str`, same str |
|---|---:|---:|---:|---:|
| hira2kata / short | 239 ns | 236 ns | 201 ns (1.18x vs 2) | 159 ns (1.27x vs 3) |
| hira2kata / medium | 2.64 µs | 2.63 µs | 2.61 µs (1.01x vs 2) | 2.15 µs (1.21x vs 3) |
| hira2kata / long | 2.91 ms | 2.89 ms | 2.90 ms (0.99x vs 2) | 2.33 ms (1.25x vs 3) |
| hira2hkata / short | 288 ns | 280 ns | 255 ns (1.09x vs 2) | 200 ns (1.27x vs 3) |
| hira2hkata / medium | 2.80 µs | 2.80 µs | 2.79 µs (1.00x vs 2) | 2.32 µs (1.20x vs 3) |
| hira2hkata / long | 3.98 ms | 3.99 ms | 4.06 ms (0.98x vs 2) | 3.44 ms (1.18x vs 3) |
| kata2hira / short | 247 ns | 241 ns | 215 ns (1.12x vs 2) | 166 ns (1.30x vs 3) |
| kata2hira / medium | 2.60 µs | 2.60 µs | 2.58 µs (1.01x vs 2) | 2.11 µs (1.22x vs 3) |
| kata2hira / long | 2.90 ms | 2.89 ms | 2.92 ms (0.99x vs 2) | 2.33 ms (1.25x vs 3) |
| enlarge_smallkana / short | 235 ns | 232 ns | 198 ns (1.17x vs 2) | 149 ns (1.33x vs 3) |
| enlarge_smallkana / medium | 2.35 µs | 2.41 µs | 2.30 µs (1.05x vs 2) | 1.83 µs (1.26x vs 3) |
| enlarge_smallkana / long | 3.94 ms | 4.22 ms | 3.98 ms (1.06x vs 2) | 3.28 ms (1.21x vs 3) |
| h2z / short | 314 ns | 313 ns | 277 ns (1.13x vs 2) | 235 ns (1.18x vs 3) |
| h2z / medium | 3.89 µs | 4.22 µs | 3.88 µs (1.09x vs 2) | 3.41 µs (1.14x vs 3) |
| h2z / long | 5.09 ms | 5.31 ms | 5.11 ms (1.04x vs 2) | 4.49 ms (1.14x vs 3) |
| z2h / short | 278 ns | 280 ns | 240 ns (1.17x vs 2) | 194 ns (1.24x vs 3) |
| z2h / medium | 2.84 µs | 2.83 µs | 2.82 µs (1.00x vs 2) | 2.33 µs (1.21x vs 3) |
| z2h / long | 3.98 ms | 4.01 ms | 4.04 ms (0.99x vs 2) | 3.41 ms (1.18x vs 3) |
| normalize / short | 543 ns | 538 ns | 501 ns (1.07x vs 2) | 454 ns (1.10x vs 3) |
| normalize / medium | 9.47 µs | 9.60 µs | 9.56 µs (1.00x vs 2) | 8.92 µs (1.07x vs 3) |
| normalize / long | 13.35 ms | 13.54 ms | 13.22 ms (1.02x vs 2) | 12.41 ms (1.06x vs 3) |
| kana2alphabet / short | 498 ns | 501 ns | 473 ns (1.06x vs 2) | 434 ns (1.09x vs 3) |
| kana2alphabet / medium | 6.08 µs | 6.34 µs | 6.07 µs (1.04x vs 2) | 5.56 µs (1.09x vs 3) |
| kana2alphabet / long | 9.18 ms | 9.26 ms | 9.21 ms (1.01x vs 2) | 8.85 ms (1.04x vs 3) |
| kata2alphabet / short | 926 ns | 626 ns | 608 ns (1.03x vs 2) | 557 ns (1.09x vs 3) |
| kata2alphabet / medium | 7.42 µs | 7.54 µs | 7.50 µs (1.01x vs 2) | 7.00 µs (1.07x vs 3) |
| kata2alphabet / long | 10.62 ms | 10.66 ms | 10.56 ms (1.01x vs 2) | 10.19 ms (1.04x vs 3) |
| alphabet2kana / short | 968 ns | 953 ns | 897 ns (1.06x vs 2) | 931 ns (0.96x vs 3) |
| alphabet2kana / medium | 35.21 µs | 35.40 µs | 34.99 µs (1.01x vs 2) | 35.39 µs (0.99x vs 3) |
| alphabet2kana / long | 42.68 ms | 43.40 ms | 42.55 ms (1.02x vs 2) | 42.79 ms (0.99x vs 3) |
| alphabet2kata / short | 1.14 µs | 1.18 µs | 1.12 µs (1.05x vs 2) | 1.11 µs (1.01x vs 3) |
| alphabet2kata / medium | 37.69 µs | 38.10 µs | 40.80 µs (0.93x vs 2) | 37.83 µs (1.08x vs 3) |
| alphabet2kata / long | 45.59 ms | 45.75 ms | 45.45 ms (1.01x vs 2) | 45.48 ms (1.00x vs 3) |
| hiragana2julius / short | 3.00 µs | 2.66 µs | 2.67 µs (0.99x vs 2) | 2.65 µs (1.01x vs 3) |
| hiragana2julius / medium | 39.69 µs | 39.56 µs | 40.69 µs (0.97x vs 2) | 40.29 µs (1.01x vs 3) |
| hiragana2julius / long | 46.84 ms | 46.84 ms | 47.68 ms (0.98x vs 2) | 47.36 ms (1.01x vs 3) |

- **New method on the old build ((1) → (2)):** no systematic change. Without abi3 ≥ 3.10,
  every call converts the str anyway, so reusing the object gave no advantage.
- **New build, fresh str objects ((2) → (3)):** 1.03–1.18x faster on short inputs, except
  `hiragana2julius` (0.99x). The bytes object and the copy into a `String` are gone. Medium and long inputs show no
  change beyond noise: the str still has to be converted to UTF-8 once, and building the
  result str is unchanged.
- **New build, reused str object ((3) → (4)):** the cached UTF-8 form is reused, so the
  per-character functions (including `h2z`) are 1.14–1.33x faster. `kana2alphabet`,
  `kata2alphabet` and `normalize` are 1.04–1.10x faster. The old method would have
  reported these gains, which is why the method changed.
- **No difference in (3) → (4):** `alphabet2kana` / `alphabet2kata` take ASCII input,
  which needs no conversion even when fresh. `hiragana2julius` spends almost all of its
  time converting.

Raw results:
- `bench/results/python-py311-fresh.json`: the current build, fresh str (3)
- `bench/results/python-py39-fresh.json`: abi3-py39, fresh str (2)
- `bench/results/python-py311-same-object.json`: the current build, reused str (4).
  jaconv_rs only; its jaconv times are copied from (3).

## 6. `kana2alphabet` by input size (2026-12-02)

Same machine and settings as above. Other desktop apps were closed, on AC power, and the
run was kept awake with `caffeinate -i` (load average 2–3 during the run, from background
system services). As a drift check, jaconv's 1 MB time (60.30 s) is 3.6% below
section 1 (62.56 s), and the straight port's (209.24 ms) 2.3% below (214.19 ms).

Inputs are prefixes of `kana2alphabet-long.txt` (1/16 … 1/1 of its characters, the same
prefixes as OPTIMIZE.md, change 1). Every call gets a fresh str object. Median of 5 repeats,
or of 3 when one call takes over 10 s. `bench/python/sweep.py` checks that jaconv and
jaconv_rs return the same output for every prefix before timing it.

- **jaconv:** jaconv 0.5.0 from PyPI.
- **straight port:** jaconv_rs built from 150ba4d (PR #3, before any optimization; abi3-py39).
- **current:** jaconv_rs 0.1.0 as released (v0.1.0; abi3-py311).

| prefix | chars | bytes | っ | jaconv | straight port | current | jaconv ÷ current |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1/16 | 22,310 | 65,552 | 756 | 247.60 ms | 4.24 ms | 473 µs | 524x |
| 1/8 | 44,621 | 131,073 | 1,448 | 966.93 ms | 9.81 ms | 1.00 ms | 965x |
| 1/4 | 89,242 | 262,220 | 2,835 | 3.83 s | 25.31 ms | 2.09 ms | 1,836x |
| 1/2 | 178,484 | 524,324 | 5,555 | 15.05 s | 68.50 ms | 4.60 ms | 3,270x |
| 1/1 | 356,969 | 1,048,575 | 11,081 | 60.30 s | 209.24 ms | 9.19 ms | 6,562x |

Growth per doubling of the input (linear growth is 2.0x):

| step | jaconv | straight port | current |
|---|---:|---:|---:|
| 1/16 → 1/8 | 3.91x | 2.32x | 2.12x |
| 1/8 → 1/4 | 3.96x | 2.58x | 2.08x |
| 1/4 → 1/2 | 3.93x | 2.71x | 2.21x |
| 1/2 → 1/1 | 4.01x | 3.05x | 2.00x |

- **jaconv** grows about 4x per doubling: quadratic (jaconv#55).
- **The straight port** grows 2.3x → 3.1x per doubling. It kept upstream's loop, so it is
  quadratic too, with a smaller constant.
- **The current build** grows 2.00–2.21x per doubling: close to linear.

Raw results:
- `bench/results/python-sweep-kana2alphabet.json`: jaconv and the current build
- `bench/results/python-sweep-kana2alphabet-before-optimization.json`: the straight port
  (its jaconv run was only the output check, not timed)

## 7. Where upstream spends its time: `kana2alphabet`, `alphabet2kana` (2026-12-02)

Same machine and settings as above. Other desktop apps were closed, on AC power, and the
run was kept awake with `caffeinate -i` (load average 2–3 during the run, from background
system services). Why did the straight port gain 1.2–1.5x on some functions and
4–5x on `alphabet2kana`? This section splits upstream's time by stage.

How (`bench/python/profile_upstream.py`, `bench/replace-chain`):
- **kana2alphabet:** timed whole, and again cut just before its final
  `while 'っ' in text:` loop (built from upstream's own source, cut at that line).
  The difference is the loop's share.
- **alphabet2kana:** run stage by stage: `lower()`, the 305 `str.replace` calls
  (read from upstream's source with `ast`, in order), `str.translate`, and the final
  per-character loop. The staged version is checked against `jaconv.alphabet2kana`.
  Each replace call is timed on its own and counted as a **hit** (it changed the
  text) or a **miss** (it did not). Median per stage over 201 runs (medium) or 7 (long).
- **The same chain in Rust:** `bench/replace-chain` runs the 305 pairs the way the
  straight port's `replace_all` did (150ba4d: `contains`, then `replace` on a match),
  on the same lowercased input, timed the same way. Median over 2,001 runs (medium) or 7 (long).

### `kana2alphabet`: the っ loop

| input | っ | whole | before the loop | loop's share |
|---|---:|---:|---:|---:|
| short (20 chars) | 0 | 3.56 µs | 3.55 µs | none (no っ) |
| medium (1 KB) | 12 | 104.03 µs | 44.68 µs | **57%** |

The long input is left out: one call takes about a minute (section 6).

### `alphabet2kana`: by stage

| stage | medium | share | long | share |
|---|---:|---:|---:|---:|
| `lower()` | 0.37 µs | 0.1% | 0.28 ms | 0.1% |
| replace, hits | 117.09 µs | 39.4% | 231.25 ms | 56.2% |
| replace, misses | 145.46 µs | 48.9% | 140.57 ms | 34.2% |
| `str.translate` | 8.79 µs | 3.0% | 11.06 ms | 2.7% |
| per-character loop (Python) | 25.79 µs | **8.7%** | 28.45 ms | **6.9%** |
| staged total | 297.51 µs | | 411.62 ms | |
| whole function (as bench.py) | 287.57 µs | | 413.56 ms | |

Hits / misses: 97 / 208 (medium), 134 / 171 (long).

- The replace chain (C) is 88–90% of the time. The Python loop is 7–9%.
- After the first replace (`tch` → `っch`) the text holds kana, so CPython stores it
  with 2 bytes per character for the other 304 calls. This is **not** what makes the
  misses slow: the missed pairs take about the same time on a 1-byte str and on a
  2-byte str of the same text (medium 150.13 µs vs 151.83 µs over 205 pairs; long
  157.88 ms vs 157.11 ms over 168 pairs).

### The same chain: CPython `str.replace` vs Rust (straight port)

| | CPython: hits | Rust: hits | ratio | CPython: misses | Rust: misses | ratio | CPython: chain | Rust: chain | ratio |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| medium | 117.09 µs | 44.3 µs | 2.6x | 145.46 µs | 8.8 µs | **16.5x** | 262.55 µs | 53.2 µs | 4.9x |
| long | 231.25 ms | 83.92 ms | 2.8x | 140.57 ms | 7.52 ms | **18.7x** | 371.83 ms | 91.44 ms | 4.1x |

- Doing the same 305 passes, Rust was 4.1–4.9x faster than CPython's `str.replace`.
  This matches the straight port's 4.2–4.9x on `alphabet2kana` (section 1).
- The largest gap is in the misses (16.5–18.7x): a pass that finds nothing still scans the
  whole string, and the Rust scan was much faster on this input. Why the search itself
  is faster (the algorithms inside CPython and Rust's std) was not examined.
- So the straight port's 4–5x on `alphabet2kana` came from the C replace chain running
  faster in Rust, not from replacing Python-level loops (7–9% of the time).
- For comparison, `kana2alphabet`'s Python っ loop is 57% of its time on medium input
  (above), and the straight port gained 2.72x there (section 1).

Raw results:
- `bench/results/python-profile-upstream.json`
- `bench/results/rust-replace-chain-alphabet2kana.txt`

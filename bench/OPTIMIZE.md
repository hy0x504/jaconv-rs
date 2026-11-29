# Optimization log

Baseline: [RESULTS.md](RESULTS.md) (PR #3). Same machine and settings. Final
before/after tables: RESULTS.md, section 4.

## Summary

Adopted:

| # | change | main effect (criterion, long input) |
|---|---|---|
| 1 | Resolve っ in one pass (O(n)) | kana2alphabet 214 → 65 ms; the quadratic growth is gone |
| 3 | Compile-time direct-index tables in `translate` | per-character functions 2.0–3.4x faster |
| 4 | One pass for the h2z dakuten merge and the normalize prefix | h2z 19.3 → 4.0 ms; normalize 16.3 → 10.9 ms |
| 5 | Merge independent replace pairs into single passes | kana2alphabet 62 → 9.6 ms, alphabet2kana 100 → 44 ms, hiragana2julius 123 → 45 ms |
| 6 | Fix: restore the inline `translate` loop | undoes a 1.3–1.8x regression that change 4 caused |

Tried and not adopted:

- **2a: `PyBackedStr` for `text` (abi3-py39).** No measurable gain.
- **2b: abi3-py310.** Measured only, and left for the owner to decide. It gives about
  10% for `hira2kata` medium/long when the same str object is passed again, and
  nothing with fresh str objects.
- **4: linear rule search in normalize.** Slower than the 23-pass chain on short and
  medium inputs. Replaced by a sorted index before committing.
- **5: bucketing group sources by first byte.** Every kana starts with byte 0xE3, so the
  kana chains got slower, and `hiragana2julius` became slower than jaconv. Replaced by
  first-char buckets before committing.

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

## 3. Direct-index lookup for the per-character tables

`translate` used to binary-search the sorted `(char, &str)` table for every char
(about 7 comparisons for 94 entries). Every key of every table lies in one of three
256-char blocks (U+00xx, U+30xx, U+FFxx). So each table now gets a `[[u16; 256]; 3]`
index, built at compile time by a `const fn`. An entry holds the key's position in
the table plus one. A table with a key outside these blocks fails to compile. The
index adds 1.5 KB per table, for 20 tables. `translate` also skips the `ignore` scan
when `ignore` is empty. No new dependencies.

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| hira2kata/short | 201 ns → 90 ns (2.23x) | 370 ns → 241 ns (1.53x) | 1.35x → 2.07x |
| hira2kata/medium | 3.76 µs → 1.56 µs (2.42x) | 4.95 µs → 2.66 µs (1.86x) | 1.52x → 2.83x |
| hira2kata/long | 3.81 ms → 1.63 ms (2.33x) | 5.10 ms → 2.96 ms (1.72x) | 1.48x → 2.54x |
| hira2hkata/short | 251 ns → 123 ns (2.05x) | 431 ns → 286 ns (1.50x) | 1.26x → 1.89x |
| hira2hkata/medium | 5.31 µs → 1.62 µs (3.28x) | 6.58 µs → 2.81 µs (2.34x) | 1.45x → 3.39x |
| hira2hkata/long | 6.34 ms → 2.56 ms (2.47x) | 7.79 ms → 4.01 ms (1.94x) | 1.28x → 2.49x |
| kata2hira/short | 199 ns → 94 ns (2.11x) | 365 ns → 246 ns (1.48x) | 1.36x → 2.01x |
| kata2hira/medium | 3.69 µs → 1.53 µs (2.41x) | 4.81 µs → 2.61 µs (1.84x) | 1.51x → 2.79x |
| kata2hira/long | 3.82 ms → 1.65 ms (2.32x) | 5.06 ms → 2.90 ms (1.75x) | 1.44x → 2.52x |
| enlarge_smallkana/short | 139 ns → 77 ns (1.80x) | 308 ns → 237 ns (1.30x) | 1.27x → 1.66x |
| enlarge_smallkana/medium | 3.69 µs → 1.22 µs (3.03x) | 4.83 µs → 2.34 µs (2.06x) | 1.28x → 2.64x |
| enlarge_smallkana/long | 5.60 ms → 2.41 ms (2.32x) | 7.14 ms → 3.98 ms (1.79x) | 1.24x → 2.22x |
| h2z/short | 597 ns → 519 ns (1.15x) | 765 ns → 667 ns (1.15x) | 1.37x → 1.58x |
| h2z/medium | 13.89 µs → 11.21 µs (1.24x) | 15.06 µs → 12.25 µs (1.23x) | 1.25x → 1.54x |
| h2z/long | 22.03 ms → 19.01 ms (1.16x) | 23.48 ms → 20.54 ms (1.14x) | 1.18x → 1.35x |
| z2h/short | 273 ns → 117 ns (2.34x) | 427 ns → 282 ns (1.51x) | 1.24x → 1.87x |
| z2h/medium | 5.55 µs → 1.65 µs (3.36x) | 6.74 µs → 2.86 µs (2.36x) | 1.41x → 3.33x |
| z2h/long | 6.37 ms → 2.56 ms (2.49x) | 7.77 ms → 4.01 ms (1.94x) | 1.26x → 2.43x |
| kana2alphabet/short | 2.12 µs → 2.02 µs (1.05x) | 2.23 µs → 2.14 µs (1.05x) | 1.61x → 1.68x |
| kana2alphabet/medium | 38.50 µs → 36.78 µs (1.05x) | 38.93 µs → 37.56 µs (1.04x) | 2.71x → 2.80x |
| kana2alphabet/long | 62.72 ms → 64.84 ms (0.97x) | 63.94 ms → 62.04 ms (1.03x) | 978.44x → 1008.39x |
| alphabet2kana/short | 2.07 µs → 2.02 µs (1.03x) | 2.21 µs → 2.09 µs (1.05x) | 3.82x → 4.03x |
| alphabet2kana/medium | 58.92 µs → 56.39 µs (1.04x) | 60.38 µs → 57.67 µs (1.05x) | 4.78x → 5.01x |
| alphabet2kana/long | 100.00 ms → 97.46 ms (1.03x) | 100.94 ms → 97.98 ms (1.03x) | 4.18x → 4.31x |

The per-character functions are 2.0–3.4x faster in Rust and 1.3–2.4x faster from
Python. Compared with jaconv, they went from 1.2–1.5x to 1.7–3.4x. `h2z` gains less
(1.15–1.24x), because most of its time is the dakuten replace chain (see change 4).
`kana2alphabet` and `alphabet2kana` use `translate` for one small table and change
by ≤ 5%.

## 4. One pass for the h2z dakuten merge and the normalize prefix

**h2z.** Before the table lookup, upstream runs a 26-pair replace chain (`ｶﾞ` → `ガ`, ...).
Every pattern is a half-width base followed by ﾞ or ﾟ. No mark and no output is a base,
so matches cannot overlap or chain. That makes the chain equal to one left-to-right
pass that merges a base with the following mark. The merged char then goes through the
same `ignore` check and table lookup as before. The merge still happens before
`ignore` is consulted, as upstream does.

**normalize.** The 23 rules each map one char, and no output is a source. So the chain
is a per-char map where the first rule for a char wins. (U+2010 has two rules. U+2015
maps to `-`, so its later `ー` rule never applies.) The map is a compile-time sorted
index, `(code point, rule)`, that keeps only the first rule per source.

Unit tests `dakuten_patterns_are_independent` and `normalize_rules_are_a_char_map` check
these conditions on the tables, and compare the one-pass result with the replace
chain. Beyond the parity tests, 360,000 random h2z calls (all 8 flag combinations, 4
`ignore` values) and 120,000 random normalize calls (all 4 modes) matched upstream.

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| h2z/short | 525 ns → 172 ns (3.06x) | 716 ns → 323 ns (2.21x) | 1.47x → 3.25x |
| h2z/medium | 11.30 µs → 3.01 µs (3.75x) | 12.75 µs → 3.95 µs (3.23x) | 1.48x → 4.76x |
| h2z/long | 19.31 ms → 4.04 ms (4.78x) | 20.61 ms → 5.19 ms (3.97x) | 1.35x → 5.35x |
| normalize/short | 520 ns → 379 ns (1.37x) | 704 ns → 557 ns (1.26x) | 1.96x → 2.48x |
| normalize/medium | 11.35 µs → 8.35 µs (1.36x) | 12.75 µs → 9.63 µs (1.32x) | 1.95x → 2.58x |
| normalize/long | 16.31 ms → 10.95 ms (1.49x) | 18.77 ms → 13.23 ms (1.42x) | 1.42x → 2.02x |

**Regression found later:** this change also moved `translate`'s loop body into a shared
`translate_char` helper, so that h2z could reuse it. That made the other per-character
functions about 1.45x slower, but only h2z and normalize were measured for this
change, so it went unnoticed until the final full run. Fixed in change 6.

Tried and not adopted: the first version of the normalize map searched the 23 rules
in order for every char at or above U+02D7, which covers all kana and kanji. It was
slower than the 23-pass chain on short and medium inputs: 0.88x and 0.86x in
criterion (520 → 593 ns, 11.35 → 13.17 µs), and only 1.06x faster on long input. The
sorted index replaced it before committing.

## 5. Fewer passes for the long replace chains (kana2alphabet, alphabet2kana, hiragana2julius)

Consecutive pairs of a chain are merged into one left-to-right pass when that provably
cannot change the result:

1. **The sources are distinct and no two overlap.** Neither contains the other, and no
   suffix of one is a prefix of the other. So their matches in the text are disjoint,
   and at most one source can match at any position.
2. **No output contains a char used by any source in the group.** So a replacement can
   never create or complete a match for another pair of the group.

Under these two conditions, each pair matches exactly where it would have matched when
the pairs run one after another. A pair that breaks the conditions runs on its own,
as before. An example is `bb` → `っb`, whose output still contains `b`. The plan is
computed from the upstream tables on first use (`OnceLock`, std only). No pair was
reordered or rewritten by hand.

| chain | pairs | passes before | passes after (merged groups + single pairs) |
|---|---:|---:|---:|
| kana2alphabet | 120 | 120 | 3 (3 + 0) |
| alphabet2kana | 305 | 305 | 28 (7 + 21) |
| hiragana2julius | 282 | 282 | 5 (5 + 0) |

Checked:
- All parity tests pass.
- Unit test `grouped_chains_match_plain_replace` compares the grouped chains with the
  plain chain on 60,000 random strings built from source pieces.
- `chain_plans` pins the pass counts above.
- 200,000 random calls of the five affected functions matched upstream jaconv.

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| kana2alphabet/short | 2.16 µs → 439 ns (4.93x) | 2.26 µs → 557 ns (4.06x) | 1.59x → 6.46x |
| kana2alphabet/medium | 38.64 µs → 6.35 µs (6.08x) | 38.77 µs → 6.97 µs (5.56x) | 2.72x → 15.11x |
| kana2alphabet/long | 62.21 ms → 9.59 ms (6.49x) | 62.76 ms → 10.00 ms (6.28x) | 996.85x → 6255.26x |
| kata2alphabet/short | 2.46 µs → 579 ns (4.25x) | 2.59 µs → 707 ns (3.66x) | 1.81x → 6.61x |
| kata2alphabet/medium | 35.93 µs → 8.12 µs (4.42x) | 36.66 µs → 8.54 µs (4.29x) | 2.30x → 9.87x |
| kata2alphabet/long | 63.66 ms → 11.44 ms (5.56x) | 64.94 ms → 11.87 ms (5.47x) | 986.48x → 5398.16x |
| alphabet2kana/short | 2.08 µs → 900 ns (2.31x) | 2.18 µs → 1.01 µs (2.15x) | 3.87x → 8.35x |
| alphabet2kana/medium | 58.29 µs → 37.51 µs (1.55x) | 60.52 µs → 37.38 µs (1.62x) | 4.77x → 7.73x |
| alphabet2kana/long | 100.51 ms → 44.13 ms (2.28x) | 100.51 ms → 45.22 ms (2.22x) | 4.20x → 9.33x |
| alphabet2kata/short | 2.19 µs → 1.08 µs (2.02x) | 2.28 µs → 1.20 µs (1.90x) | 4.31x → 8.20x |
| alphabet2kata/medium | 63.27 µs → 39.64 µs (1.60x) | 65.24 µs → 40.29 µs (1.62x) | 4.77x → 7.72x |
| alphabet2kata/long | 103.74 ms → 47.67 ms (2.18x) | 104.85 ms → 48.60 ms (2.16x) | 4.14x → 8.94x |
| hiragana2julius/short | 5.59 µs → 2.51 µs (2.23x) | 5.78 µs → 2.62 µs (2.21x) | 2.32x → 5.13x |
| hiragana2julius/medium | 77.52 µs → 38.68 µs (2.00x) | 78.11 µs → 39.23 µs (1.99x) | 2.41x → 4.81x |
| hiragana2julius/long | 122.72 ms → 45.44 ms (2.70x) | 123.65 ms → 46.22 ms (2.68x) | 1.61x → 4.31x |

Tried and not adopted: the first version bucketed the sources by their first **byte**.
Every hiragana and katakana char starts with byte `0xE3` in UTF-8. So all kana sources
of a group (up to 114) shared one bucket, and every kana char was compared against
all of them. That made the kana chains slower, and `hiragana2julius` became slower
than upstream jaconv:

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| kana2alphabet/short | 2.16 µs → 2.87 µs (0.75x) | 2.26 µs → 3.00 µs (0.75x) | 1.59x → 1.20x |
| kana2alphabet/medium | 38.64 µs → 63.25 µs (0.61x) | 38.77 µs → 63.05 µs (0.61x) | 2.72x → 1.67x |
| kana2alphabet/long | 62.21 ms → 64.28 ms (0.97x) | 62.76 ms → 64.43 ms (0.97x) | 996.85x → 971.11x |
| kata2alphabet/short | 2.46 µs → 3.66 µs (0.67x) | 2.59 µs → 3.80 µs (0.68x) | 1.81x → 1.23x |
| kata2alphabet/medium | 35.93 µs → 55.19 µs (0.65x) | 36.66 µs → 55.53 µs (0.66x) | 2.30x → 1.52x |
| kata2alphabet/long | 63.66 ms → 66.18 ms (0.96x) | 64.94 ms → 66.53 ms (0.98x) | 986.48x → 962.84x |
| hiragana2julius/short | 5.59 µs → 12.52 µs (0.45x) | 5.78 µs → 12.56 µs (0.46x) | 2.32x → 1.07x |
| hiragana2julius/medium | 77.52 µs → 209.70 µs (0.37x) | 78.11 µs → 209.41 µs (0.37x) | 2.41x → 0.90x |
| hiragana2julius/long | 122.72 ms → 213.47 ms (0.57x) | 123.65 ms → 212.44 ms (0.58x) | 1.61x → 0.94x |

Bucketing by the first **char** (direct index over the same three blocks as `Lut`)
fixed it before committing.

## 6. Fix: restore the inline `translate` loop (regression from change 4)

The final full run showed the per-character functions slower than right after change 3.
For example, `hira2kata` long took 2.41 ms in criterion, against 1.63 ms. Measuring each
commit located the cause:

| commit | hira2kata medium | hira2kata long | z2h long |
|---|---:|---:|---:|
| change 3 (3d15443) | 1.56 µs | 1.64 ms | 2.56 ms |
| change 4 (be9d9c3) | 2.32 µs | 2.42 ms | 3.35 ms |
| change 5 (81b41ee) | 2.22 µs | 2.37 ms | 3.30 ms |

Change 4 routed `translate`'s hot loop through the shared `translate_char` helper.
`translate` now has its own loop body again, and only h2z uses the helper.

| function / size | criterion before → after | Python (jaconv_rs) before → after | speedup vs jaconv before → after |
|---|---:|---:|---:|
| hira2kata/short | 113 ns → 90 ns (1.26x) | 266 ns → 241 ns (1.10x) | 1.88x → 2.07x |
| hira2kata/medium | 2.24 µs → 1.55 µs (1.45x) | 3.19 µs → 2.64 µs (1.21x) | 2.36x → 2.86x |
| hira2kata/long | 2.40 ms → 1.65 ms (1.46x) | 3.66 ms → 2.91 ms (1.26x) | 2.06x → 2.59x |
| hira2hkata/short | 147 ns → 123 ns (1.19x) | 302 ns → 287 ns (1.05x) | 1.79x → 1.88x |
| hira2hkata/medium | 2.12 µs → 1.63 µs (1.31x) | 3.16 µs → 2.81 µs (1.13x) | 3.01x → 3.39x |
| hira2hkata/long | 3.32 ms → 2.58 ms (1.29x) | 4.71 ms → 4.02 ms (1.17x) | 2.12x → 2.49x |
| kata2hira/short | 115 ns → 95 ns (1.21x) | 265 ns → 246 ns (1.08x) | 1.87x → 2.01x |
| kata2hira/medium | 2.14 µs → 1.53 µs (1.40x) | 3.09 µs → 2.60 µs (1.19x) | 2.35x → 2.79x |
| kata2hira/long | 2.41 ms → 1.65 ms (1.46x) | 3.69 ms → 2.91 ms (1.27x) | 1.98x → 2.51x |
| enlarge_smallkana/short | 113 ns → 76 ns (1.48x) | 272 ns → 233 ns (1.17x) | 1.44x → 1.69x |
| enlarge_smallkana/medium | 2.16 µs → 1.23 µs (1.76x) | 3.02 µs → 2.34 µs (1.29x) | 2.04x → 2.64x |
| enlarge_smallkana/long | 3.94 ms → 2.43 ms (1.62x) | 5.28 ms → 3.98 ms (1.33x) | 1.67x → 2.22x |
| z2h/short | 145 ns → 117 ns (1.23x) | 306 ns → 282 ns (1.09x) | 1.73x → 1.88x |
| z2h/medium | 2.20 µs → 1.65 µs (1.33x) | 3.25 µs → 2.84 µs (1.15x) | 2.93x → 3.35x |
| z2h/long | 3.30 ms → 2.57 ms (1.28x) | 4.72 ms → 3.98 ms (1.19x) | 2.06x → 2.45x |
| h2z/short | 165 ns → 166 ns (0.99x) | 319 ns → 320 ns (1.00x) | 3.29x → 3.29x |
| h2z/medium | 2.88 µs → 2.94 µs (0.98x) | 3.96 µs → 3.86 µs (1.03x) | 4.75x → 4.88x |
| h2z/long | 4.00 ms → 3.98 ms (1.01x) | 5.18 ms → 5.10 ms (1.01x) | 5.37x → 5.44x |

Lesson: a change to shared code (`translate`, `replace_all`, `Lut`) must be measured on
every function that uses that code, not only on the function it targets.

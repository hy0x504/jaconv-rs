# Benchmarks

Results: [RESULTS.md](RESULTS.md).

| file | what it does |
|---|---|
| `gen_inputs.py` | Writes seeded, synthetic inputs to `target/bench-inputs/<function>-<size>.txt`. |
| `python/bench.py` | Compares jaconv 0.5.0 and jaconv_rs from Python, on the same inputs. |
| `python/sweep.py` | Times one function (default `kana2alphabet`) on prefixes of its long input, to show how the time grows with the size. |
| `criterion/` | criterion benchmark of the core Rust crate on the same inputs (a standalone crate, not part of the published package). |
| `summarize_criterion.py` | Prints a markdown table from `bench/criterion/target/criterion`. |

Sizes: short = 20 characters, medium ≈ 1 KB, long ≈ 1 MB of UTF-8.
Every function is called with its default arguments.

## Reproduce

Run from the repository root. Close other heavy programs, use AC power, and do
not run the Python and Rust benchmarks at the same time.

```sh
# 1. Inputs (deterministic: the same files every time)
python3 -I bench/gen_inputs.py

# 2. Python level: jaconv 0.5.0 from PyPI vs jaconv_rs built in release mode
#    (Python >= 3.11; every call gets a fresh str object, see bench/python/bench.py)
python3 -m venv .venv-bench
.venv-bench/bin/pip install "jaconv==0.5.0" "maturin>=1.9.4,<2"
.venv-bench/bin/maturin build --release -m bindings/python/Cargo.toml --out target/wheels-bench
.venv-bench/bin/pip install --no-index --find-links target/wheels-bench jaconv-rs
.venv-bench/bin/python bench/python/bench.py --json target/bench-python.json
#    The full run takes about 10 minutes, mostly jaconv's kana2alphabet and kata2alphabet
#    on the long input (about 1 minute per call). Use --only <function ...> to run a subset.

# 3. Rust level (criterion; about 7 minutes)
cargo bench --manifest-path bench/criterion/Cargo.toml
python3 -I bench/summarize_criterion.py
```

`bench.py` checks that both libraries return the same output for every input
before timing it, and exits with an error on any mismatch.

Record the environment with the results: machine, OS, CPU, power source, Python
and Rust versions, and build settings (see RESULTS.md for the list).

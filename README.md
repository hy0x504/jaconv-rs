# jaconv-rs

> 🚧 Work in progress

Rust port of [jaconv](https://github.com/ikegami-yukino/jaconv) — a Japanese character converter for
hiragana, katakana, half-width (hankaku), full-width (zenkaku) and romaji.

Goal: **identical output to jaconv 0.5.0**, verified against ~50,000 cases generated from the original Python library.

```rust
assert_eq!(jaconv::hira2kata("ともえまみ", ""), "トモエマミ");
```

## Python

Python bindings (PyO3) live in [`bindings/python`](bindings/python). The API matches jaconv
0.5.0, so existing code works with `import jaconv_rs as jaconv`. See
[bindings/python/README.md](bindings/python/README.md). Requires Python 3.11 or later
(abi3 wheels).

## Differences from jaconv

- A character in `ignore` that is not part of the conversion table is skipped
  (jaconv raises `KeyError`).
- Python bindings only: non-`str` `text` raises `TypeError` (jaconv: `AttributeError`), and
  strings with lone surrogates raise `UnicodeEncodeError` (jaconv passes them through).

## Development

```sh
cargo test --test parity

# Python bindings
pip install "maturin>=1.9.4,<2" pytest
maturin build --release -m bindings/python/Cargo.toml --out dist
pip install --no-index --find-links dist jaconv-rs
pytest bindings/python/tests   # set JACONV_UPSTREAM to a jaconv checkout to also run its tests
```

`src/tables.rs` and `tests/fixtures/` are generated from upstream jaconv by the scripts in `tools/`.

## License

MIT. Based on jaconv by Yukino Ikegami (MIT).

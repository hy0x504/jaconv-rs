# jaconv-rs

> 🚧 Work in progress

Rust port of [jaconv](https://github.com/ikegami-yukino/jaconv) — a Japanese character converter for
hiragana, katakana, half-width (hankaku), full-width (zenkaku) and romaji.

Goal: **identical output to jaconv 0.5.0**, verified against ~50,000 cases generated from the original Python library.

```rust
assert_eq!(jaconv::hira2kata("ともえまみ", ""), "トモエマミ");
```

## Differences from jaconv

- A character in `ignore` that is not part of the conversion table is skipped
  (jaconv raises `KeyError`).

## Development

```sh
cargo test --test parity
```

`src/tables.rs` and `tests/fixtures/` are generated from upstream jaconv by the scripts in `tools/`.

## License

MIT. Based on jaconv by Yukino Ikegami (MIT).

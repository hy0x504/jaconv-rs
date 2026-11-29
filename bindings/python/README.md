# jaconv-rs (Python)

Python bindings for [jaconv-rs](https://github.com/hy0x504/jaconv-rs), a Rust port of
[jaconv](https://github.com/ikegami-yukino/jaconv) 0.5.0 — a Japanese character converter for
hiragana, katakana, half-width (hankaku), full-width (zenkaku) and romaji.

The output is identical to jaconv 0.5.0, verified against ~50,000 cases generated from the
original Python library.

```sh
pip install jaconv-rs
```

## Usage

The API matches jaconv 0.5.0: the same function names, parameter names, keyword arguments,
defaults and aliases. Existing code works by changing the import:

```python
import jaconv_rs as jaconv

jaconv.hira2kata("ともえまみ")                      # 'トモエマミ'
jaconv.h2z("ﾃｨﾛﾌｨﾅｰﾚ")                             # 'ティロフィナーレ'
jaconv.z2h("ＡＢＣ１２３", ascii=True, digit=True)  # 'ABC123'
jaconv.normalize("ﾃｨﾛ･フィナ〜レ", "NFKC")          # 'ティロ・フィナーレ'
jaconv.kana2alphabet("まみさん")                    # 'mamisan'
jaconv.hiragana2julius("てんき")                    # 't e N k i'
```

Functions: `hira2kata`, `hira2hkata`, `kata2hira`, `enlarge_smallkana`, `h2z`, `z2h`,
`normalize`, `kana2alphabet`, `kata2alphabet`, `alphabet2kana`, `alphabet2kata`,
`hiragana2julius`. Aliases: `han2zen`, `hankaku2zenkaku`, `zen2han`, `zenkaku2hankaku`,
and the deprecated `enlargesmallkana` (emits `UserWarning`, as in jaconv).

Requires Python 3.11 or later (abi3 wheels). Type hints are included.

## Differences from jaconv

- **`ignore` with a character outside the conversion table:** the character is skipped.
  jaconv raises `KeyError`, for example `jaconv.hira2kata("あ", ignore="ン")`.
  With jaconv-rs this returns `"ア"`.
- **Non-`str` `text`:** raises `TypeError`. jaconv raises `AttributeError`.
- **Strings containing lone surrogates** (such as `"\ud800"`): raise `UnicodeEncodeError`,
  because Rust strings must be valid UTF-8. jaconv passes them through.

## License

MIT. Based on jaconv by Yukino Ikegami (MIT).

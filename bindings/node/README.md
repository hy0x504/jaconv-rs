# jaconv-rs (Node.js)

Node.js bindings for [jaconv-rs](https://github.com/hy0x504/jaconv-rs), a Rust port of
[jaconv](https://github.com/ikegami-yukino/jaconv) 0.5.0 — a Japanese character converter for
hiragana, katakana, half-width (hankaku), full-width (zenkaku) and romaji.

The output is identical to Python jaconv 0.5.0, verified against ~50,000 cases generated from
the original library.

This is not the npm package [`jaconv`](https://www.npmjs.com/package/jaconv), a separate
JavaScript library with a different API.

```sh
npm install jaconv-rs
```

## Usage

The function names are the same as in Python jaconv. JavaScript has no keyword arguments, so
`ignore`, `kana`, `ascii` and `digit` go in an options object.

```js
import { h2z, hira2kata, hiragana2julius, kana2alphabet, normalize, z2h } from "jaconv-rs";

hira2kata("ともえまみ");                                 // 'トモエマミ'
hira2kata("ともえまみ", { ignore: "み" });               // 'トモエマみ'
h2z("ﾃｨﾛﾌｨﾅｰﾚ");                                         // 'ティロフィナーレ'
z2h("ＡＢＣ１２３", { ascii: true, digit: true });       // 'ABC123'
normalize("ﾃｨﾛ･フィナ〜レ", "NFKC");                      // 'ティロ・フィナーレ'
kana2alphabet("まみさん");                               // 'mamisan'
hiragana2julius("てんき");                               // 't e N k i'
```

`require("jaconv-rs")` works too. TypeScript types are included.

| function | second argument |
|---|---|
| `hira2kata`, `hira2hkata`, `kata2hira`, `enlarge_smallkana` | `{ ignore }` |
| `h2z` (aliases `han2zen`, `hankaku2zenkaku`), `z2h` (aliases `zen2han`, `zenkaku2hankaku`) | `{ ignore, kana = true, ascii = false, digit = false }` |
| `normalize` | `'NFC'`, `'NFD'`, `'NFKC'` (default) or `'NFKD'` |
| `kana2alphabet`, `kata2alphabet`, `alphabet2kana`, `alphabet2kata`, `hiragana2julius` | none |

Requires Node.js 22 or later. Prebuilt binaries are included for Linux x64 / arm64 (glibc and
musl), macOS x64 / arm64 and Windows x64. There is no install script.

## Differences from jaconv

- **Options are an object.** Python's `hira2kata("あい", "あ")` is
  `hira2kata("あい", { ignore: "あ" })` here. Passing a string or an array as the second
  argument throws a `TypeError` instead of being ignored.
- **`ignore` with a character outside the conversion table:** the character is skipped.
  jaconv raises `KeyError`, for example `jaconv.hira2kata("あ", ignore="ン")`.
  With jaconv-rs, `hira2kata("あ", { ignore: "ン" })` returns `"ア"`.
- **Strings containing lone surrogates** (such as `"\ud800"`) throw a `TypeError`, because
  Rust strings must be valid Unicode. jaconv passes them through. Use
  `text.toWellFormed()` first if you want them replaced with U+FFFD.
- **Types are checked.** `ignore` must be a string, and `kana`, `ascii` and `digit` must be
  booleans; anything else throws a `TypeError`. jaconv also accepts an iterable for `ignore`
  and any truthy or falsy value for the flags.
- **An invalid `normalize` mode** throws a `RangeError` (like `String.prototype.normalize`).
  jaconv raises `ValueError`.
- **`enlargesmallkana`,** deprecated in jaconv, is not included. Use `enlarge_smallkana`.

## Development

Needs Rust 1.88 or later (the `jaconv-rs` crate itself needs only 1.85).

```sh
cd bindings/node
npm ci
npm run build  # writes index.js, index.d.ts and jaconv-rs.<platform>.node (not committed)
npm test       # fixture parity, API and type tests
```

## License

MIT. Based on jaconv by Yukino Ikegami (MIT).

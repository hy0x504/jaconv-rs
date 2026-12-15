# jaconv-rs

[English](README.md) | 日本語

Yukino Ikegami さんによる日本語文字変換ライブラリ [jaconv](https://github.com/ikegami-yukino/jaconv) を
Rust に移植したもので、Python からも使えます。ひらがな・カタカナ・半角・全角・ローマ字の相互変換と、
テキストの正規化ができます。

- **出力は jaconv 0.5.0 と同じ。** 元のライブラリを実行して作った約 5 万件のケースで照合しています。
- **jaconv の 12 関数すべてに対応。** 関数名とオプションも同じです。
- **Rust と Python の両方から使えます。** Python では `import jaconv_rs as jaconv` と書き換えるだけで
  置き換えられます。
- **速い:** Python から使った場合、ベンチマークの入力で jaconv の 2〜10 倍速く動きます。
  [ベンチマーク](#ベンチマーク)を参照してください。

## インストール

Rust（1.85 以上）:

```sh
cargo add jaconv-rs
```

Python（3.11 以上。Linux・macOS・Windows 向けの abi3 wheel を配布）:

```sh
pip install jaconv-rs
```

## 使い方

### Rust

クレート名は `jaconv-rs` で、ライブラリは `jaconv` という名前で読み込みます。

```rust
use jaconv::{NormalizeMode, Width};

assert_eq!(jaconv::hira2kata("ともえまみ", ""), "トモエマミ");
assert_eq!(jaconv::hira2kata("ともえまみ", "み"), "トモエマみ"); // ignore の文字は変換しない
assert_eq!(jaconv::h2z("ﾃｨﾛﾌｨﾅｰﾚ", "", Width::default()), "ティロフィナーレ");
assert_eq!(
    jaconv::z2h("ＡＢＣ１２３アイウ", "", Width { kana: true, ascii: true, digit: true }),
    "ABC123ｱｲｳ"
);
assert_eq!(jaconv::normalize("ﾃｨﾛ･フィナ〜レ", NormalizeMode::Nfkc), "ティロ・フィナーレ");
assert_eq!(jaconv::kana2alphabet("まみさん"), "mamisan");
assert_eq!(jaconv::alphabet2kana("mamisan"), "まみさん");
assert_eq!(jaconv::hiragana2julius("てんき"), "t e N k i");
```

`Width::default()` は jaconv の既定値（`kana=True, ascii=False, digit=False`）と同じです。
別名の `han2zen`・`hankaku2zenkaku`・`zen2han`・`zenkaku2hankaku` も使えます。

### Python

API は jaconv 0.5.0 と同じです（関数名、引数名、キーワード引数、既定値、別名）。

```python
import jaconv_rs as jaconv

jaconv.hira2kata("ともえまみ")                          # 'トモエマミ'
jaconv.hira2kata("ともえまみ", ignore="み")             # 'トモエマみ'
jaconv.h2z("ﾃｨﾛﾌｨﾅｰﾚ")                                 # 'ティロフィナーレ'
jaconv.z2h("ＡＢＣ１２３アイウ", ascii=True, digit=True)  # 'ABC123ｱｲｳ'
jaconv.normalize("ﾃｨﾛ･フィナ〜レ", "NFKC")              # 'ティロ・フィナーレ'
jaconv.kana2alphabet("まみさん")                        # 'mamisan'
jaconv.alphabet2kana("mamisan")                        # 'まみさん'
jaconv.hiragana2julius("てんき")                        # 't e N k i'
```

### 関数一覧

| 関数 | 変換内容 |
|---|---|
| `hira2kata` | ひらがな → 全角カタカナ |
| `hira2hkata` | ひらがな → 半角カタカナ |
| `kata2hira` | 全角カタカナ → ひらがな |
| `enlarge_smallkana` | 小書きのかな → 通常の大きさ（ゃ → や、ッ → ツ） |
| `h2z` / `z2h` | 半角 ⇄ 全角（かな・英字・数字をフラグで選択） |
| `normalize` | ダッシュ・引用符・波ダッシュを置き換えたあと、Unicode の NFC / NFD / NFKC / NFKD で正規化 |
| `kana2alphabet` / `kata2alphabet` | ひらがな / カタカナ → ローマ字 |
| `alphabet2kana` / `alphabet2kata` | ローマ字 → ひらがな / カタカナ |
| `hiragana2julius` | ひらがな → Julius の音素表記 |

## 対応バージョン

- Rust 1.85 以上（`Cargo.toml` の `rust-version`。CI でビルドを確認）
- Python 3.11 以上（abi3 wheel。CI で Linux・macOS・Windows × Python 3.11 と最新版をテスト）

## jaconv との違い

出力は同じですが、次の点は意図的に変えています。

- **`ignore` に変換表にない文字を渡した場合:** その文字は無視します。jaconv では `KeyError` に
  なります（例: `jaconv.hira2kata("あ", ignore="ン")`）。本家に
  [jaconv#54](https://github.com/ikegami-yukino/jaconv/issues/54) として報告済みです。
- **Python のみ、`text` に str 以外を渡した場合:** `TypeError` になります（jaconv は `AttributeError`）。
- **Python のみ、孤立したサロゲート（`"\ud800"` など）を含む文字列:** `UnicodeEncodeError` に
  なります。Rust の文字列は正しい UTF-8 でなければならないためです。jaconv はそのまま通します。

Node.js バインディング（[`bindings/node`](bindings/node)、npm には未公開）は、オプションの渡し方と
エラーの種類も異なります。[バインディングの README](bindings/node/README.md#differences-from-jaconv)
（英語）を参照してください。

## jaconv と出力が一致することの確認方法

- **期待値:** `tools/gen_fixtures.py` が jaconv 0.5.0 を実行し、期待される出力を
  `tests/fixtures/*.json` に書き出します。対象は 49,424 件で、本家のテストケース、全変換表の全文字、
  シード固定のランダムな文字列、移植中に見つけた端のケースを含みます。
- **Rust:** `tests/parity.rs` が、コアクレートの出力を全ケースと照合します。jaconv が `KeyError` に
  なるケースは対象外です（上記参照）。
- **Python:** `bindings/python/tests` が、同じケースでバインディングを照合し、API の互換性
  （シグネチャ、別名、警告）も確かめます。本家の `test_jaconv.py` も、`import jaconv` を
  `import jaconv_rs as jaconv` に置き換えて実行します。
- **Node.js:** `bindings/node/tests` が、同じケースで Node.js バインディングを照合し、API・エラー・
  TypeScript の型も確かめます。
- **CI:** 以上のすべてを、push と pull request のたびに実行します。

## ベンチマーク

Python から jaconv 0.5.0 と jaconv_rs を比べた結果です（Apple M3、CPython 3.15）。

- **ほとんどの関数:** 20 文字・1 KB・1 MB の入力で、jaconv_rs は 2.0〜9.9 倍速く動きます。
- **`kana2alphabet` / `kata2alphabet`:** 20 文字と 1 KB の入力で 7〜17 倍、1 MB の入力では 5,000 倍以上
  速く動きます。jaconv の `っ` の処理には、入力の長さの 2 乗に比例する時間がかかるためです
  （[jaconv#55](https://github.com/ikegami-yukino/jaconv/issues/55)）。

詳しい表、計測環境、再現手順は [bench/RESULTS.md](bench/RESULTS.md) に、高速化の記録は
[bench/OPTIMIZE.md](bench/OPTIMIZE.md) にあります（どちらも英語）。

## リリースの手順

`vX.Y.Z` のタグを push すると、`.github/workflows/release.yml` が公開します。

1. `Cargo.toml` と `bindings/python/Cargo.toml` のバージョンを同じ値にし、`CHANGELOG.md` の
   `Unreleased` の内容を新しいバージョンの見出しの下に移します。
2. `main` にマージしたら、そのコミットにタグを付けて push します:
   `git tag -a vX.Y.Z -m vX.Y.Z && git push origin vX.Y.Z`
3. ワークフローが wheel と sdist をビルドして PyPI に公開し（environment `pypi`）、それが成功したら
   crates.io にクレートを公開します（environment `crates-io`）。どちらも Trusted Publishing なので、
   API トークンは保存していません。それぞれの公開ジョブは、最初にタグとパッケージのバージョンが
   一致することを確かめます。

## 関連プロジェクト

panther-king さんの [kelp](https://github.com/panther-king/kelp) は、2017 年から jaconv を Rust に
移植しているプロジェクトで、これらの変換を Rust で使える最初の選択肢でした。0.6.0 時点で
`hira2kata`・`hira2hkata`・`kata2hira`・`h2z`・`z2h` を提供しています。

jaconv-rs は、それとは別の範囲を扱います。
- `normalize`、ローマ字変換、`hiragana2julius` を含む jaconv の 12 関数すべてに対応しています。
- 出力を jaconv 本体と照合しています。
- Python バインディングを同梱しています。

## ライセンス

MIT です。[LICENSE](LICENSE) を参照してください。

jaconv-rs は、Yukino Ikegami さんの [jaconv](https://github.com/ikegami-yukino/jaconv)（MIT）の移植です。
`src/tables.rs` の変換表は jaconv の変換表から生成しています。jaconv の作者とコントリビューターの
皆さんに感謝します。

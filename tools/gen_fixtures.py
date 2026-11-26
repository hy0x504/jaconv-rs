"""Generate golden test fixtures by running upstream jaconv.

Usage: python3 -I tools/gen_fixtures.py /path/to/jaconv tests/fixtures

Writes one JSON file per function: [{"input": ..., "args": {...}, "expected": ...}]
The Rust port must reproduce `expected` exactly. Inputs are: upstream test
cases, every char of every table, and seeded random strings mixing kana,
ASCII, digits, symbols and kanji (to exercise replace-order quirks).
"""
import json
import os
import random
import sys

sys.path.insert(0, sys.argv[1])
import jaconv  # noqa: E402
from jaconv import conv_table as t  # noqa: E402

OUT = sys.argv[2]
rng = random.Random(20261126)

ALL_TABLE_CHARS = sorted({chr(k) for n in dir(t) if n.isupper()
                          for tb in [getattr(t, n)] if isinstance(tb, dict)
                          for k in tb})
HIRA = [chr(c) for c in range(0x3041, 0x3097)] + list("ーゝゞ・「」。、っ")
KATA = [chr(c) for c in range(0x30A1, 0x30FB)] + list("ー")
HALF = [chr(c) for c in range(0xFF61, 0xFFA0)]
ASCII = [chr(c) for c in range(0x20, 0x7F)]
FULLW = [chr(c) for c in range(0xFF01, 0xFF5F)] + ["　"]
MISC = list("巴霞関一月〜～’”“―‐˗֊‑‒–⁃⁻₋−﹣－—━─゛ヵヶ")
ROMA = list("abcdefghijklmnopqrstuvwxyz") + ["'", "-", " "]
ROMA_CHUNKS = ["ka", "shi", "tsu", "chi", "nn", "n'", "kk", "tch", "xtsu",
               "ltu", "kya", "fa", "va", "wi", "oh", "m", "h", "dhi", "thi"]


def rand_str(pools, n_min=1, n_max=12):
    pool = [c for p in pools for c in p]
    return "".join(rng.choice(pool) for _ in range(rng.randint(n_min, n_max)))


def rand_roma():
    return "".join(rng.choice(ROMA_CHUNKS + ROMA) for _ in range(rng.randint(1, 8)))


def cases(fn, inputs, arg_sets=({},)):
    out = []
    seen = set()
    for args in arg_sets:
        for s in inputs:
            key = (s, json.dumps(args, sort_keys=True))
            if key in seen:
                continue
            seen.add(key)
            try:
                out.append({"input": s, "args": args, "expected": fn(s, **args)})
            except Exception as e:  # upstream bug: ignore char not in table -> KeyError
                out.append({"input": s, "args": args, "expected": None,
                            "error": type(e).__name__})
    return out


def write(name, data):
    with open(os.path.join(OUT, f"{name}.json"), "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=0)
    print(f"{name}: {len(data)} cases")


mixed = [rand_str([HIRA, KATA, HALF, ASCII, FULLW, MISC]) for _ in range(400)]
kana_mixed = [rand_str([HIRA, KATA, MISC]) for _ in range(300)]
IGN = [{}, {"ignore": "ど"}, {"ignore": "み"}, {"ignore": "ンっ"}, {"ignore": "ｨィ"}]

# Edge cases found while porting (fixed lists, no rng, so the random inputs above
# stay the same).
# Python str.lower(): final-sigma rule, multi-char lowercase (İ), final-h length check.
SIGMA = ["Σ", "ΣΣ", "ΑΣ", "ΣΑ", "ΑΣ Β", "ΑΣa", "aΣ", "KAΣ", "ΣH", "ΟΔΟΣ",
         "ΟΔΟΣ ΟΔΟΣ", "ΑΣ.", "Σ.", "İ", "İh", "h", "H", "Ah"]
# hiragana2julius long vowels: each vowel repeated 2..6 times, alone and after a consonant.
LONG_VOWELS = [v * n for v in "あいうえお" for n in range(2, 7)] \
    + ["か" + v * n for v in "あいうえお" for n in range(2, 7)]
# hiragana2julius: str.strip() also removes U+001C..U+001F; other whitespace;
# ':+' is a literal replace; おう -> o:.
STRIP_BASE = ["あ", "てんき", "ああああ", "あ ああ"]
STRIP_CTRL = [c + s for c in "\x1c\x1d\x1e\x1f" for s in STRIP_BASE] \
    + [s + c for c in "\x1c\x1d\x1e\x1f" for s in STRIP_BASE] \
    + ["\x1cあ\x1f", "\x1f\x1c あ \x1c\x1f", "\u3000か\x85", " \tあ\n"]
JULIUS_MISC = ["あ ああ", "おうおう", "ー:", "あー-ー", "あ:+", "ー〜−-"]
# kana2alphabet: っ copies the following char, even a non-consonant.
SOKUON = ["っ", "っっ", "あっ", "っあ", "っー", "あっー", "あっ!", "っ!", "あっっか"]

# simple per-char tables (+ ignore)
for name, extra in [
    ("hira2kata", ["ともえまみ", "まどまぎ"]),
    ("hira2hkata", ["ともえまみ"]),
    ("kata2hira", ["巴マミ", "マミサン"]),
    ("enlarge_smallkana", ["キュゥべえ", "きょういっぱい", "霞ヶ関", "一ヵ月", "チューリップ"]),
]:
    fn = getattr(jaconv, name)
    inputs = extra + ALL_TABLE_CHARS + mixed[:200] + kana_mixed[:200]
    write(name, cases(fn, inputs, IGN + [{"ignore": "ょっ"}]))

# h2z / z2h: all 8 flag combos x ignore
FLAGS = [{"kana": k, "ascii": a, "digit": d}
         for k in (True, False) for a in (True, False) for d in (True, False)]
FLAGS_IGN = FLAGS + [dict(f, ignore="ｨィＡa1") for f in FLAGS]
for name, extra in [("h2z", ["ﾃｨﾛﾌｨﾅｰﾚ", "abcd", "1234", "ｶﾞｷﾞｳﾞﾊﾟ"]),
                    ("z2h", ["ティロフィナーレ", "ＡＢＣＤ", "１２３４"])]:
    fn = getattr(jaconv, name)
    data = cases(fn, extra + ALL_TABLE_CHARS + mixed, FLAGS_IGN)
    if name == "h2z":
        # Dakuten pairs are merged before `ignore` is applied.
        data += cases(fn, ["ｶﾞ", "ｶﾞｷﾞ", "ﾊﾟﾊ", "ｳﾞ"],
                      [{"ignore": "ｶ"}, {"ignore": "ﾞ"}, {"ignore": "ﾊ"}, {"ignore": "ｳ"}])
    write(name, data)

write("normalize", cases(
    jaconv.normalize,
    ["ﾃｨﾛ･フィナ〜レ"] + MISC + mixed,
    [{"mode": m} for m in ("NFC", "NFD", "NFKC", "NFKD")]))

write("kana2alphabet", cases(jaconv.kana2alphabet,
      ["まみさん", "はっとり", "はっ", "っって", "ゔぃーた", "ゅい", "りゅう"]
      + HIRA + [rand_str([HIRA]) for _ in range(500)] + SOKUON))
write("kata2alphabet", cases(jaconv.kata2alphabet,
      ["マミサン", "ドッグ ドグー", "ボッチ"] + KATA + [rand_str([KATA]) for _ in range(300)]))
roma = ["mamisan", "doggu doguu", "botchi", "fainarufantaji-", "itoh", "ohtaku",
        "namba", "siba", "shiba", "hannei", "Itoh", "KONNICHIWA"] \
    + [rand_roma() for _ in range(800)]
write("alphabet2kana", cases(jaconv.alphabet2kana, roma + SIGMA))
write("alphabet2kata", cases(jaconv.alphabet2kata, roma[:400] + SIGMA))
write("hiragana2julius", cases(jaconv.hiragana2julius,
      ["てんき", "やったー", "かわいいいいい", "やろうぜ", "てんきすごくいいいいいい", "う゛ぁ"]
      + HIRA + [rand_str([HIRA, ["ー", "〜", "-", "う゛"]]) for _ in range(500)]
      + LONG_VOWELS + STRIP_CTRL + JULIUS_MISC))

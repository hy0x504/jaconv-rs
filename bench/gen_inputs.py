"""Generate benchmark inputs (seeded, synthetic; no copyrighted text).

Usage: python3 -I bench/gen_inputs.py [OUT_DIR]   (default: target/bench-inputs)

Writes OUT_DIR/<function>-<size>.txt (UTF-8) for the 12 functions and three sizes:
  short  = 20 characters
  medium = at most 1,024 bytes of UTF-8 (filled up to the last unit that fits)
  long   = at most 1,048,576 bytes of UTF-8

Each input is built from units (characters or short syllables) that the function
actually converts, mixed with some characters it leaves alone (ASCII, kanji,
punctuation), so the benchmark exercises both paths. Both bench/python/bench.py
and the criterion benchmark (benches/convert.rs) read these files.
"""

import os
import random
import sys

SIZES = {"short": None, "medium": 1024, "long": 1024 * 1024}
SHORT_CHARS = 20
SEED = 20261129

HIRA = [chr(c) for c in range(0x3041, 0x3097)]
KATA = [chr(c) for c in range(0x30A1, 0x30F7)]
HALF_KANA = [chr(c) for c in range(0xFF66, 0xFF9E)]  # ｦ..ﾝ
HALF_VOICED = list("ｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾊﾋﾌﾍﾎｳ")
HALF_SEMI = list("ﾊﾋﾌﾍﾎ")
FULL_ASCII = [chr(c) for c in range(0xFF01, 0xFF5F)]
ASCII = list("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,.!?")
KANJI = list("日本語変換文字列漢字東京大阪今日明日天気")
PUNCT = list("、。「」・ ")
SMALL = list("ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ")
DASHES = list("〜～’”“―‐˗֊‑‒–⁃⁻₋−﹣－—━─")

# Syllables for the romaji functions (hiragana), including youon.
SYLL = list("あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん"
            "がぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ") + [
    "きゃ", "きゅ", "きょ", "しゃ", "しゅ", "しょ", "ちゃ", "ちゅ", "ちょ", "にゃ", "にょ",
    "ひゃ", "みゃ", "りゃ", "りゅ", "りょ", "ぎゃ", "じゃ", "じゅ", "じょ", "びゃ", "ぴゃ",
    "ふぁ", "ふぃ", "ふぇ", "ふぉ", "ゔぁ", "ゔ"]
# Consonant-initial syllables that can follow っ.
SOKUON_NEXT = list("かきくけこさしすせそたちつてとぱぴぷぺぽがぎぐげご")
ROMA = ["a", "i", "u", "e", "o", "ka", "ki", "ku", "ke", "ko", "sa", "shi", "su", "se", "so",
        "ta", "chi", "tsu", "te", "to", "na", "ni", "nu", "ne", "no", "ha", "hi", "fu", "he",
        "ho", "ma", "mi", "mu", "me", "mo", "ya", "yu", "yo", "ra", "ri", "ru", "re", "ro",
        "wa", "wo", "n", "nn", "n'", "ga", "gi", "gu", "ge", "go", "za", "ji", "zu", "ze", "zo",
        "da", "de", "do", "ba", "bi", "bu", "be", "bo", "pa", "pi", "pu", "pe", "po", "kya",
        "kyu", "kyo", "sha", "shu", "sho", "cha", "chu", "cho", "nya", "hya", "mya", "rya",
        "ryu", "ryo", "ja", "ju", "jo", "fa", "fi", "fe", "fo", "va", "tch", "kk", "pp", "ss",
        "tt", "xtsu", "la", "xa", "-"]


def hira_to_kata(s):
    return "".join(chr(ord(c) + 0x60) if 0x3041 <= ord(c) <= 0x3096 else c for c in s)


def mix(rng, main, other, other_ratio=0.15):
    return lambda: rng.choice(other) if rng.random() < other_ratio else rng.choice(main)


def make_unit_fns(rng):
    other = ASCII + KANJI + PUNCT

    def half_kana():
        r = rng.random()
        if r < 0.15:
            return rng.choice(ASCII)
        if r < 0.30:
            return rng.choice(HALF_VOICED) + "ﾞ"
        if r < 0.35:
            return rng.choice(HALF_SEMI) + "ﾟ"
        return rng.choice(HALF_KANA)

    def normalize_unit():
        return rng.choice(HALF_KANA + FULL_ASCII + DASHES + HIRA + KANJI + ASCII)

    def kana_syllable():
        r = rng.random()
        if r < 0.04:
            return "っ" + rng.choice(SOKUON_NEXT)
        if r < 0.06:
            return "ー"
        if r < 0.10:
            return " "
        return rng.choice(SYLL)

    def roma_unit():
        return " " if rng.random() < 0.08 else rng.choice(ROMA)

    def julius_unit():
        r = rng.random()
        if r < 0.04:
            return "っ" + rng.choice(SOKUON_NEXT)
        if r < 0.10:
            v = rng.choice("あいうえお")
            return rng.choice(SYLL) + v * rng.randint(1, 3)  # long vowels
        if r < 0.13:
            return "ー"
        return rng.choice(SYLL)

    return {
        "hira2kata": mix(rng, HIRA + ["ー"], other),
        "hira2hkata": mix(rng, HIRA + ["ー"], other),
        "kata2hira": mix(rng, KATA + ["ー"], other),
        "enlarge_smallkana": lambda: rng.choice(SMALL) if rng.random() < 0.3 else rng.choice(HIRA + KATA + other),
        "h2z": half_kana,
        "z2h": mix(rng, KATA + ["ー"], other),
        "normalize": normalize_unit,
        "kana2alphabet": kana_syllable,
        "kata2alphabet": lambda: hira_to_kata(kana_syllable()),
        "alphabet2kana": roma_unit,
        "alphabet2kata": roma_unit,
        "hiragana2julius": julius_unit,
    }


FUNCTIONS = list(make_unit_fns(random.Random(0)))


def generate(fn_name, size):
    rng = random.Random(f"{SEED}-{fn_name}-{size}")
    unit = make_unit_fns(rng)[fn_name]
    if size == "short":
        s = ""
        while len(s) < SHORT_CHARS:
            s += unit()
        return s[:SHORT_CHARS]
    limit = SIZES[size]
    parts, nbytes = [], 0
    while True:
        u = unit()
        b = len(u.encode("utf-8"))
        if nbytes + b > limit:
            break
        parts.append(u)
        nbytes += b
    return "".join(parts)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join("target", "bench-inputs")
    os.makedirs(out, exist_ok=True)
    for fn_name in FUNCTIONS:
        for size in SIZES:
            s = generate(fn_name, size)
            with open(os.path.join(out, f"{fn_name}-{size}.txt"), "w", encoding="utf-8", newline="") as f:
                f.write(s)
    print(f"wrote {len(FUNCTIONS) * len(SIZES)} inputs to {out}")


if __name__ == "__main__":
    main()

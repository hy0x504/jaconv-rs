//! jaconv-rs: Rust port of the Python library `jaconv`
//! (https://github.com/ikegami-yukino/jaconv, MIT).
//!
//! Goal: byte-for-byte identical output to jaconv 0.5.0, verified by
//! `tests/parity.rs` against fixtures generated from the Python original.
//!
//! Intentional difference from upstream: a character in `ignore` that is not
//! in the conversion table is simply skipped (upstream raises KeyError).

mod tables;

use tables::*;

// ---------------------------------------------------------------------------
// Shared helper
// ---------------------------------------------------------------------------

/// Equivalent of Python's `str.translate(table)`, leaving chars in `ignore` unchanged.
///
/// `table` is sorted by char and looked up with a binary search.
fn translate(text: &str, ignore: &str, table: &[(char, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        // Linear scan; `ignore` is expected to be short.
        if ignore.contains(c) {
            out.push(c);
            continue;
        }
        match table.binary_search_by_key(&c, |&(k, _)| k) {
            Ok(i) => out.push_str(table[i].1),
            Err(_) => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Hiragana -> full-width Katakana.
pub fn hira2kata(text: &str, ignore: &str) -> String {
    translate(text, ignore, H2K_TABLE)
}

/// Hiragana -> half-width Katakana.
pub fn hira2hkata(text: &str, ignore: &str) -> String {
    translate(text, ignore, H2HK_TABLE)
}

/// Full-width Katakana -> Hiragana.
pub fn kata2hira(text: &str, ignore: &str) -> String {
    translate(text, ignore, K2H_TABLE)
}

/// Small kana -> normal size (ゃ -> や, ッ -> ツ, ヶ -> ケ).
pub fn enlarge_smallkana(text: &str, ignore: &str) -> String {
    translate(text, ignore, SMALL_KANA2NORMAL_KANA)
}

/// Which character classes `h2z` / `z2h` convert.
/// Python default: kana=True, ascii=False, digit=False.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Width {
    pub kana: bool,
    pub ascii: bool,
    pub digit: bool,
}

impl Default for Width {
    fn default() -> Self {
        Width { kana: true, ascii: false, digit: false }
    }
}

/// Half-width -> full-width.
///
/// When `kana` is set, dakuten/handakuten pairs are merged first (ｶﾞ -> ガ, ﾊﾟ -> パ, ｳﾞ -> ヴ).
/// The conversion table is chosen from the `kana` / `ascii` / `digit` flags.
pub fn h2z(text: &str, ignore: &str, opts: Width) -> String {
    let table: &[(char, &str)] = match (opts.ascii, opts.digit, opts.kana) {
        (true, true, true) => H2Z_ALL,
        (true, true, false) => H2Z_AD,
        (true, false, true) => H2Z_AK,
        (true, false, false) => H2Z_A,
        (false, true, true) => H2Z_DK,
        (false, true, false) => H2Z_D,
        (false, false, true) => H2Z_K,
        (false, false, false) => &[],
    };
    if opts.kana {
        // Dakuten pairs are merged before `ignore` is consulted, as upstream does.
        translate(&replace_all(text, HANKAKU_DAKUTEN), ignore, table)
    } else {
        translate(text, ignore, table)
    }
}

/// Upstream `h2z._conv_dakuten`, in the same order.
const HANKAKU_DAKUTEN: &[(&str, &str)] = &[
    ("ｶﾞ", "ガ"), ("ｷﾞ", "ギ"), ("ｸﾞ", "グ"), ("ｹﾞ", "ゲ"), ("ｺﾞ", "ゴ"),
    ("ｻﾞ", "ザ"), ("ｼﾞ", "ジ"), ("ｽﾞ", "ズ"), ("ｾﾞ", "ゼ"), ("ｿﾞ", "ゾ"),
    ("ﾀﾞ", "ダ"), ("ﾁﾞ", "ヂ"), ("ﾂﾞ", "ヅ"), ("ﾃﾞ", "デ"), ("ﾄﾞ", "ド"),
    ("ﾊﾞ", "バ"), ("ﾋﾞ", "ビ"), ("ﾌﾞ", "ブ"), ("ﾍﾞ", "ベ"), ("ﾎﾞ", "ボ"),
    ("ﾊﾟ", "パ"), ("ﾋﾟ", "ピ"), ("ﾌﾟ", "プ"), ("ﾍﾟ", "ペ"), ("ﾎﾟ", "ポ"),
    ("ｳﾞ", "ヴ"),
];

/// Applies `str.replace(from, to)` for each pair, in order (an ordered replace chain).
fn replace_all(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut s = text.to_owned();
    for &(from, to) in pairs {
        if s.contains(from) {
            s = s.replace(from, to);
        }
    }
    s
}

/// Full-width -> half-width.
///
/// The conversion table is chosen from the `kana` / `ascii` / `digit` flags.
pub fn z2h(text: &str, ignore: &str, opts: Width) -> String {
    let table: &[(char, &str)] = match (opts.ascii, opts.digit, opts.kana) {
        (true, true, true) => Z2H_ALL,
        (true, true, false) => Z2H_AD,
        (true, false, true) => Z2H_AK,
        (true, false, false) => Z2H_A,
        (false, true, true) => Z2H_DK,
        (false, true, false) => Z2H_D,
        (false, false, true) => Z2H_K,
        (false, false, false) => &[],
    };
    translate(text, ignore, table)
}

/// Unicode normalization form for [`normalize`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalizeMode {
    Nfc,
    Nfd,
    Nfkc,
    Nfkd,
}

/// Replace wave dashes / hyphens / quotes, then apply Unicode normalization `mode`.
pub fn normalize(text: &str, mode: NormalizeMode) -> String {
    use unicode_normalization::UnicodeNormalization;
    let text = replace_all(text, NORMALIZE_REPLACE);
    match mode {
        NormalizeMode::Nfc => text.nfc().collect(),
        NormalizeMode::Nfd => text.nfd().collect(),
        NormalizeMode::Nfkc => text.nfkc().collect(),
        NormalizeMode::Nfkd => text.nfkd().collect(),
    }
}

/// Upstream `normalize` replace chain, in the same order (including its no-op
/// repeats: U+2010 appears twice, and U+2015 is already '-' when its 'ー' rule runs).
const NORMALIZE_REPLACE: &[(&str, &str)] = &[
    ("\u{301C}", "\u{30FC}"), // 〜 -> ー
    ("\u{FF5E}", "\u{30FC}"), // ～ -> ー
    ("\u{2019}", "'"),        // ’ -> '
    ("\u{201D}", "\""),       // ” -> "
    ("\u{201C}", "\""),       // “ -> "
    ("\u{2015}", "-"),        // ― -> -
    ("\u{2010}", "-"),        // ‐ -> -
    ("\u{02D7}", "-"),        // ˗ -> -
    ("\u{058A}", "-"),        // ֊ -> -
    ("\u{2010}", "-"),        // ‐ -> -
    ("\u{2011}", "-"),        // ‑ -> -
    ("\u{2012}", "-"),        // ‒ -> -
    ("\u{2013}", "-"),        // – -> -
    ("\u{2043}", "-"),        // ⁃ -> -
    ("\u{207B}", "-"),        // ⁻ -> -
    ("\u{208B}", "-"),        // ₋ -> -
    ("\u{2212}", "-"),        // − -> -
    ("\u{FE63}", "\u{30FC}"), // ﹣ -> ー
    ("\u{FF0D}", "\u{30FC}"), // － -> ー
    ("\u{2014}", "\u{30FC}"), // — -> ー
    ("\u{2015}", "\u{30FC}"), // ― -> ー
    ("\u{2501}", "\u{30FC}"), // ━ -> ー
    ("\u{2500}", "\u{30FC}"), // ─ -> ー
];

/// Hiragana -> roman-input alphabet ("まみさん" -> "mamisan").
///
/// Applies upstream's ordered replacement chain, then handles っ: it is replaced by the
/// character that follows it, or becomes "xtsu" at the start, at the end, or before another っ.
pub fn kana2alphabet(text: &str) -> String {
    let mut text = translate(&replace_all(text, KANA2ALPHABET_REPLACE), "", KANA2HEP);
    // Resolve っ one at a time, always the first remaining one, as upstream does.
    while let Some(pos) = text.find('っ') {
        let after = pos + 'っ'.len_utf8();
        match text[after..].chars().next() {
            // Last char: upstream returns immediately.
            None => {
                text.replace_range(pos.., "xtsu");
                return text;
            }
            Some(_) if pos == 0 => text.replace_range(pos..after, "xtsu"),
            Some('っ') => text.replace_range(pos..after, "xtsu"),
            Some(next) => text.replace_range(pos..after, next.encode_utf8(&mut [0; 4])),
        }
    }
    text
}

/// Upstream `kana2alphabet` replace chain, in the same order
/// (extracted from jaconv 0.5.0 `jaconv.py`).
const KANA2ALPHABET_REPLACE: &[(&str, &str)] = &[
    ("きゃ", "kya"),
    ("きゅ", "kyu"),
    ("きょ", "kyo"),
    ("ぎゃ", "gya"),
    ("ぎゅ", "gyu"),
    ("ぎょ", "gyo"),
    ("しゃ", "sha"),
    ("しゅ", "shu"),
    ("しょ", "sho"),
    ("じゃ", "ja"),
    ("じゅ", "ju"),
    ("じょ", "jo"),
    ("ちゃ", "cha"),
    ("ちゅ", "chu"),
    ("ちょ", "cho"),
    ("にゃ", "nya"),
    ("にゅ", "nyu"),
    ("にょ", "nyo"),
    ("ひゃ", "hya"),
    ("ひゅ", "hyu"),
    ("ひょ", "hyo"),
    ("ふぁ", "fa"),
    ("ふぃ", "fi"),
    ("ふぇ", "fe"),
    ("ふぉ", "fo"),
    ("みゃ", "mya"),
    ("みゅ", "myu"),
    ("みょ", "myo"),
    ("りゃ", "rya"),
    ("りゅ", "ryu"),
    ("りょ", "ryo"),
    ("びゃ", "bya"),
    ("びゅ", "byu"),
    ("びょ", "byo"),
    ("ぴゃ", "pya"),
    ("ぴゅ", "pyu"),
    ("ぴょ", "pyo"),
    ("が", "ga"),
    ("ぎ", "gi"),
    ("ぐ", "gu"),
    ("げ", "ge"),
    ("ご", "go"),
    ("ざ", "za"),
    ("じ", "ji"),
    ("ず", "zu"),
    ("ぜ", "ze"),
    ("ぞ", "zo"),
    ("だ", "da"),
    ("ぢ", "ji"),
    ("づ", "zu"),
    ("で", "de"),
    ("ど", "do"),
    ("ば", "ba"),
    ("び", "bi"),
    ("ぶ", "bu"),
    ("べ", "be"),
    ("ぼ", "bo"),
    ("ぱ", "pa"),
    ("ぴ", "pi"),
    ("ぷ", "pu"),
    ("ぺ", "pe"),
    ("ぽ", "po"),
    ("か", "ka"),
    ("き", "ki"),
    ("く", "ku"),
    ("け", "ke"),
    ("こ", "ko"),
    ("さ", "sa"),
    ("し", "shi"),
    ("す", "su"),
    ("せ", "se"),
    ("そ", "so"),
    ("た", "ta"),
    ("ち", "chi"),
    ("つ", "tsu"),
    ("て", "te"),
    ("と", "to"),
    ("な", "na"),
    ("に", "ni"),
    ("ぬ", "nu"),
    ("ね", "ne"),
    ("の", "no"),
    ("は", "ha"),
    ("ひ", "hi"),
    ("ふ", "fu"),
    ("へ", "he"),
    ("ほ", "ho"),
    ("ま", "ma"),
    ("み", "mi"),
    ("む", "mu"),
    ("め", "me"),
    ("も", "mo"),
    ("ら", "ra"),
    ("り", "ri"),
    ("る", "ru"),
    ("れ", "re"),
    ("ろ", "ro"),
    ("や", "ya"),
    ("ゆ", "yu"),
    ("よ", "yo"),
    ("わ", "wa"),
    ("ゐ", "wi"),
    ("を", "wo"),
    ("ゑ", "we"),
    ("ゔぁ", "va"),
    ("ゔぃ", "vi"),
    ("ゔぅ", "vuu"),
    ("ゔぇ", "ve"),
    ("ゔぉ", "vo"),
    ("ゃ", "ya"),
    ("ゅ", "yu"),
    ("ょ", "yo"),
    ("ぁ", "a"),
    ("ぃ", "i"),
    ("ぅ", "u"),
    ("ぇ", "e"),
    ("ぉ", "o"),
    ("ゎ", "wa"),
    ("ゔ", "vu"),
    ("ヵ", "ka"),
];

/// Katakana -> alphabet = kana2alphabet(kata2hira(text)).
pub fn kata2alphabet(text: &str) -> String {
    kana2alphabet(&kata2hira(text, ""))
}

/// Roman-input alphabet -> Hiragana ("mamisan" -> "まみさん").
///
/// Input is lowercased first; a trailing 'h' becomes う (if the input has two or more chars),
/// and leftover consonants become っ.
pub fn alphabet2kana(text: &str) -> String {
    todo!()
}

/// Alphabet -> Katakana = hira2kata(alphabet2kana(text)).
pub fn alphabet2kata(text: &str) -> String {
    todo!()
}

/// Hiragana -> Julius phoneme notation ("てんき" -> "t e N k i").
///
/// Runs of the same vowel (`( a){2,}`) collapse into a long vowel (" a:").
pub fn hiragana2julius(text: &str) -> String {
    todo!()
}

// Python-compatible aliases.
pub use h2z as han2zen;
pub use h2z as hankaku2zenkaku;
pub use z2h as zen2han;
pub use z2h as zenkaku2hankaku;

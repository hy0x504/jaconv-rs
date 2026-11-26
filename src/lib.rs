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
    // `str::to_lowercase` matches Python `str.lower()`: full case mapping plus the
    // final-sigma rule ("ΑΣ" -> "ας").
    let mut text = text.to_lowercase();
    // Upstream checks the length in code points.
    if text.ends_with('h') && text.chars().count() >= 2 {
        text.pop();
        text.push('う');
    }
    translate(&replace_all(&text, ALPHABET2KANA_REPLACE), "", HEP2KANA)
        .chars()
        .map(|c| if CONSONANTS.contains(c) { 'っ' } else { c })
        .collect()
}

/// Upstream `consonants`.
const CONSONANTS: &str = "sdfghjklqwrtypzxcvbnm";

/// Upstream `alphabet2kana` replace chain, in the same order
/// (extracted from jaconv 0.5.0 `jaconv.py`).
const ALPHABET2KANA_REPLACE: &[(&str, &str)] = &[
    ("tch", "っch"),
    ("bb", "っb"),
    ("cc", "っc"),
    ("dd", "っd"),
    ("ff", "っf"),
    ("gg", "っg"),
    ("hh", "っh"),
    ("jj", "っj"),
    ("kk", "っk"),
    ("ll", "っl"),
    ("mm", "っm"),
    ("pp", "っp"),
    ("qq", "っq"),
    ("rr", "っr"),
    ("ss", "っs"),
    ("tt", "っt"),
    ("vv", "っv"),
    ("ww", "っw"),
    ("xx", "っx"),
    ("yy", "っy"),
    ("zz", "っz"),
    ("kya", "きゃ"),
    ("kyi", "きぃ"),
    ("kyu", "きゅ"),
    ("kye", "きぇ"),
    ("kyo", "きょ"),
    ("gya", "ぎゃ"),
    ("gyi", "ぎぃ"),
    ("gyu", "ぎゅ"),
    ("gye", "ぎぇ"),
    ("gyo", "ぎょ"),
    ("sha", "しゃ"),
    ("shi", "し"),
    ("shu", "しゅ"),
    ("she", "しぇ"),
    ("sho", "しょ"),
    ("sya", "しゃ"),
    ("syi", "しぃ"),
    ("syu", "しゅ"),
    ("sye", "しぇ"),
    ("syo", "しょ"),
    ("zya", "じゃ"),
    ("zyu", "じゅ"),
    ("zyo", "じょ"),
    ("zyi", "じぃ"),
    ("zye", "じぇ"),
    ("jya", "じゃ"),
    ("jyi", "じぃ"),
    ("jyu", "じゅ"),
    ("jye", "じぇ"),
    ("jyo", "じょ"),
    ("dya", "ぢゃ"),
    ("dyi", "ぢぃ"),
    ("dyu", "ぢゅ"),
    ("dye", "ぢぇ"),
    ("dyo", "ぢょ"),
    ("cha", "ちゃ"),
    ("chu", "ちゅ"),
    ("che", "ちぇ"),
    ("cho", "ちょ"),
    ("cya", "ちゃ"),
    ("cyi", "ちぃ"),
    ("cyu", "ちゅ"),
    ("cye", "ちぇ"),
    ("cyo", "ちょ"),
    ("tya", "ちゃ"),
    ("tyi", "ちぃ"),
    ("tyu", "ちゅ"),
    ("tye", "ちぇ"),
    ("tyo", "ちょ"),
    ("tsa", "つぁ"),
    ("tsi", "つぃ"),
    ("tse", "つぇ"),
    ("tso", "つぉ"),
    ("thi", "てぃ"),
    ("t'i", "てぃ"),
    ("tha", "てゃ"),
    ("thu", "てゅ"),
    ("t'yu", "てゅ"),
    ("the", "てぇ"),
    ("tho", "てょ"),
    ("dha", "でゃ"),
    ("dhi", "でぃ"),
    ("d'i", "でぃ"),
    ("dhu", "でゅ"),
    ("dhe", "でぇ"),
    ("dho", "でょ"),
    ("d'yu", "でゅ"),
    ("twa", "とぁ"),
    ("twi", "とぃ"),
    ("twu", "とぅ"),
    ("twe", "とぇ"),
    ("two", "とぉ"),
    ("t'u", "とぅ"),
    ("dwa", "どぁ"),
    ("dwi", "どぃ"),
    ("dwu", "どぅ"),
    ("dwe", "どぇ"),
    ("dwo", "どぉ"),
    ("d'u", "どぅ"),
    ("nya", "にゃ"),
    ("nyi", "にぃ"),
    ("nyu", "にゅ"),
    ("nye", "にぇ"),
    ("nyo", "にょ"),
    ("hya", "ひゃ"),
    ("hyi", "ひぃ"),
    ("hyu", "ひゅ"),
    ("hye", "ひぇ"),
    ("hyo", "ひょ"),
    ("hwa", "ふぁ"),
    ("hwi", "ふぃ"),
    ("hwe", "ふぇ"),
    ("hwo", "ふぉ"),
    ("hwyu", "ふゅ"),
    ("fya", "ふゃ"),
    ("fyu", "ふゅ"),
    ("fyo", "ふょ"),
    ("pha", "ふぁ"),
    ("phi", "ふぃ"),
    ("phu", "ふぅ"),
    ("phe", "ふぇ"),
    ("pho", "ふぉ"),
    ("mya", "みゃ"),
    ("myi", "みぃ"),
    ("myu", "みゅ"),
    ("mye", "みぇ"),
    ("myo", "みょ"),
    ("rya", "りゃ"),
    ("ryi", "りぃ"),
    ("ryu", "りゅ"),
    ("rye", "りぇ"),
    ("ryo", "りょ"),
    ("bya", "びゃ"),
    ("byi", "びぃ"),
    ("byu", "びゅ"),
    ("bye", "びぇ"),
    ("byo", "びょ"),
    ("pya", "ぴゃ"),
    ("pyi", "ぴぃ"),
    ("pyu", "ぴゅ"),
    ("pye", "ぴぇ"),
    ("pyo", "ぴょ"),
    ("vyi", "ゔぃ"),
    ("vyu", "ゔゅ"),
    ("vye", "ゔぇ"),
    ("vyo", "ゔょ"),
    ("wye", "ゑ"),
    ("kwa", "くぁ"),
    ("kwi", "くぃ"),
    ("kwu", "くぅ"),
    ("kwe", "くぇ"),
    ("kwo", "くぉ"),
    ("gwa", "ぐぁ"),
    ("gwi", "ぐぃ"),
    ("gwu", "ぐぅ"),
    ("gwe", "ぐぇ"),
    ("gwo", "ぐぉ"),
    ("swa", "すぁ"),
    ("swi", "すぃ"),
    ("swu", "すぅ"),
    ("swe", "すぇ"),
    ("swo", "すぉ"),
    ("zwa", "ずぁ"),
    ("zwi", "ずぃ"),
    ("zwu", "ずぅ"),
    ("zwe", "ずぇ"),
    ("zwo", "ずぉ"),
    ("vya", "ゔゃ"),
    ("xtu", "っ"),
    ("xtsu", "っ"),
    ("ltu", "っ"),
    ("ltsu", "っ"),
    ("xya", "ゃ"),
    ("lya", "ゃ"),
    ("xyu", "ゅ"),
    ("lyu", "ゅ"),
    ("xyo", "ょ"),
    ("lyo", "ょ"),
    ("wha", "うぁ"),
    ("whi", "うぃ"),
    ("whu", "う"),
    ("whe", "うぇ"),
    ("who", "うぉ"),
    ("xwa", "ゎ"),
    ("lwa", "ゎ"),
    ("lyi", "ぃ"),
    ("xyi", "ぃ"),
    ("lye", "ぇ"),
    ("xye", "ぇ"),
    ("xka", "ヵ"),
    ("lka", "ヵ"),
    ("xke", "ヶ"),
    ("lke", "ヶ"),
    ("tsu", "つ"),
    ("nn", "ん"),
    ("ja", "じゃ"),
    ("ji", "じ"),
    ("ju", "じゅ"),
    ("je", "じぇ"),
    ("jo", "じょ"),
    ("ga", "が"),
    ("gi", "ぎ"),
    ("gu", "ぐ"),
    ("ge", "げ"),
    ("go", "ご"),
    ("za", "ざ"),
    ("zi", "じ"),
    ("zu", "ず"),
    ("ze", "ぜ"),
    ("zo", "ぞ"),
    ("da", "だ"),
    ("di", "ぢ"),
    ("du", "づ"),
    ("de", "で"),
    ("do", "ど"),
    ("va", "ゔぁ"),
    ("vi", "ゔぃ"),
    ("vu", "ゔ"),
    ("ve", "ゔぇ"),
    ("vo", "ゔぉ"),
    ("ba", "ば"),
    ("bi", "び"),
    ("bu", "ぶ"),
    ("be", "べ"),
    ("bo", "ぼ"),
    ("pa", "ぱ"),
    ("pi", "ぴ"),
    ("pu", "ぷ"),
    ("pe", "ぺ"),
    ("po", "ぽ"),
    ("ka", "か"),
    ("ki", "き"),
    ("ku", "く"),
    ("ke", "け"),
    ("ko", "こ"),
    ("qa", "くぁ"),
    ("qi", "くぃ"),
    ("qu", "く"),
    ("qe", "くぇ"),
    ("qo", "くぉ"),
    ("ca", "か"),
    ("cu", "く"),
    ("co", "こ"),
    ("ci", "し"),
    ("ce", "せ"),
    ("sa", "さ"),
    ("si", "し"),
    ("su", "す"),
    ("se", "せ"),
    ("so", "そ"),
    ("ta", "た"),
    ("chi", "ち"),
    ("ti", "ち"),
    ("tu", "つ"),
    ("te", "て"),
    ("to", "と"),
    ("na", "な"),
    ("ni", "に"),
    ("nu", "ぬ"),
    ("ne", "ね"),
    ("no", "の"),
    ("ha", "は"),
    ("hi", "ひ"),
    ("fu", "ふ"),
    ("hu", "ふ"),
    ("he", "へ"),
    ("ho", "ほ"),
    ("fa", "ふぁ"),
    ("fi", "ふぃ"),
    ("fe", "ふぇ"),
    ("fo", "ふぉ"),
    ("ma", "ま"),
    ("mi", "み"),
    ("mu", "む"),
    ("me", "め"),
    ("mo", "も"),
    ("ra", "ら"),
    ("ri", "り"),
    ("ru", "る"),
    ("re", "れ"),
    ("ro", "ろ"),
    ("la", "ら"),
    ("li", "り"),
    ("lu", "る"),
    ("le", "れ"),
    ("lo", "ろ"),
    ("ya", "や"),
    ("yu", "ゆ"),
    ("yo", "よ"),
    ("ye", "いぇ"),
    ("wa", "わ"),
    ("wi", "うぃ"),
    ("wyi", "ゐ"),
    ("wu", "う"),
    ("wo", "を"),
    ("oh", "おお"),
    ("xa", "ぁ"),
    ("xi", "ぃ"),
    ("xu", "ぅ"),
    ("xe", "ぇ"),
    ("xo", "ぉ"),
    ("n'", "ん"),
    ("xn", "ん"),
    ("m", "ん"),
];

/// Alphabet -> Katakana = hira2kata(alphabet2kana(text)).
pub fn alphabet2kata(text: &str) -> String {
    hira2kata(&alphabet2kana(text), "")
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Case-mapping edge cases not covered by the fixtures.
    /// Expected values come from upstream jaconv 0.5.0 (Python 3.15).
    #[test]
    fn alphabet2kana_lowercase_matches_python() {
        let cases = [
            ("ΑΣ", "ας"),
            ("ΣΑ", "σα"),
            ("ΑΣ Β", "ας β"),
            ("ΑΣa", "ασあ"),
            ("İh", "い\u{307}う"),
            ("KAΣ", "かς"),
            ("ΣH", "σう"),
        ];
        for (input, want) in cases {
            assert_eq!(alphabet2kana(input), want, "input={input:?}");
        }
    }
}

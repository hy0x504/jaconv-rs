//! jaconv-rs: Rust port of the Python library `jaconv`
//! (https://github.com/ikegami-yukino/jaconv, MIT).
//!
//! Goal: byte-for-byte identical output to jaconv 0.5.0, verified by
//! `tests/parity.rs` against fixtures generated from the Python original.
//!
//! Intentional difference from upstream: a character in `ignore` that is not
//! in the conversion table is simply skipped (upstream raises KeyError).

mod tables;

/// Compiles and runs the Rust examples in README.md as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use tables::*;

// ---------------------------------------------------------------------------
// Shared helper
// ---------------------------------------------------------------------------

/// Direct-index lookup over one of the generated `(char, &str)` tables.
///
/// Every table key lies in one of three 256-char blocks (U+00xx, U+30xx, U+FFxx).
/// `index[block][low byte]` holds the position of the key in the table plus one,
/// or 0 when the char is not in the table. The index is built at compile time;
/// a table with a key outside these blocks fails to compile.
struct Lut {
    table: &'static [(char, &'static str)],
    index: [[u16; 256]; 3],
}

impl Lut {
    const fn new(table: &'static [(char, &'static str)]) -> Lut {
        let mut index = [[0u16; 256]; 3];
        let mut i = 0;
        while i < table.len() {
            let cp = table[i].0 as u32;
            let Some(block) = block_of(cp) else {
                panic!("table key outside U+00xx / U+30xx / U+FFxx");
            };
            index[block][(cp & 0xFF) as usize] = (i + 1) as u16;
            i += 1;
        }
        Lut { table, index }
    }

    #[inline]
    fn get(&self, c: char) -> Option<&'static str> {
        let cp = c as u32;
        let block = block_of(cp)?;
        match self.index[block][(cp & 0xFF) as usize] {
            0 => None,
            i => Some(self.table[i as usize - 1].1),
        }
    }
}

#[inline]
const fn block_of(cp: u32) -> Option<usize> {
    match cp >> 8 {
        0x00 => Some(0),
        0x30 => Some(1),
        0xFF => Some(2),
        _ => None,
    }
}

static H2K: Lut = Lut::new(H2K_TABLE);
static H2HK: Lut = Lut::new(H2HK_TABLE);
static K2H: Lut = Lut::new(K2H_TABLE);
static SMALL2NORMAL: Lut = Lut::new(SMALL_KANA2NORMAL_KANA);
static H2Z_LUT: [Lut; 8] = [
    Lut::new(&[]),
    Lut::new(H2Z_K),
    Lut::new(H2Z_D),
    Lut::new(H2Z_DK),
    Lut::new(H2Z_A),
    Lut::new(H2Z_AK),
    Lut::new(H2Z_AD),
    Lut::new(H2Z_ALL),
];
static Z2H_LUT: [Lut; 8] = [
    Lut::new(&[]),
    Lut::new(Z2H_K),
    Lut::new(Z2H_D),
    Lut::new(Z2H_DK),
    Lut::new(Z2H_A),
    Lut::new(Z2H_AK),
    Lut::new(Z2H_AD),
    Lut::new(Z2H_ALL),
];
static KANA2HEP_LUT: Lut = Lut::new(KANA2HEP);
static HEP2KANA_LUT: Lut = Lut::new(HEP2KANA);

/// Index into `H2Z_LUT` / `Z2H_LUT`: bit 2 = ascii, bit 1 = digit, bit 0 = kana.
fn width_index(opts: Width) -> usize {
    (opts.ascii as usize) << 2 | (opts.digit as usize) << 1 | opts.kana as usize
}

/// Equivalent of Python's `str.translate(table)`, leaving chars in `ignore` unchanged.
fn translate(text: &str, ignore: &str, lut: &Lut) -> String {
    // Same logic as `translate_char`, written out: routing this hot loop through the
    // shared helper made the per-character functions about 1.45x slower (see
    // bench/OPTIMIZE.md, change 6).
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        // Linear scan; `ignore` is expected to be short.
        if !ignore.is_empty() && ignore.contains(c) {
            out.push(c);
            continue;
        }
        match lut.get(c) {
            Some(s) => out.push_str(s),
            None => out.push(c),
        }
    }
    out
}

#[inline]
fn translate_char(out: &mut String, c: char, ignore: &str, lut: &Lut) {
    // Linear scan; `ignore` is expected to be short.
    if !ignore.is_empty() && ignore.contains(c) {
        out.push(c);
        return;
    }
    match lut.get(c) {
        Some(s) => out.push_str(s),
        None => out.push(c),
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Hiragana -> full-width Katakana.
pub fn hira2kata(text: &str, ignore: &str) -> String {
    translate(text, ignore, &H2K)
}

/// Hiragana -> half-width Katakana.
pub fn hira2hkata(text: &str, ignore: &str) -> String {
    translate(text, ignore, &H2HK)
}

/// Full-width Katakana -> Hiragana.
pub fn kata2hira(text: &str, ignore: &str) -> String {
    translate(text, ignore, &K2H)
}

/// Small kana -> normal size (ゃ -> や, ッ -> ツ, ヶ -> ケ).
pub fn enlarge_smallkana(text: &str, ignore: &str) -> String {
    translate(text, ignore, &SMALL2NORMAL)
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
    let table = &H2Z_LUT[width_index(opts)];
    if !opts.kana {
        return translate(text, ignore, table);
    }
    // Upstream first applies the HANKAKU_DAKUTEN replace chain, then translates. Each
    // pattern is a base char followed by ﾞ or ﾟ, and no pattern's output or mark is a
    // base, so the matches never overlap or chain: merging pairs in one left-to-right
    // pass gives the same string (see `dakuten_patterns_are_independent`). Dakuten
    // pairs are merged before `ignore` is consulted, as upstream does.
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(&mark @ ('ﾞ' | 'ﾟ')) = chars.peek() {
            if let Some(merged) = merge_dakuten(c, mark) {
                chars.next();
                translate_char(&mut out, merged, ignore, table);
                continue;
            }
        }
        translate_char(&mut out, c, ignore, table);
    }
    out
}

/// The full-width char for a HANKAKU_DAKUTEN pair `base` + `mark`, if any.
fn merge_dakuten(base: char, mark: char) -> Option<char> {
    HANKAKU_DAKUTEN.iter().find_map(|&(from, to)| {
        let mut f = from.chars();
        (f.next() == Some(base) && f.next() == Some(mark)).then(|| to.chars().next().unwrap())
    })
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

/// An ordered replace chain, run as few passes as possible.
///
/// Consecutive pairs are merged into one pass (a `Group`) when that cannot change the
/// result of applying them one after another with `str.replace`:
/// 1. their sources are distinct and no two overlap (neither contains the other, and
///    no suffix of one is a prefix of the other), so their matches in the text are
///    disjoint and at most one source matches at any position; and
/// 2. no output contains a char used by any source in the group, so a replacement can
///    never create or complete a match for another pair in the group.
/// Then each pair matches exactly where it would have matched in sequence, and a single
/// left-to-right pass reproduces the chain. Pairs that fail the test run on their own.
/// The plan is built once, on first use.
struct Chain {
    pairs: &'static [(&'static str, &'static str)],
    steps: std::sync::OnceLock<Vec<Step>>,
}

enum Step {
    One(&'static str, &'static str),
    Group(Group),
}

/// Sources bucketed by their first char. `lead[b]` is true if some source starts with a
/// char whose UTF-8 encoding starts with byte `b`, so most other chars are skipped
/// without decoding.
struct Group {
    lead: [bool; 256],
    /// First chars in U+00xx / U+30xx / U+FFxx, indexed like `Lut`.
    blocks: Vec<Vec<(&'static str, &'static str)>>,
    /// First chars anywhere else.
    other: Vec<(char, Vec<(&'static str, &'static str)>)>,
}

impl Chain {
    const fn new(pairs: &'static [(&'static str, &'static str)]) -> Chain {
        Chain { pairs, steps: std::sync::OnceLock::new() }
    }

    fn steps(&self) -> &[Step] {
        self.steps.get_or_init(|| plan(self.pairs))
    }

    fn apply(&self, text: &str) -> String {
        let mut s = text.to_owned();
        for step in self.steps() {
            match step {
                Step::One(from, to) => {
                    if s.contains(from) {
                        s = s.replace(from, to);
                    }
                }
                Step::Group(g) => {
                    if let Some(replaced) = g.apply(&s) {
                        s = replaced;
                    }
                }
            }
        }
        s
    }
}

fn plan(pairs: &'static [(&'static str, &'static str)]) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut cur: Vec<(&'static str, &'static str)> = Vec::new();
    for &pair in pairs {
        cur.push(pair);
        if cur.len() > 1 && !can_merge(&cur) {
            cur.pop();
            steps.push(to_step(std::mem::take(&mut cur)));
            cur.push(pair);
        }
    }
    if !cur.is_empty() {
        steps.push(to_step(cur));
    }
    steps
}

fn to_step(pairs: Vec<(&'static str, &'static str)>) -> Step {
    if let [(from, to)] = pairs[..] {
        return Step::One(from, to);
    }
    let mut g = Group { lead: [false; 256], blocks: vec![Vec::new(); 3 * 256], other: Vec::new() };
    for (from, to) in pairs {
        let c = from.chars().next().unwrap();
        g.lead[from.as_bytes()[0] as usize] = true;
        match block_of(c as u32) {
            Some(block) => g.blocks[block * 256 + (c as u32 & 0xFF) as usize].push((from, to)),
            None => match g.other.iter_mut().find(|(k, _)| *k == c) {
                Some((_, v)) => v.push((from, to)),
                None => g.other.push((c, vec![(from, to)])),
            },
        }
    }
    Step::Group(g)
}

fn can_merge(pairs: &[(&str, &str)]) -> bool {
    for (i, &(a, _)) in pairs.iter().enumerate() {
        if a.is_empty() {
            return false;
        }
        for &(b, _) in &pairs[i + 1..] {
            if a == b || overlaps(a, b) {
                return false;
            }
        }
    }
    !pairs.iter().any(|&(_, to)| to.chars().any(|c| pairs.iter().any(|&(from, _)| from.contains(c))))
}

/// True if one string contains the other, or a suffix of one is a prefix of the other.
fn overlaps(a: &str, b: &str) -> bool {
    if a.contains(b) || b.contains(a) {
        return true;
    }
    let ends_meet = |x: &str, y: &str| {
        x.char_indices().skip(1).any(|(i, _)| y.starts_with(&x[i..]))
    };
    ends_meet(a, b) || ends_meet(b, a)
}

impl Group {
    fn candidates(&self, c: char) -> &[(&'static str, &'static str)] {
        match block_of(c as u32) {
            Some(block) => &self.blocks[block * 256 + (c as u32 & 0xFF) as usize],
            None => self.other.iter().find(|(k, _)| *k == c).map_or(&[], |(_, v)| v),
        }
    }

    /// One left-to-right pass; `None` if nothing matched.
    fn apply(&self, s: &str) -> Option<String> {
        let b = s.as_bytes();
        let mut out: Option<String> = None;
        let (mut i, mut copied) = (0, 0);
        while i < b.len() {
            // A flagged byte is ASCII or a UTF-8 lead byte, so `i` is a char boundary.
            if !self.lead[b[i] as usize] {
                i += 1;
                continue;
            }
            let c = s[i..].chars().next().unwrap();
            let rest = &s[i..];
            match self.candidates(c).iter().find(|(from, _)| rest.starts_with(from)) {
                Some(&(from, to)) => {
                    let o = out.get_or_insert_with(|| String::with_capacity(s.len() + s.len() / 2));
                    o.push_str(&s[copied..i]);
                    o.push_str(to);
                    i += from.len();
                    copied = i;
                }
                None => i += c.len_utf8(),
            }
        }
        let mut o = out?;
        o.push_str(&s[copied..]);
        Some(o)
    }
}

static KANA2ALPHABET_CHAIN: Chain = Chain::new(KANA2ALPHABET_REPLACE);
static ALPHABET2KANA_CHAIN: Chain = Chain::new(ALPHABET2KANA_REPLACE);
static JULIUS_CHAIN: Chain = Chain::new(JULIUS_REPLACE);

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
    translate(text, ignore, &Z2H_LUT[width_index(opts)])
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
    // NORMALIZE_REPLACE maps single chars, and no replacement is itself a source, so
    // the chain is a per-char map where the first matching rule wins (see
    // `normalize_rules_are_a_char_map`). One pass instead of 23.
    let mut buf = String::with_capacity(text.len());
    for c in text.chars() {
        match normalize_char(c) {
            Some(s) => buf.push_str(s),
            None => buf.push(c),
        }
    }
    let text = buf;
    match mode {
        NormalizeMode::Nfc => text.nfc().collect(),
        NormalizeMode::Nfd => text.nfd().collect(),
        NormalizeMode::Nfkc => text.nfkc().collect(),
        NormalizeMode::Nfkd => text.nfkd().collect(),
    }
}

/// First matching NORMALIZE_REPLACE rule for `c`. All sources are at or above U+02D7.
#[inline]
fn normalize_char(c: char) -> Option<&'static str> {
    if c < '\u{2D7}' {
        return None;
    }
    let i = NORMALIZE_INDEX.binary_search_by_key(&(c as u32), |&(k, _)| k).ok()?;
    Some(NORMALIZE_REPLACE[NORMALIZE_INDEX[i].1 as usize].1)
}

/// `(source code point, rule index)` for NORMALIZE_REPLACE, sorted by code point, keeping
/// only the first rule for each source. Unused slots at the end hold `u32::MAX`.
static NORMALIZE_INDEX: [(u32, u8); NORMALIZE_REPLACE.len()] = {
    let mut out = [(u32::MAX, 0u8); NORMALIZE_REPLACE.len()];
    let mut n = 0;
    let mut i = 0;
    while i < NORMALIZE_REPLACE.len() {
        let key = first_char_const(NORMALIZE_REPLACE[i].0);
        // Insertion sort; a later rule for the same source is skipped (first rule wins).
        let mut j = 0;
        while j < n && out[j].0 < key {
            j += 1;
        }
        if j == n || out[j].0 != key {
            let mut k = n;
            while k > j {
                out[k] = out[k - 1];
                k -= 1;
            }
            out[j] = (key, i as u8);
            n += 1;
        }
        i += 1;
    }
    out
};

/// Code point of a one-char string, decoded at compile time.
const fn first_char_const(s: &str) -> u32 {
    let b = s.as_bytes();
    match b.len() {
        1 => b[0] as u32,
        2 => ((b[0] & 0x1F) as u32) << 6 | (b[1] & 0x3F) as u32,
        3 => ((b[0] & 0x0F) as u32) << 12 | ((b[1] & 0x3F) as u32) << 6 | (b[2] & 0x3F) as u32,
        _ => panic!("expected a one-char string of at most 3 UTF-8 bytes"),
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
    let text = translate(&KANA2ALPHABET_CHAIN.apply(text), "", &KANA2HEP_LUT);
    resolve_sokuon(&text)
}

/// Upstream resolves っ in a loop: take the first remaining っ, and replace it with
/// "xtsu" if it is the last char, the first char, or followed by another っ;
/// otherwise with a copy of the following char.
///
/// Everything before the first remaining っ is already resolved, and everything
/// after it is still the original text, so the same result comes from one
/// left-to-right pass that looks at the original next char. This is O(n), where
/// upstream's loop (and a direct port of it) is O(number of っ × n).
fn resolve_sokuon(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    let mut chars = text.chars().peekable();
    let mut first = true;
    while let Some(c) = chars.next() {
        if c != 'っ' {
            out.push(c);
        } else {
            match chars.peek() {
                None => out.push_str("xtsu"),
                Some(_) if first => out.push_str("xtsu"),
                Some('っ') => out.push_str("xtsu"),
                Some(&next) => out.push(next),
            }
        }
        first = false;
    }
    out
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
    translate(&ALPHABET2KANA_CHAIN.apply(&text), "", &HEP2KANA_LUT)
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
    let mut text = JULIUS_CHAIN.apply(text);
    // Upstream JULIUS_LONG_VOWEL: re.sub('( a){2,}', ' a:'), then i, u, e, o.
    for vowel in ['a', 'i', 'u', 'e', 'o'] {
        text = collapse_long_vowel(&text, vowel);
    }
    let text = replace_all(&text, JULIUS_AFTER_LONG_VOWEL);
    // Python `str.strip()`; `:+` below is a literal replace upstream, not a regex.
    text.trim_matches(is_python_space).replace(":+", ":")
}

/// `re.sub('( v){2,}', ' v:', text)`: each leftmost run of two or more " v"
/// becomes " v:".
fn collapse_long_vowel(text: &str, vowel: char) -> String {
    let unit: String = [' ', vowel].iter().collect();
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let mut run = 0;
        while rest[run * unit.len()..].starts_with(unit.as_str()) {
            run += 1;
        }
        if run >= 2 {
            out.push(' ');
            out.push(vowel);
            out.push(':');
            rest = &rest[run * unit.len()..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// Python `str.isspace()`: Rust's `char::is_whitespace` plus U+001C..=U+001F,
/// which Python also treats as whitespace.
fn is_python_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1C}'..='\u{1F}').contains(&c)
}

/// Upstream `hiragana2julius` replacements after the long-vowel step, in order.
const JULIUS_AFTER_LONG_VOWEL: &[(&str, &str)] = &[
    ("o u", "o:"),       // おう -> おー
    ("\u{30FC}", ":"), // ー
    ("\u{301C}", ":"), // 〜
    ("\u{2212}", ":"), // −
    ("-", ":"),
    ("を", " o"),
];

/// Upstream `hiragana2julius` replace chain before the long-vowel step, in the
/// same order (extracted from jaconv 0.5.0 `jaconv.py`).
const JULIUS_REPLACE: &[(&str, &str)] = &[
    ("う゛ぁ", " b a"),
    ("う゛ぃ", " b i"),
    ("う゛ぇ", " b e"),
    ("う゛ぉ", " b o"),
    ("う゛ゅ", " by u"),
    ("ぅ゛", " b u"),
    ("あぁ", " a a"),
    ("いぃ", " i i"),
    ("いぇ", " i e"),
    ("いゃ", " y a"),
    ("うぅ", " u:"),
    ("えぇ", " e e"),
    ("おぉ", " o:"),
    ("かぁ", " k a:"),
    ("きぃ", " k i:"),
    ("くぅ", " k u:"),
    ("くゃ", " ky a"),
    ("くゅ", " ky u"),
    ("くょ", " ky o"),
    ("けぇ", " k e:"),
    ("こぉ", " k o:"),
    ("がぁ", " g a:"),
    ("ぎぃ", " g i:"),
    ("ぐぅ", " g u:"),
    ("ぐゃ", " gy a"),
    ("ぐゅ", " gy u"),
    ("ぐょ", " gy o"),
    ("げぇ", " g e:"),
    ("ごぉ", " g o:"),
    ("さぁ", " s a:"),
    ("しぃ", " sh i:"),
    ("すぅ", " s u:"),
    ("すゃ", " sh a"),
    ("すゅ", " sh u"),
    ("すょ", " sh o"),
    ("せぇ", " s e:"),
    ("そぉ", " s o:"),
    ("ざぁ", " z a:"),
    ("じぃ", " j i:"),
    ("ずぅ", " z u:"),
    ("ずゃ", " zy a"),
    ("ずゅ", " zy u"),
    ("ずょ", " zy o"),
    ("ぜぇ", " z e:"),
    ("ぞぉ", " z o:"),
    ("たぁ", " t a:"),
    ("ちぃ", " ch i:"),
    ("つぁ", " ts a"),
    ("つぃ", " ts i"),
    ("つぅ", " ts u:"),
    ("つゃ", " ch a"),
    ("つゅ", " ch u"),
    ("つょ", " ch o"),
    ("つぇ", " ts e"),
    ("つぉ", " ts o"),
    ("てぇ", " t e:"),
    ("とぉ", " t o:"),
    ("だぁ", " d a:"),
    ("ぢぃ", " j i:"),
    ("づぅ", " d u:"),
    ("づゃ", " zy a"),
    ("づゅ", " zy u"),
    ("づょ", " zy o"),
    ("でぇ", " d e:"),
    ("どぉ", " d o:"),
    ("なぁ", " n a:"),
    ("にぃ", " n i:"),
    ("ぬぅ", " n u:"),
    ("ぬゃ", " ny a"),
    ("ぬゅ", " ny u"),
    ("ぬょ", " ny o"),
    ("ねぇ", " n e:"),
    ("のぉ", " n o:"),
    ("はぁ", " h a:"),
    ("ひぃ", " h i:"),
    ("ふぅ", " f u:"),
    ("ふゃ", " hy a"),
    ("ふゅ", " hy u"),
    ("ふょ", " hy o"),
    ("へぇ", " h e:"),
    ("ほぉ", " h o:"),
    ("ばぁ", " b a:"),
    ("びぃ", " b i:"),
    ("ぶぅ", " b u:"),
    ("ふゃ", " hy a"),
    ("ぶゅ", " by u"),
    ("ふょ", " hy o"),
    ("べぇ", " b e:"),
    ("ぼぉ", " b o:"),
    ("ぱぁ", " p a:"),
    ("ぴぃ", " p i:"),
    ("ぷぅ", " p u:"),
    ("ぷゃ", " py a"),
    ("ぷゅ", " py u"),
    ("ぷょ", " py o"),
    ("ぺぇ", " p e:"),
    ("ぽぉ", " p o:"),
    ("まぁ", " m a:"),
    ("みぃ", " m i:"),
    ("むぅ", " m u:"),
    ("むゃ", " my a"),
    ("むゅ", " my u"),
    ("むょ", " my o"),
    ("めぇ", " m e:"),
    ("もぉ", " m o:"),
    ("やぁ", " y a:"),
    ("ゆぅ", " y u:"),
    ("ゆゃ", " y a:"),
    ("ゆゅ", " y u:"),
    ("ゆょ", " y o:"),
    ("よぉ", " y o:"),
    ("らぁ", " r a:"),
    ("りぃ", " r i:"),
    ("るぅ", " r u:"),
    ("るゃ", " ry a"),
    ("るゅ", " ry u"),
    ("るょ", " ry o"),
    ("れぇ", " r e:"),
    ("ろぉ", " r o:"),
    ("わぁ", " w a:"),
    ("をぉ", " o:"),
    ("う゛", " b u"),
    ("でぃ", " d i"),
    ("でぇ", " d e:"),
    ("でゃ", " dy a"),
    ("でゅ", " dy u"),
    ("でょ", " dy o"),
    ("てぃ", " t i"),
    ("てぇ", " t e:"),
    ("てゃ", " ty a"),
    ("てゅ", " ty u"),
    ("てょ", " ty o"),
    ("すぃ", " s i"),
    ("ずぁ", " z u a"),
    ("ずぃ", " z i"),
    ("ずぅ", " z u"),
    ("ずゃ", " zy a"),
    ("ずゅ", " zy u"),
    ("ずょ", " zy o"),
    ("ずぇ", " z e"),
    ("ずぉ", " z o"),
    ("きゃ", " ky a"),
    ("きゅ", " ky u"),
    ("きょ", " ky o"),
    ("しゃ", " sh a"),
    ("しゅ", " sh u"),
    ("しぇ", " sh e"),
    ("しょ", " sh o"),
    ("ちゃ", " ch a"),
    ("ちゅ", " ch u"),
    ("ちぇ", " ch e"),
    ("ちょ", " ch o"),
    ("とぅ", " t u"),
    ("とゃ", " ty a"),
    ("とゅ", " ty u"),
    ("とょ", " ty o"),
    ("どぁ", " d o a"),
    ("どぅ", " d u"),
    ("どゃ", " dy a"),
    ("どゅ", " dy u"),
    ("どょ", " dy o"),
    ("どぉ", " d o:"),
    ("にゃ", " ny a"),
    ("にゅ", " ny u"),
    ("にょ", " ny o"),
    ("ひゃ", " hy a"),
    ("ひゅ", " hy u"),
    ("ひょ", " hy o"),
    ("みゃ", " my a"),
    ("みゅ", " my u"),
    ("みょ", " my o"),
    ("りゃ", " ry a"),
    ("りゅ", " ry u"),
    ("りょ", " ry o"),
    ("ぎゃ", " gy a"),
    ("ぎゅ", " gy u"),
    ("ぎょ", " gy o"),
    ("ぢぇ", " j e"),
    ("ぢゃ", " j a"),
    ("ぢゅ", " j u"),
    ("ぢょ", " j o"),
    ("じぇ", " j e"),
    ("じゃ", " j a"),
    ("じゅ", " j u"),
    ("じょ", " j o"),
    ("びゃ", " by a"),
    ("びゅ", " by u"),
    ("びょ", " by o"),
    ("ぴゃ", " py a"),
    ("ぴゅ", " py u"),
    ("ぴょ", " py o"),
    ("うぁ", " u a"),
    ("うぃ", " w i"),
    ("うぇ", " w e"),
    ("うぉ", " w o"),
    ("ふぁ", " f a"),
    ("ふぃ", " f i"),
    ("ふぅ", " f u"),
    ("ふゃ", " hy a"),
    ("ふゅ", " hy u"),
    ("ふょ", " hy o"),
    ("ふぇ", " f e"),
    ("ふぉ", " f o"),
    ("あ", " a"),
    ("い", " i"),
    ("う", " u"),
    ("え", " e"),
    ("お", " o"),
    ("か", " k a"),
    ("き", " k i"),
    ("く", " k u"),
    ("け", " k e"),
    ("こ", " k o"),
    ("さ", " s a"),
    ("し", " sh i"),
    ("す", " s u"),
    ("せ", " s e"),
    ("そ", " s o"),
    ("た", " t a"),
    ("ち", " ch i"),
    ("つ", " ts u"),
    ("て", " t e"),
    ("と", " t o"),
    ("な", " n a"),
    ("に", " n i"),
    ("ぬ", " n u"),
    ("ね", " n e"),
    ("の", " n o"),
    ("は", " h a"),
    ("ひ", " h i"),
    ("ふ", " f u"),
    ("へ", " h e"),
    ("ほ", " h o"),
    ("ま", " m a"),
    ("み", " m i"),
    ("む", " m u"),
    ("め", " m e"),
    ("も", " m o"),
    ("ら", " r a"),
    ("り", " r i"),
    ("る", " r u"),
    ("れ", " r e"),
    ("ろ", " r o"),
    ("が", " g a"),
    ("ぎ", " g i"),
    ("ぐ", " g u"),
    ("げ", " g e"),
    ("ご", " g o"),
    ("ざ", " z a"),
    ("じ", " j i"),
    ("ず", " z u"),
    ("ぜ", " z e"),
    ("ぞ", " z o"),
    ("だ", " d a"),
    ("ぢ", " j i"),
    ("づ", " z u"),
    ("で", " d e"),
    ("ど", " d o"),
    ("ば", " b a"),
    ("び", " b i"),
    ("ぶ", " b u"),
    ("べ", " b e"),
    ("ぼ", " b o"),
    ("ぱ", " p a"),
    ("ぴ", " p i"),
    ("ぷ", " p u"),
    ("ぺ", " p e"),
    ("ぽ", " p o"),
    ("や", " y a"),
    ("ゆ", " y u"),
    ("よ", " y o"),
    ("わ", " w a"),
    ("ゐ", " i"),
    ("ゑ", " e"),
    ("ん", " N"),
    ("っ", " q"),
    ("ぁ", " a"),
    ("ぃ", " i"),
    ("ぅ", " u"),
    ("ぇ", " e"),
    ("ぉ", " o"),
    ("ゎ", " w a"),
];

// Python-compatible aliases.
pub use h2z as han2zen;
pub use h2z as hankaku2zenkaku;
pub use z2h as zen2han;
pub use z2h as zenkaku2hankaku;

#[cfg(test)]
mod tests {
    use super::*;

    /// Small deterministic PRNG (xorshift64), so the test needs no extra crates.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    /// Number of passes after grouping (pairs -> steps). Documents the plan; if the
    /// tables change, update the numbers after checking parity.
    #[test]
    fn chain_plans() {
        let count = |c: &Chain| {
            let groups = c.steps().iter().filter(|s| matches!(s, Step::Group(_))).count();
            (c.pairs.len(), c.steps().len(), groups)
        };
        // (pairs, passes, of which merged groups)
        assert_eq!(count(&KANA2ALPHABET_CHAIN), (120, 3, 3));
        assert_eq!(count(&ALPHABET2KANA_CHAIN), (305, 28, 7));
        assert_eq!(count(&JULIUS_CHAIN), (282, 5, 5));
    }

    /// The grouped chains must give exactly what the plain ordered replace chain gives,
    /// on random strings built from pieces of the sources plus other chars.
    #[test]
    fn grouped_chains_match_plain_replace() {
        for (chain, extra) in [
            (&KANA2ALPHABET_CHAIN, "あア漢 ー!"),
            (&ALPHABET2KANA_CHAIN, "あ-' !"),
            (&JULIUS_CHAIN, "ア漢 ー:-"),
        ] {
            let mut pieces: Vec<String> = chain.pairs.iter().map(|(f, _)| f.to_string()).collect();
            pieces.extend(chain.pairs.iter().flat_map(|(f, _)| f.chars().map(String::from)));
            pieces.extend(extra.chars().map(String::from));
            let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
            for _ in 0..20_000 {
                let n = (rng.next() % 12) as usize;
                let s: String = (0..n).map(|_| pieces[(rng.next() % pieces.len() as u64) as usize].as_str()).collect();
                assert_eq!(chain.apply(&s), replace_all(&s, chain.pairs), "input={s:?}");
            }
        }
    }

    /// h2z merges dakuten pairs in one pass; that equals the ordered replace chain only
    /// if every pattern is base + ﾞ/ﾟ, and no output or mark is a base.
    #[test]
    fn dakuten_patterns_are_independent() {
        let bases: Vec<char> = HANKAKU_DAKUTEN.iter().map(|(f, _)| f.chars().next().unwrap()).collect();
        for &(from, to) in HANKAKU_DAKUTEN {
            let f: Vec<char> = from.chars().collect();
            assert_eq!(f.len(), 2, "{from}");
            assert!(f[1] == 'ﾞ' || f[1] == 'ﾟ', "{from}");
            assert!(!bases.contains(&f[1]));
            assert_eq!(to.chars().count(), 1, "{to}");
            assert!(!bases.contains(&to.chars().next().unwrap()), "{to}");
        }
        assert_eq!(h2z("ｶﾞｷﾞﾊﾟﾊｳﾞﾞ", "", Width::default()), replace_then_translate("ｶﾞｷﾞﾊﾟﾊｳﾞﾞ"));
    }

    fn replace_then_translate(s: &str) -> String {
        translate(&replace_all(s, HANKAKU_DAKUTEN), "", &H2Z_LUT[width_index(Width::default())])
    }

    /// normalize applies NORMALIZE_REPLACE as a per-char map (first rule wins); that equals
    /// the ordered replace chain only if every source is one char and no output is a source.
    #[test]
    fn normalize_rules_are_a_char_map() {
        let sources: Vec<char> = NORMALIZE_REPLACE.iter().map(|(f, _)| f.chars().next().unwrap()).collect();
        for &(from, to) in NORMALIZE_REPLACE {
            assert_eq!(from.chars().count(), 1, "{from}");
            assert!(from.chars().next().unwrap() >= '\u{2D7}', "{from}");
            assert!(to.chars().all(|c| !sources.contains(&c)), "{to}");
        }
        let all: String = sources.iter().collect::<String>() + "a-ー";
        let chain = replace_all(&all, NORMALIZE_REPLACE);
        let map: String = all.chars().map(|c| normalize_char(c).map_or(c.to_string(), str::to_string)).collect();
        assert_eq!(map, chain);
    }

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

    /// Long-vowel runs and Python `strip()` whitespace, not covered by the fixtures.
    /// Expected values come from upstream jaconv 0.5.0 (Python 3.15).
    #[test]
    fn hiragana2julius_edge_cases_match_python() {
        let cases = [
            ("\u{1C}あ\u{1F}", "a"),
            ("\u{3000}か\u{85}", "k a"),
            ("ああああ", "a:"),
            ("あ ああ", "a  a:"),
            ("かあああい", "k a: i"),
            ("おうおう", "o: o:"),
            ("ー:", "::"),
            ("あー-ー", "a:::"),
        ];
        for (input, want) in cases {
            assert_eq!(hiragana2julius(input), want, "input={input:?}");
        }
    }
}

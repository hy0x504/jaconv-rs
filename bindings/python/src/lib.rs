//! Python bindings for jaconv-rs.
//!
//! Drop-in replacement for the Python `jaconv` 0.5.0 API (`import jaconv_rs as jaconv`):
//! same function names, parameter names, keyword arguments and defaults.
//!
//! Intentional difference: a character in `ignore` that is not in the conversion
//! table is skipped (jaconv raises `KeyError`).
//!
//! `text` is taken as `&str`: with abi3 >= 3.10, PyO3 borrows the UTF-8 form that
//! CPython keeps inside the str object (`PyUnicode_AsUTF8AndSize`) instead of copying
//! it into a Rust `String`. CPython builds that UTF-8 form on first use, except for
//! ASCII-only strings, whose data already is UTF-8.

use jaconv::{NormalizeMode, Width};
use pyo3::exceptions::{PyUserWarning, PyValueError};
use pyo3::prelude::*;

/// Accepts what jaconv accepts for `ignore`: a str, any iterable of
/// single-character strings, or a falsy value such as `None`.
fn ignore_chars(ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    let Some(obj) = ignore else {
        return Ok(String::new());
    };
    if let Ok(s) = obj.extract::<String>() {
        return Ok(s);
    }
    if !obj.is_truthy()? {
        return Ok(String::new());
    }
    obj.try_iter()?.map(|item| item?.extract::<char>()).collect()
}

/// A `kana` / `ascii` / `digit` flag. jaconv tests these for truthiness, so any
/// object is accepted (`kana=0`, `ascii=None`, ...).
#[derive(Clone, Copy)]
struct Flag(bool);

impl<'a, 'py> FromPyObject<'a, 'py> for Flag {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(Flag(obj.is_truthy()?))
    }
}

/// Convert Hiragana to full-width Katakana.
///
/// Characters in `ignore` are left unchanged. Unlike jaconv, a character in
/// `ignore` that is not in the conversion table is skipped instead of raising KeyError.
#[pyfunction]
#[pyo3(signature = (text, ignore = None), text_signature = "(text, ignore='')")]
fn hira2kata(text: &str, ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    Ok(jaconv::hira2kata(text, &ignore_chars(ignore)?))
}

/// Convert Hiragana to half-width Katakana.
///
/// Characters in `ignore` are left unchanged. Unlike jaconv, a character in
/// `ignore` that is not in the conversion table is skipped instead of raising KeyError.
#[pyfunction]
#[pyo3(signature = (text, ignore = None), text_signature = "(text, ignore='')")]
fn hira2hkata(text: &str, ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    Ok(jaconv::hira2hkata(text, &ignore_chars(ignore)?))
}

/// Convert full-width Katakana to Hiragana.
///
/// Characters in `ignore` are left unchanged. Unlike jaconv, a character in
/// `ignore` that is not in the conversion table is skipped instead of raising KeyError.
#[pyfunction]
#[pyo3(signature = (text, ignore = None), text_signature = "(text, ignore='')")]
fn kata2hira(text: &str, ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    Ok(jaconv::kata2hira(text, &ignore_chars(ignore)?))
}

/// Convert small kana to normal-size kana (ゃ -> や, ッ -> ツ, ヶ -> ケ).
///
/// Characters in `ignore` are left unchanged. Unlike jaconv, a character in
/// `ignore` that is not in the conversion table is skipped instead of raising KeyError.
#[pyfunction]
#[pyo3(signature = (text, ignore = None), text_signature = "(text, ignore='')")]
fn enlarge_smallkana(text: &str, ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    Ok(jaconv::enlarge_smallkana(text, &ignore_chars(ignore)?))
}

/// Deprecated alias of `enlarge_smallkana`; emits a UserWarning like jaconv.
#[pyfunction]
#[pyo3(signature = (text, ignore = None), text_signature = "(text, ignore='')")]
fn enlargesmallkana(py: Python<'_>, text: &str, ignore: Option<&Bound<'_, PyAny>>) -> PyResult<String> {
    PyErr::warn(
        py,
        &py.get_type::<PyUserWarning>(),
        c"`enlargesmallkana` is deprecated and will be removed in future versions. Use `enlarge_smallkana` instead.",
        1,
    )?;
    enlarge_smallkana(text, ignore)
}

macro_rules! width_fn {
    ($name:ident, $core:path, $doc:literal) => {
        #[doc = $doc]
        ///
        /// `kana`, `ascii` and `digit` choose which character classes are converted.
        /// Characters in `ignore` are left unchanged. Unlike jaconv, a character in
        /// `ignore` that is not in the conversion table is skipped instead of raising KeyError.
        #[pyfunction]
        #[pyo3(
            signature = (text, ignore = None, kana = Flag(true), ascii = Flag(false), digit = Flag(false)),
            text_signature = "(text, ignore='', kana=True, ascii=False, digit=False)"
        )]
        fn $name(
            text: &str,
            ignore: Option<&Bound<'_, PyAny>>,
            kana: Flag,
            ascii: Flag,
            digit: Flag,
        ) -> PyResult<String> {
            let opts = Width { kana: kana.0, ascii: ascii.0, digit: digit.0 };
            Ok($core(text, &ignore_chars(ignore)?, opts))
        }
    };
}

width_fn!(h2z, jaconv::h2z, "Convert half-width (hankaku) characters to full-width (zenkaku).");
width_fn!(han2zen, jaconv::h2z, "Alias of `h2z`.");
width_fn!(hankaku2zenkaku, jaconv::h2z, "Alias of `h2z`.");
width_fn!(z2h, jaconv::z2h, "Convert full-width (zenkaku) characters to half-width (hankaku).");
width_fn!(zen2han, jaconv::z2h, "Alias of `z2h`.");
width_fn!(zenkaku2hankaku, jaconv::z2h, "Alias of `z2h`.");

/// Replace wave dashes, hyphens and quotes, then apply Unicode normalization.
///
/// `mode` is one of "NFC", "NFD", "NFKC", "NFKD"; anything else raises ValueError.
#[pyfunction]
#[pyo3(signature = (text, mode = "NFKC"))]
fn normalize(text: &str, mode: &str) -> PyResult<String> {
    let mode = match mode {
        "NFC" => NormalizeMode::Nfc,
        "NFD" => NormalizeMode::Nfd,
        "NFKC" => NormalizeMode::Nfkc,
        "NFKD" => NormalizeMode::Nfkd,
        _ => return Err(PyValueError::new_err("invalid normalization form")),
    };
    Ok(jaconv::normalize(text, mode))
}

/// Convert Hiragana to Roman-input-style alphabet ("まみさん" -> "mamisan").
#[pyfunction]
fn kana2alphabet(text: &str) -> String {
    jaconv::kana2alphabet(text)
}

/// Convert Katakana to Roman-input-style alphabet ("マミサン" -> "mamisan").
#[pyfunction]
fn kata2alphabet(text: &str) -> String {
    jaconv::kata2alphabet(text)
}

/// Convert Roman-input-style alphabet to Hiragana ("mamisan" -> "まみさん").
#[pyfunction]
fn alphabet2kana(text: &str) -> String {
    jaconv::alphabet2kana(text)
}

/// Convert Roman-input-style alphabet to Katakana ("mamisan" -> "マミサン").
#[pyfunction]
fn alphabet2kata(text: &str) -> String {
    jaconv::alphabet2kata(text)
}

/// Convert Hiragana to Julius's phoneme format ("てんき" -> "t e N k i").
#[pyfunction]
fn hiragana2julius(text: &str) -> String {
    jaconv::hiragana2julius(text)
}

/// Same order as jaconv 0.5.0 `__all__`.
const ALL: [&str; 17] = [
    "hira2kata",
    "hira2hkata",
    "kata2hira",
    "h2z",
    "z2h",
    "hankaku2zenkaku",
    "zenkaku2hankaku",
    "han2zen",
    "zen2han",
    "normalize",
    "kana2alphabet",
    "alphabet2kana",
    "kata2alphabet",
    "alphabet2kata",
    "hiragana2julius",
    "enlarge_smallkana",
    "enlargesmallkana",
];

/// Native module behind `jaconv_rs` (see python/jaconv_rs/__init__.py).
#[pymodule]
fn _jaconv_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hira2kata, m)?)?;
    m.add_function(wrap_pyfunction!(hira2hkata, m)?)?;
    m.add_function(wrap_pyfunction!(kata2hira, m)?)?;
    m.add_function(wrap_pyfunction!(enlarge_smallkana, m)?)?;
    m.add_function(wrap_pyfunction!(enlargesmallkana, m)?)?;
    m.add_function(wrap_pyfunction!(h2z, m)?)?;
    m.add_function(wrap_pyfunction!(han2zen, m)?)?;
    m.add_function(wrap_pyfunction!(hankaku2zenkaku, m)?)?;
    m.add_function(wrap_pyfunction!(z2h, m)?)?;
    m.add_function(wrap_pyfunction!(zen2han, m)?)?;
    m.add_function(wrap_pyfunction!(zenkaku2hankaku, m)?)?;
    m.add_function(wrap_pyfunction!(normalize, m)?)?;
    m.add_function(wrap_pyfunction!(kana2alphabet, m)?)?;
    m.add_function(wrap_pyfunction!(kata2alphabet, m)?)?;
    m.add_function(wrap_pyfunction!(alphabet2kana, m)?)?;
    m.add_function(wrap_pyfunction!(alphabet2kata, m)?)?;
    m.add_function(wrap_pyfunction!(hiragana2julius, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("__all__", ALL.to_vec())?;
    Ok(())
}

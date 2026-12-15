//! Node.js bindings for jaconv-rs.
//!
//! Same function names and option names as Python jaconv 0.5.0. JavaScript has no keyword
//! arguments, so `ignore`, `kana`, `ascii` and `digit` are passed in an options object.
//!
//! Input that would otherwise give a silently different result throws instead:
//! - a string (or an array) where the options object is expected, such as `hira2kata("あい", "あ")`;
//! - a lone surrogate, which Rust strings cannot hold (napi-rs would replace it with U+FFFD).
//!
//! As in the other bindings, a character in `ignore` that is not in the conversion table is
//! skipped (jaconv raises `KeyError`).

use jaconv::{NormalizeMode, Width};
use napi::bindgen_prelude::{FromNapiValue, Utf16String};
use napi::{Env, Error, Result, Status, ValueType, sys, type_of};
use napi_derive::napi;

/// Throws a `TypeError` and returns the error that tells napi-rs it is already pending.
fn type_error(env: sys::napi_env, message: &str) -> Error {
    match Env::from_raw(env).throw_type_error(message, None) {
        Ok(()) => Error::from_status(Status::PendingException),
        Err(e) => e,
    }
}

/// A JavaScript string without lone surrogates.
pub struct Text(String);

impl Text {
    /// `name` is the argument or option name used in error messages.
    ///
    /// # Safety
    /// `env` and `value` must be valid Node-API handles.
    unsafe fn read(env: sys::napi_env, value: sys::napi_value, name: &str) -> Result<Self> {
        if type_of!(env, value)? != ValueType::String {
            return Err(type_error(env, &format!("`{name}` must be a string")));
        }
        // Read UTF-16 and decode it here: reading UTF-8 replaces lone surrogates silently.
        let units = unsafe { Utf16String::from_napi_value(env, value)? };
        String::from_utf16(&units).map(Text).map_err(|_| {
            type_error(
                env,
                &format!("`{name}` contains a lone surrogate, which jaconv-rs cannot convert"),
            )
        })
    }
}

impl FromNapiValue for Text {
    unsafe fn from_napi_value(env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
        unsafe { Text::read(env, value, "text") }
    }
}

/// The options object. `undefined` and `null` mean "all defaults".
pub struct Options {
    ignore: String,
    width: Width,
}

/// # Safety
/// `env` and `object` must be valid Node-API handles, and `object` must be an object.
unsafe fn property(
    env: sys::napi_env,
    object: sys::napi_value,
    name: &std::ffi::CStr,
) -> Result<Option<sys::napi_value>> {
    let mut value = std::ptr::null_mut();
    napi::check_status!(unsafe {
        sys::napi_get_named_property(env, object, name.as_ptr(), &mut value)
    })?;
    Ok((type_of!(env, value)? != ValueType::Undefined).then_some(value))
}

/// # Safety
/// Same as [`property`].
unsafe fn flag(
    env: sys::napi_env,
    object: sys::napi_value,
    name: &std::ffi::CStr,
    default: bool,
) -> Result<bool> {
    let Some(value) = (unsafe { property(env, object, name)? }) else {
        return Ok(default);
    };
    if type_of!(env, value)? != ValueType::Boolean {
        return Err(type_error(
            env,
            &format!("`{}` must be a boolean", name.to_string_lossy()),
        ));
    }
    unsafe { bool::from_napi_value(env, value) }
}

impl FromNapiValue for Options {
    unsafe fn from_napi_value(env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
        let mut options = Options {
            ignore: String::new(),
            width: Width::default(),
        };
        let mut is_array = false;
        napi::check_status!(unsafe { sys::napi_is_array(env, value, &mut is_array) })?;
        match type_of!(env, value)? {
            ValueType::Undefined | ValueType::Null => return Ok(options),
            ValueType::Object if !is_array => {}
            _ => {
                return Err(type_error(
                    env,
                    "`options` must be an object, for example { ignore: \"あ\" }",
                ));
            }
        }
        unsafe {
            if let Some(ignore) = property(env, value, c"ignore")? {
                options.ignore = Text::read(env, ignore, "ignore")?.0;
            }
            options.width = Width {
                kana: flag(env, value, c"kana", options.width.kana)?,
                ascii: flag(env, value, c"ascii", options.width.ascii)?,
                digit: flag(env, value, c"digit", options.width.digit)?,
            };
        }
        Ok(options)
    }
}

/// The normalization form; `undefined` means NFKC.
pub struct Mode(NormalizeMode);

impl FromNapiValue for Mode {
    unsafe fn from_napi_value(env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
        if type_of!(env, value)? == ValueType::Undefined {
            return Ok(Mode(NormalizeMode::Nfkc));
        }
        let mode = unsafe { Text::read(env, value, "mode")? };
        Ok(Mode(match mode.0.as_str() {
            "NFC" => NormalizeMode::Nfc,
            "NFD" => NormalizeMode::Nfd,
            "NFKC" => NormalizeMode::Nfkc,
            "NFKD" => NormalizeMode::Nfkd,
            _ => {
                // RangeError, like String.prototype.normalize.
                Env::from_raw(env).throw_range_error("invalid normalization form", None)?;
                return Err(Error::from_status(Status::PendingException));
            }
        }))
    }
}

// The two interfaces below only generate the TypeScript types. `Options` reads the values.

/// Options of `hira2kata`, `hira2hkata`, `kata2hira` and `enlarge_smallkana`.
#[napi(object, object_from_js = false)]
pub struct IgnoreOptions {
    /// Characters to leave unchanged. A character that is not in the conversion table is
    /// skipped (jaconv raises `KeyError`).
    pub ignore: Option<String>,
}

/// Options of `h2z`, `z2h` and their aliases.
#[napi(object, object_from_js = false)]
pub struct WidthOptions {
    /// Characters to leave unchanged. A character that is not in the conversion table is
    /// skipped (jaconv raises `KeyError`).
    pub ignore: Option<String>,
    /// Convert kana. Default: `true`.
    pub kana: Option<bool>,
    /// Convert ASCII letters and symbols. Default: `false`.
    pub ascii: Option<bool>,
    /// Convert digits. Default: `false`.
    pub digit: Option<bool>,
}

macro_rules! ignore_fn {
    ($name:ident, $js:literal, $doc:literal) => {
        #[doc = $doc]
        #[napi(js_name = $js, ts_args_type = "text: string, options?: IgnoreOptions")]
        pub fn $name(text: Text, options: Options) -> String {
            jaconv::$name(&text.0, &options.ignore)
        }
    };
}

macro_rules! width_fn {
    ($name:ident, $js:literal, $core:path, $doc:literal) => {
        #[doc = $doc]
        #[napi(js_name = $js, ts_args_type = "text: string, options?: WidthOptions")]
        pub fn $name(text: Text, options: Options) -> String {
            $core(&text.0, &options.ignore, options.width)
        }
    };
}

macro_rules! text_fn {
    ($name:ident, $js:literal, $doc:literal) => {
        #[doc = $doc]
        #[napi(js_name = $js, ts_args_type = "text: string")]
        pub fn $name(text: Text) -> String {
            jaconv::$name(&text.0)
        }
    };
}

ignore_fn!(
    hira2kata,
    "hira2kata",
    "Convert hiragana to full-width katakana."
);
ignore_fn!(
    hira2hkata,
    "hira2hkata",
    "Convert hiragana to half-width katakana."
);
ignore_fn!(
    kata2hira,
    "kata2hira",
    "Convert full-width katakana to hiragana."
);
ignore_fn!(
    enlarge_smallkana,
    "enlarge_smallkana",
    "Convert small kana to normal-size kana (ゃ -> や, ッ -> ツ, ヶ -> ケ)."
);

width_fn!(
    h2z,
    "h2z",
    jaconv::h2z,
    "Convert half-width (hankaku) characters to full-width (zenkaku)."
);
width_fn!(han2zen, "han2zen", jaconv::h2z, "Alias of `h2z`.");
width_fn!(
    hankaku2zenkaku,
    "hankaku2zenkaku",
    jaconv::h2z,
    "Alias of `h2z`."
);
width_fn!(
    z2h,
    "z2h",
    jaconv::z2h,
    "Convert full-width (zenkaku) characters to half-width (hankaku)."
);
width_fn!(zen2han, "zen2han", jaconv::z2h, "Alias of `z2h`.");
width_fn!(
    zenkaku2hankaku,
    "zenkaku2hankaku",
    jaconv::z2h,
    "Alias of `z2h`."
);

/// Replace wave dashes, hyphens and quotes, then apply Unicode normalization.
///
/// `mode` defaults to `'NFKC'`. Anything but the four forms throws a `RangeError`.
#[napi(ts_args_type = "text: string, mode?: 'NFC' | 'NFD' | 'NFKC' | 'NFKD'")]
pub fn normalize(text: Text, mode: Mode) -> String {
    jaconv::normalize(&text.0, mode.0)
}

text_fn!(
    kana2alphabet,
    "kana2alphabet",
    "Convert hiragana to Roman-input-style alphabet (まみさん -> mamisan)."
);
text_fn!(
    kata2alphabet,
    "kata2alphabet",
    "Convert katakana to Roman-input-style alphabet (マミサン -> mamisan)."
);
text_fn!(
    alphabet2kana,
    "alphabet2kana",
    "Convert Roman-input-style alphabet to hiragana (mamisan -> まみさん)."
);
text_fn!(
    alphabet2kata,
    "alphabet2kata",
    "Convert Roman-input-style alphabet to katakana (mamisan -> マミサン)."
);
text_fn!(
    hiragana2julius,
    "hiragana2julius",
    "Convert hiragana to Julius's phoneme format (てんき -> t e N k i)."
);

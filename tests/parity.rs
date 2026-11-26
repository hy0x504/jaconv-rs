//! Parity tests: every case in tests/fixtures/*.json was produced by running
//! upstream Python jaconv 0.5.0. The Rust output must match exactly.
//!
//! Run one function at a time while porting:
//!     cargo test --test parity hira2kata

use jaconv::*;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Case {
    input: String,
    #[serde(default)]
    args: HashMap<String, Value>,
    expected: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

fn load(name: &str) -> Vec<Case> {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&raw).unwrap()
}

fn ignore(c: &Case) -> &str {
    c.args.get("ignore").and_then(Value::as_str).unwrap_or("")
}

fn width(c: &Case) -> Width {
    let flag = |k: &str, d: bool| c.args.get(k).and_then(Value::as_bool).unwrap_or(d);
    let d = Width::default();
    Width { kana: flag("kana", d.kana), ascii: flag("ascii", d.ascii), digit: flag("digit", d.digit) }
}

/// Runs `f` on every non-error case and reports up to 10 mismatches.
fn check(name: &str, f: impl Fn(&Case) -> String) {
    let cases = load(name);
    let mut fails = Vec::new();
    let mut ran = 0;
    for c in &cases {
        if c.error.is_some() {
            continue; // upstream raised (KeyError on unknown ignore char)
        }
        ran += 1;
        let got = f(c);
        let want = c.expected.as_deref().unwrap();
        if got != want {
            fails.push(format!("  input={:?} args={:?}\n    want={:?}\n    got ={:?}", c.input, c.args, want, got));
        }
    }
    if !fails.is_empty() {
        let n = fails.len();
        fails.truncate(10);
        panic!("{name}: {n}/{ran} mismatches\n{}", fails.join("\n"));
    }
}

#[test] fn hira2kata_parity() { check("hira2kata", |c| hira2kata(&c.input, ignore(c))) }
#[test] fn hira2hkata_parity() { check("hira2hkata", |c| hira2hkata(&c.input, ignore(c))) }
#[test] fn kata2hira_parity() { check("kata2hira", |c| kata2hira(&c.input, ignore(c))) }
#[test] fn enlarge_smallkana_parity() { check("enlarge_smallkana", |c| enlarge_smallkana(&c.input, ignore(c))) }
#[test] fn h2z_parity() { check("h2z", |c| h2z(&c.input, ignore(c), width(c))) }
#[test] fn z2h_parity() { check("z2h", |c| z2h(&c.input, ignore(c), width(c))) }
#[test]
fn normalize_parity() {
    check("normalize", |c| {
        let mode = match c.args["mode"].as_str().unwrap() {
            "NFC" => NormalizeMode::Nfc,
            "NFD" => NormalizeMode::Nfd,
            "NFKC" => NormalizeMode::Nfkc,
            _ => NormalizeMode::Nfkd,
        };
        normalize(&c.input, mode)
    })
}
#[test] fn kana2alphabet_parity() { check("kana2alphabet", |c| kana2alphabet(&c.input)) }
#[test] fn kata2alphabet_parity() { check("kata2alphabet", |c| kata2alphabet(&c.input)) }
#[test] fn alphabet2kana_parity() { check("alphabet2kana", |c| alphabet2kana(&c.input)) }
#[test] fn alphabet2kata_parity() { check("alphabet2kata", |c| alphabet2kata(&c.input)) }
#[test] fn hiragana2julius_parity() { check("hiragana2julius", |c| hiragana2julius(&c.input)) }

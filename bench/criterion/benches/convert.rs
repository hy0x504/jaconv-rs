//! criterion benchmarks for the 12 core functions on short / medium / long inputs.
//!
//! Inputs are read from target/bench-inputs at the repository root (generate them
//! first with `python3 -I bench/gen_inputs.py`). See bench/README.md.

use std::time::Duration;

use criterion::{BenchmarkId, Criterion, SamplingMode, Throughput, criterion_group, criterion_main};
use jaconv::*;

const SIZES: [&str; 3] = ["short", "medium", "long"];

fn input(name: &str, size: &str) -> String {
    let path = format!("{}/../../target/bench-inputs/{name}-{size}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}\nrun `python3 -I bench/gen_inputs.py` first"))
}

/// Every function is called with the same defaults as the Python benchmark.
fn functions() -> Vec<(&'static str, fn(&str) -> String)> {
    vec![
        ("hira2kata", |s| hira2kata(s, "")),
        ("hira2hkata", |s| hira2hkata(s, "")),
        ("kata2hira", |s| kata2hira(s, "")),
        ("enlarge_smallkana", |s| enlarge_smallkana(s, "")),
        ("h2z", |s| h2z(s, "", Width::default())),
        ("z2h", |s| z2h(s, "", Width::default())),
        ("normalize", |s| normalize(s, NormalizeMode::Nfkc)),
        ("kana2alphabet", kana2alphabet),
        ("kata2alphabet", kata2alphabet),
        ("alphabet2kana", alphabet2kana),
        ("alphabet2kata", alphabet2kata),
        ("hiragana2julius", hiragana2julius),
    ]
}

fn bench(c: &mut Criterion) {
    for (name, f) in functions() {
        let mut group = c.benchmark_group(name);
        for size in SIZES {
            let text = input(name, size);
            if size == "long" {
                // ~1 MB inputs: fewer, flat samples so slow functions still finish.
                group.sample_size(10).sampling_mode(SamplingMode::Flat).measurement_time(Duration::from_secs(10));
            } else {
                group.sample_size(100).sampling_mode(SamplingMode::Auto).measurement_time(Duration::from_secs(5));
            }
            group.throughput(Throughput::Bytes(text.len() as u64));
            group.bench_with_input(BenchmarkId::from_parameter(size), &text, |b, t| b.iter(|| f(std::hint::black_box(t))));
        }
        group.finish();
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);

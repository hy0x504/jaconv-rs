//! Times upstream alphabet2kana's replace chain in Rust, the way the straight port
//! (commit 150ba4d, `replace_all` in src/lib.rs) ran it: for each pair in order,
//! `contains`, then `replace` if it matched.
//!
//! Usage (from the repository root; see bench/README.md):
//!   cargo run --release --manifest-path bench/replace-chain/Cargo.toml -- \
//!       target/bench-inputs/alphabet2kana-long.txt target/replace-pairs.tsv 7
//!
//! The pairs file comes from `bench/python/profile_upstream.py --pairs-out`.
//! The input is lowercased first (upstream calls `str.lower()`; the inputs are
//! ASCII-only before the chain, so `to_lowercase` gives the same text).
//! Each pair is timed on its own; the median over the runs is reported, split
//! into pairs that matched ("hit") and pairs that did not ("miss"), as in
//! profile_upstream.py.

use std::hint::black_box;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: replace-chain INPUT PAIRS.tsv [RUNS]");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[1])
        .expect("read input")
        .to_lowercase();
    let pairs: Vec<(String, String)> = std::fs::read_to_string(&args[2])
        .expect("read pairs")
        .lines()
        .map(|l| {
            let (a, b) = l.split_once('\t').expect("tab-separated pair");
            (a.to_owned(), b.to_owned())
        })
        .collect();
    let runs: usize = args.get(3).map_or(7, |s| s.parse().expect("RUNS"));

    // Warm-up.
    black_box(chain(&text, &pairs, &mut Vec::new()));

    let mut per_run: Vec<Vec<(f64, bool)>> = Vec::with_capacity(runs);
    let mut whole: Vec<f64> = Vec::with_capacity(runs);
    for _ in 0..runs {
        let mut rec = Vec::with_capacity(pairs.len());
        black_box(chain(&text, &pairs, &mut rec));
        per_run.push(rec);
        let start = Instant::now();
        black_box(chain_untimed(&text, &pairs));
        whole.push(start.elapsed().as_secs_f64());
    }

    let (mut hit_s, mut miss_s, mut hits) = (0.0, 0.0, 0);
    for i in 0..pairs.len() {
        let t = median(per_run.iter().map(|r| r[i].0).collect());
        if per_run[0][i].1 {
            hit_s += t;
            hits += 1;
        } else {
            miss_s += t;
        }
    }
    println!(
        "input={} bytes={} runs={} pairs={} hits={} misses={}",
        args[1],
        text.len(),
        runs,
        pairs.len(),
        hits,
        pairs.len() - hits
    );
    println!(
        "chain (untimed stages) {:.1} µs; staged: hit {:.1} µs, miss {:.1} µs, total {:.1} µs",
        median(whole) * 1e6,
        hit_s * 1e6,
        miss_s * 1e6,
        (hit_s + miss_s) * 1e6
    );
}

fn chain(text: &str, pairs: &[(String, String)], rec: &mut Vec<(f64, bool)>) -> String {
    let mut s = text.to_owned();
    for (from, to) in pairs {
        let start = Instant::now();
        let hit = s.contains(from.as_str());
        if hit {
            s = s.replace(from.as_str(), to);
        }
        rec.push((start.elapsed().as_secs_f64(), hit));
    }
    s
}

fn chain_untimed(text: &str, pairs: &[(String, String)]) -> String {
    let mut s = text.to_owned();
    for (from, to) in pairs {
        if s.contains(from.as_str()) {
            s = s.replace(from.as_str(), to);
        }
    }
    s
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

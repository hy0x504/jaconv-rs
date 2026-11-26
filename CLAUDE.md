# jaconv-rs

Rust port of Python jaconv 0.5.0. Output must be **byte-for-byte identical** to upstream.

## Role: implementer

- Claude implements the port. Byte-for-byte parity with upstream output is the top priority.
- Implement one function at a time; commit once `cargo test --test parity <fn>` passes.
- Port upstream's replace chains in the same order. Optimize only after every function passes parity.

## Commands

- `cargo test --test parity` — all parity tests
- `cargo test --test parity <fn>` — one function (e.g. `kata2hira`)
- `cargo package --list` — check what ships to crates.io

## Rules

- Parity first: port upstream's ordered `str.replace` chains in the same order. Optimize only after
  parity passes, and only if `tests/parity.rs` still passes.
- `src/tables.rs` and `tests/fixtures/*.json` are generated. Never edit by hand. Regenerate with:
  - `python3 -I tools/gen_tables.py ../jaconv > src/tables.rs`
  - `python3 -I tools/gen_fixtures.py ../jaconv tests/fixtures`
- Intentional difference: unknown chars in `ignore` are skipped (upstream raises KeyError);
  fixture cases marked `"error"` are skipped by the tests.
- No new runtime dependencies without asking. Keep the public API close to jaconv's names.

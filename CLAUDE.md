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
- Python bindings (`bindings/python`, Python >= 3.11; needs `maturin>=1.9.4,<2` and `pytest`):
  - `maturin build --release -m bindings/python/Cargo.toml --out dist`
  - `pip install --no-index --find-links dist jaconv-rs`
  - `pytest bindings/python/tests` — fixture parity, API compatibility, and upstream's
    `test_jaconv.py` (set `JACONV_UPSTREAM` to a jaconv checkout; default `../jaconv`)
- Node bindings (`bindings/node`, Node.js >= 22, Rust >= 1.88; the core crate stays at 1.85).
  Run in `bindings/node`:
  - `npm ci && npm run build` — writes `index.js`, `index.d.ts` and `*.node` (generated, not committed)
  - `npm test` — fixture parity, API and type tests
- Benchmarks (`bench/`; details in `bench/README.md`). Don't run the Python and Rust ones at the same time:
  - `python3 -I bench/gen_inputs.py` — inputs into `target/bench-inputs`
  - `python bench/python/bench.py` — jaconv vs jaconv_rs from Python (both installed);
    `--rs-only` reuses jaconv times from `bench/results/`
  - `cargo bench --manifest-path bench/criterion/Cargo.toml` then
    `python3 -I bench/summarize_criterion.py` — criterion, a standalone crate
- Release: pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`, which publishes to PyPI, then
  crates.io, then npm (Trusted Publishing). The owner creates and pushes tags; never push tags, run
  `cargo publish`, or upload to PyPI yourself. Never run `npm publish`, `npm deprecate` or
  `npm trust` either. Keep `Cargo.toml`, `bindings/python/Cargo.toml`, `bindings/node/Cargo.toml`
  and `bindings/node/package.json` at the same version. Trusted Publishing
  settings: "Releasing" in `README.md`.
- GitHub rulesets (no bypass, the owner included): `main` and `dev` can't be deleted or
  force-pushed; `v*` tags can't be deleted or moved. So undo a bad commit with a revert, and fix a
  bad release with a new version, never by re-tagging.
- CI: `test.yml` runs everything on pushes to `dev`, fewer macOS jobs on pull requests, and nothing on
  pushes to `main`. Before tagging, check that the commit's run on `dev` ended in `success`:
  `gh run list --workflow test --branch dev --commit "$(git rev-parse main)"`. If a macOS job failed
  without starting ("not acquired by Runner"), use `gh run rerun <run-id> --failed`.
- CI: `test.yml` skips changes to documents only (`paths-ignore`). Don't make its jobs required status
  checks as is: a workflow skipped by a path filter leaves them pending, which blocks the merge.
  First replace `paths-ignore` with a job-level `if` (a job skipped that way counts as passed).

## Rules

- Parity first: port upstream's ordered `str.replace` chains in the same order. Optimize only after
  parity passes, and only if `tests/parity.rs` still passes.
- `src/tables.rs` and `tests/fixtures/*.json` are generated. Never edit by hand. Regenerate with:
  - `python3 -I tools/gen_tables.py ../jaconv > src/tables.rs`
  - `python3 -I tools/gen_fixtures.py ../jaconv tests/fixtures`
- Intentional difference: unknown chars in `ignore` are skipped (upstream raises KeyError);
  fixture cases marked `"error"` are skipped by the tests.
- Docs for users and contributors (such as the release steps) live in the repository. The owner's
  personal work notes and drafts go in gitignored places such as `NOTES.md`; never commit them.
- No new runtime dependencies without asking. Keep the public API close to jaconv's names.

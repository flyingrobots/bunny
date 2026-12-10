# Receipt: Serde Json Advisories

Task:
Move `serde_json` in `Cargo.lock` from 1.0.150 to 1.0.157 so that `cargo deny check` stops failing on RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659 (flyingrobots/bunny#524). A lockfile change only: no manifest, source, `deny.toml` or gate changes.

Files read:
- `docs/PROCESS.md`
- `CONTRIBUTING.md`
- `.repo-respect/README.md`
- `.github/workflows/code-dojo.yml`
- `deny.toml`
- `rust-toolchain.toml`
- `Cargo.toml`
- `Cargo.lock`
- `crates/bunny-gpu/Cargo.toml`
- `crates/bunny-wesley/Cargo.toml`
- `xtask/src/repo_respect.rs`
- `xtask/src/code_dojo.rs` (the full gate's command list and the commit subject rule)
- `CHANGELOG.md`

Files edited:
- `Cargo.lock`
- `CHANGELOG.md`
- `.repo-respect/receipts/2026-12-10-serde-json-advisories.md`

Topic docs:
None - no behaviour or contract of a Bunny crate changes, so no topic chapter describes this.

Generated artifacts:
None. `cargo run --locked -p xtask -- code-dojo-generated` reports the generated contract artifacts still match `bunny-wesley` with the new lockfile.

Checks run:
- `cargo update -p serde_json` (changed one package: `serde_json` 1.0.150 to 1.0.157)
- `cargo run --locked -p xtask -- code-dojo-generated`
- `cargo run --locked -p xtask -- code-dojo-rust --all`
- `cargo run --locked -p xtask -- topic-docs`
- `cargo test --locked --workspace --all-targets --all-features`
- `cargo test --locked --workspace --doc --all-features`
- All of the above ran locally on Rust 1.100.1, not the pinned 1.96.0.
- `cargo run --locked -p xtask -- code-dojo-commit-msg <message file>` and `cargo run --locked -p xtask -- repo-respect check --staged`
- `cargo run --locked -p xtask -- code-dojo-pre-commit`: every step through `cargo fmt --all -- --check` passed; the Clippy step failed on `crates/bunny-perf/src/memory.rs:57` with `clippy::chunks_exact_to_as_chunks`, a lint of the local Clippy 1.100 in a file this change does not touch. The pinned 1.96.0 Clippy is the judge, in CI.
- Not run locally: `cargo deny check` (cargo-deny is not installed on this machine) and the WebAssembly steps. CI on the pull request is the evidence for those and for Clippy.

Known risks:
- `serde_json` 1.0.157 turns on its optional `foldhash` dependency under its `preserve_order` feature. In this workspace `wesley-core` (a dependency of `bunny-wesley` alone) is what enables `preserve_order`, so the new edge is active in builds that include it: `bunny-wesley` and workspace-wide builds, where Cargo unifies features. It is not active where `serde_json` comes in only through the `wasm-bindgen-test` development dependency of a core crate built alone, such as `wasm-pack test --node crates/bunny-num`. `foldhash` 0.2.0 was already in the lockfile through `hashbrown` 0.16.1.
- `serde_json` 1.0.157 declares `rust-version` 1.71, below the pinned 1.96.0. The local runs used 1.100.1, so CI is the first build on the pinned toolchain.
- The yanked `pin-project-lite` 0.2.17 warning stays: it is out of scope in flyingrobots/bunny#524 and does not fail the gate.

Human reviewer:
@flyingrobots

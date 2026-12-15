# Receipt: Numerical Contract RFC

Task:
Record a read-only inventory of numerical policy across eleven repositories (`0007`) and the ratified numerical contract (`0008`, ratified with amendments A1–A4 and open-question resolutions Q1–Q11 by James Ross on 2026-12-14, recording flyingrobots/bunny#519). Documents only: no code, wire format, schema, fixture, living reference or topic test plan changes.

Files read:
- `docs/NUMERIC_CONSTITUTION.md`, `docs/PROCESS.md`, `docs/README.md`, `CONTRIBUTING.md`, `CODE_STANDARDS.md` (Rules 0 and 2, serialization), `.repo-respect/README.md`
- `docs/design/0003-bunny-q32-32-numeric-profile.md`, `docs/design/0006-ray-aabb-slab-overflow.md`
- `docs/topics/ascii-ply/README.md` (the conversion rule), `docs/topics/no-std/README.md`, `docs/topics/deterministic-contract-profile/README.md`, `docs/topics/fixed-point-rounding/test-plan.md`, `docs/topics/angle-trigonometry/README.md`, `docs/MATH_GEOMETRY_CAPABILITY_MAP.md` (by search)
- `Cargo.toml`, `rust-toolchain.toml`, `crates/bunny-num/Cargo.toml`, `crates/bunny-num/src/lib.rs`, `crates/bunny-num/src/fixed_q32_32/conversions.rs` (signatures), `crates/bunny-num/tests/determinism.rs`, `crates/bunny-wesley/Cargo.toml`, `crates/bunny-wesley/src/profile.rs`
- Other repositories at the commits listed in Table 1 of the inventory, read with `git grep` and `git show` only.

Files edited:
- `docs/design/0007-numerical-policy-inventory.md` (new)
- `docs/design/0008-numerical-contract.md` (new; updated 2026-12-14 with ratification rulings D1–D14, amendments A1–A4, and Q1–Q11 resolutions)
- `.repo-respect/receipts/2026-12-10-numerical-contract-rfc.md` (new; updated 2026-12-14)
- `.github/ISSUE_TEMPLATE/` (new; now aligned with `origin/main` after merge)

Topic docs:
None - both documents are proposal-era records under `docs/design/`. No living topic chapter or test plan may describe this behaviour until it is implemented, so none is changed.

Generated artifacts:
None.

Checks run:
- `npx --yes markdownlint-cli2@0.18.1 docs/design/0007-numerical-policy-inventory.md docs/design/0008-numerical-contract.md` (0 errors)
- `wide-md --check docs/design/0007-numerical-policy-inventory.md docs/design/0008-numerical-contract.md` (0 would change)
- `git diff --cached --check`
- `cargo run --locked -p xtask -- topic-docs`
- `cargo run --locked -p xtask -- repo-respect check --staged`
- Not run: `cargo run --locked -p xtask -- code-dojo --all`. The change is Markdown only; the full gate is left to CI.

Known risks:
- The inventory describes other repositories at fixed commits and was not checked by running their tests. Entries marked Delegate-read or Inferred need confirmation before anyone relies on them.
- The bit patterns in the seed vector table of the contract were computed with CPython, not by Bunny code; flyingrobots/bunny#520 will pin them as executable Rust tests.
- Q9 (`bunny.q32_32.checked/v1` equivalence between v0.6.0 and v0.7.1) is provisionally supported by source inspection only; executable verification is deferred to `bunny.q32_32.checked/v1` adoption per amendment A4.

Human reviewer:
@flyingrobots

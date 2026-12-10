# Receipt: Numerical Contract RFC

Task:
Record a read-only inventory of numerical policy across eleven repositories and a draft proposal that Bunny own a versioned family of numerical profiles, with a narrow first deliverable (lossless literal parsing and a finite binary64 profile) that flyingrobots/wesley#1031 needs. Documents only. Nothing is ratified, and no code, wire format, schema, fixture, living reference or topic test plan changes.

Files read:
- `docs/NUMERIC_CONSTITUTION.md`, `docs/PROCESS.md`, `docs/README.md`, `CONTRIBUTING.md`, `CODE_STANDARDS.md` (Rules 0 and 2, serialization), `.repo-respect/README.md`
- `docs/design/0003-bunny-q32-32-numeric-profile.md`, `docs/design/0006-ray-aabb-slab-overflow.md`
- `docs/topics/ascii-ply/README.md` (the conversion rule), `docs/topics/no-std/README.md`, `docs/topics/deterministic-contract-profile/README.md`, `docs/topics/fixed-point-rounding/test-plan.md`, `docs/topics/angle-trigonometry/README.md`, `docs/MATH_GEOMETRY_CAPABILITY_MAP.md` (by search)
- `Cargo.toml`, `rust-toolchain.toml`, `crates/bunny-num/Cargo.toml`, `crates/bunny-num/src/lib.rs`, `crates/bunny-num/src/fixed_q32_32/conversions.rs` (signatures), `crates/bunny-num/tests/determinism.rs`, `crates/bunny-wesley/Cargo.toml`, `crates/bunny-wesley/src/profile.rs`
- Other repositories at the commits listed in Table 1 of the inventory, read with `git grep` and `git show` only.

Files edited:
- `docs/design/0007-numerical-policy-inventory.md` (new)
- `docs/design/0008-numerical-contract.md` (new)
- `.repo-respect/receipts/2026-12-10-numerical-contract-rfc.md` (new)
- `.github/ISSUE_TEMPLATE/` (new): the seven canonical `issue-dag/2` issue templates and `config.yml`, copied from the Taskalisk skill with `OWNER/REPO` replaced by `flyingrobots/bunny`. The repository had no issue templates.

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
- The bit patterns in the seed vector table of the proposal were computed with CPython, not by Bunny code.
- The issue templates name labels that this repository does not have (`lane:inbox`, `type:bug`, `type:enhancement`, `type:spike`), which GitHub drops silently, and refer to an `AGENTS.md` that this repository does not have. They are copied unchanged so they do not fork the canonical text.
- Agent-written and not yet human-reviewed.

Human reviewer:
@flyingrobots

# Receipt: Binary64 Finite

Task:
Implement `flyingrobots/bunny#520` (`bunny.binary64.finite/v1`): bounded lossless decimal literal parsing, exact rational classification, finite binary64 value domain with bit equality and total order, three v1 conversion policies (`Exact`, `RoundNearestTiesEven`, `ExactIntegralOtherwiseRound`), integer-only conversion and policy-aware canonical formatting (Closure, Round-trip, Uniqueness, Idempotence), language-neutral JSON Lines conformance corpus shipped in `bunny-num`, `bunny-num` MSRV `1.88` with permanent CI gate, and living documentation updates (`docs/topics/finite-binary64/`, `docs/NUMERIC_CONSTITUTION.md`, `CODE_STANDARDS.md` Rule 2, `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`, `docs/README.md`, `README.md`, `CHANGELOG.md`).

Files read:
- `docs/design/0008-numerical-contract.md` (ratified in `flyingrobots/bunny#519`)
- `AGENTS.md`
- `CODE_STANDARDS.md`
- `docs/NUMERIC_CONSTITUTION.md`
- `docs/README.md`
- `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`
- `docs/topics/fixed-point-rounding/test-plan.md`
- `README.md`
- `CHANGELOG.md`
- `.github/workflows/code-dojo.yml`
- `crates/bunny-num/Cargo.toml`
- `crates/bunny-num/src/lib.rs`
- `crates/bunny-num/tests/tie_rounding_tests.rs`
- `xtask/src/topic_docs.rs`
- `xtask/src/code_dojo.rs`

Files edited:
- `.github/workflows/code-dojo.yml`
- `CHANGELOG.md`
- `CODE_STANDARDS.md`
- `README.md`
- `crates/bunny-num/Cargo.toml`
- `crates/bunny-num/corpus/binary64_finite_v1.jsonl`
- `crates/bunny-num/src/binary64_finite/bigint.rs`
- `crates/bunny-num/src/binary64_finite/convert.rs`
- `crates/bunny-num/src/binary64_finite/dragon4.rs`
- `crates/bunny-num/src/binary64_finite/format.rs`
- `crates/bunny-num/src/binary64_finite/literal.rs`
- `crates/bunny-num/src/binary64_finite/mod.rs`
- `crates/bunny-num/src/lib.rs`
- `crates/bunny-num/tests/binary64_finite_tests.rs`
- `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`
- `docs/NUMERIC_CONSTITUTION.md`
- `docs/README.md`
- `docs/topics/finite-binary64/README.md`
- `docs/topics/finite-binary64/test-plan.md`

Topic docs:
- `docs/topics/finite-binary64/README.md`
- `docs/topics/finite-binary64/test-plan.md`
- `docs/README.md`
- `docs/NUMERIC_CONSTITUTION.md`
- `CODE_STANDARDS.md`
- `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`

Generated artifacts:
None (JSON Lines conformance corpus is hand-specified and oracle-verified via Python exact `Fraction` arithmetic).

Checks run:
- `cargo run --locked -p xtask -- topic-docs`
- `cargo run --locked -p xtask -- code-dojo --all`
- `rustup run 1.88.0 cargo check -p bunny-num`
- `rustup run 1.88.0 cargo check -p bunny-num --no-default-features`
- `rustup run 1.88.0 cargo test -p bunny-num`
- Unpacked `cargo package -p bunny-num --no-verify` verified on Rust `1.88.0` (`check`, `check --no-default-features`, `test`)
- `cargo run --locked -p xtask -- repo-respect check --branch`

Known risks:
- Integer-only decimal-to-binary64 conversion and Dragon4 shortest-round-trip formatting could diverge on edge cases if not covered by differential tests; mitigated by 144 Python `Fraction`-verified corpus rows, explicit normal/subnormal/sticky-digit tie tests, 4,000 differential tests against `core` `str::parse::<f64>`, and 513 random finite bit-pattern round-trip/closure/idempotence tests across all three policies.

Human reviewer:
James Ross (`flyingrobots`)

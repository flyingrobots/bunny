# 0007 — Numerical policy inventory across the ecosystem

Status: research record, dated 2026-12-09. It supports the draft proposal [0008 — Numerical contract](0008-numerical-contract.md) and a planning container proposed with it (not yet created when this was written). Agent-written and not yet human-reviewed. It records what other repositories did at the commits in Table 1; it is not a current reference for any of them, and each repository's own documents remain the authority for its behaviour.

## Answer first

No two repositories apply the same numerical rules, and only Bunny, Parley-vous and Ambyte's fixed-point wrapper state rules that their tests then pin. The owner's recollection of existing policy is accurate for Parley-vous, partly accurate for Echo and Ambyte, and inaccurate for Edict, Reader and Wesley's default branch. Five findings matter most for the proposal:

1. **Bunny has no binary64 and no profile identifier for Q32.32.** `bunny-num` 0.7.1 is fixed-point with an `f32` boundary. The identifier `bunny.q32_32.checked/v1` is minted in Ambyte, not in Bunny.
2. **Bunny's code standard bans native float in canonical math.** A Bunny-owned binary64 profile needs an explicit place in that standard.
3. **Wesley's default branch has no numeric policy for schema defaults.** Pull request flyingrobots/wesley#1101 refuses precision loss only for integer spellings and still rounds `9007199254740993.0` and `1e-400`, which the owner's ruling refuses.
4. **Signed zero is treated four ways**: preserved (the owner's ruling for GraphQL `Float`), refused (Parley-vous integer fields, Continuum's proposed observer contract), collapsed to `+0.0` (Echo's `F32Scalar` and little-endian codec), and collapsed to integer `0` (Echo's canonical CBOR, Bunny's decimal rule).
5. **"JS-ABI" has no home under that name.** Its framing crate was deleted from Echo; what remains is `docs/spec/js-cbor-mapping.md` and the `echo-wasm-abi` crate.

The rest of this record gives the method, then one section per repository, then the inconsistencies and the comparison with the owner's recollection.

## Method and limits

Every repository was read at the tip of `origin/main` with `git grep` and `git show`; no branch was switched, nothing was fetched or modified, and **no test, build or command of any inventoried repository was run**. "A test exists" below means a test with that name is present at the cited path, not that it passes. Table 1 lists the commits.

| Repository | Commit read | Local checkout state |
| --- | --- | --- |
| flyingrobots/bunny | `b0d82a4d214b103b15f093fee4f0677787dfb621` | local `main` 69 commits behind; `origin/main` read |
| flyingrobots/wesley | `713a6cd0eee2cf7679d3d77de7baad80008f1822` | local `main` differs; `origin/main` read. PR #1101 head `4e45dddacf9a3dd4eaacfad287952a3cdfa63080` |
| ambyte-lang/ambyte | `4f88f5b10bf61fdc9524a66f780646948d2a418a` | checkout on another branch; `origin/main` read |
| flyingrobots/edict | `3f81f759e921a69b04fe8cf8e62e62f8f3dc7b7e` | at `origin/main` |
| flyingrobots/echo | `d35b68a24e35fa89bec46b2b88e59d343d1e457e` | at `origin/main` |
| flyingrobots/echo-scalar | `fac0f13e75e01913c13403f308d45e2a7ad34dc1` | at `origin/main` |
| flyingrobots/echo-vector | `e2434bb0ed211044797be5b5a7e78ed7a6ba3963` | at `origin/main` |
| flyingrobots/echo-geom | `7d80872b5170ae6f3beda8637026c0ac8235deb3` | at `origin/main` |
| flyingrobots/parley-vous | `d265b1a5841fcdc74e376c9a9ddb8ec964dd7230` | at `origin/main` |
| flyingrobots/reader | `edbc4fb318a0cb3d1046d6db502ce7579d9daffa` | at `origin/main` |
| flyingrobots/continuum | `c1b4c27639a7ae9caa46238106ded56f64da9e7b` | at `origin/main` |

_Table 1. The commits this inventory describes. A citation of the form `path:line` is a line of the named repository at its commit in this table._

Each entry carries one of three labels. **Verified** means the drafting agent read the cited line itself. **Delegate-read** means a read-only search agent read the cited line and reported it, and the drafting agent did not re-read it; treat these as leads to confirm before relying on them. **Inferred** means a conclusion from reading code that no test exercises. Searches were by keyword (float, `f64`, binary64, fixed-point, Q32.32, rounding, ties-to-even, NaN, signed zero, overflow, canonical CBOR and JSON, BigInt, safe integer, precision); a rule phrased without those words can have been missed. Not read: test bodies in most repositories, TypeScript and Python packages beyond keyword search, `git-warp`, `warp-ttd`, Graft and other consumers outside the list the owner gave.

## Bunny

Bunny states a fixed-point law and pins it with tests, and has nothing for binary64, exact integers, exact decimals or a lossless literal form. All entries in this section are **Verified**.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Stated policy | "This document defines the arithmetic law for Bunny's canonical fixed-point math." Signed two's-complement `i64` raw, value `raw / 2^32`; default rounding ties-to-even; every operation declares Checked, Saturating or Proven-infallible; division by zero "must not panic"; equality and ordering compare raw values, with no epsilon. | `docs/NUMERIC_CONSTITUTION.md:3`, `:43-47`, `:62-71`, `:91-121`, `:163-173`, `:186-190` |
| Float rule | "Native `f32` and `f64` values are permitted only as boundary convenience formats"; float arithmetic operators and methods are banned in canonical math; "DTO float formats are lossy boundary formats and must not be used as canonical snapshots." | `CODE_STANDARDS.md:59-71`, `:217` |
| Published crate | `bunny-num` 0.7.1 is the newest version on crates.io (registry API, read 2026-12-09). It has no dependencies; one dev-dependency, `wasm-bindgen-test`. `std` is a default feature; without it the crate is `#![no_std]` and needs only `core`, no `alloc`. | `crates/bunny-num/Cargo.toml:20-27`, `crates/bunny-num/src/lib.rs:1`, `docs/topics/no-std/README.md:11-13` |
| Toolchain | `rust-version = "1.96"` for the whole workspace, toolchain pinned to 1.96.0. | `Cargo.toml:24`, `rust-toolchain.toml` |
| Modules | `ease`, `fixed_angle`, `fixed_divisor`, `fixed_q32_32`, `lerp`, `remap`, `u32_div_round_even`, `u32_ellipse_classify`, plus `pub type Scalar = f32` and `is_finite`. No `f64`, no `FromStr`, no literal parser (`git grep -E "\bf64\b\|from_str\|FromStr\|parse"` over `crates/bunny-num/src` returns nothing). | `crates/bunny-num/src/lib.rs:30-37`, `:60` |
| Identifiers in `bunny-num` | `bunny-ease/1`, `bunny-lerp/1`, `bunny-u32-div-round-even/1`, `bunny-u32-ellipse-classify/1`. The Q32.32 scalar and its arithmetic have **no identifier constant**. | `ease.rs:14`, `lerp.rs:11`, `u32_div_round_even.rs:10`, `u32_ellipse_classify.rs:11` |
| Other names for Q32.32 | Scalar profile `q32.32` with wire profile `i64-le-q32.32`, 8 bytes, Rust `i64`, TypeScript `bigint`, in `bunny-wesley`'s closed registry. | `crates/bunny-wesley/src/profile.rs:52-58`, `docs/topics/deterministic-contract-profile/README.md:61-69` |
| Decimal text | `bunny-decimal-q32-32/1` in `bunny-codec` (not `bunny-num`): `raw(t) = round_half_even(v(t) * 2^32)`, integer arithmetic only; grammar `[+-] digits [. digits] [(e\|E) [+-] digits]` with leading zeros, `5.` and `.5` allowed; `nan`, `inf`, hexadecimal refused; "A negative zero is zero"; overflow decided after rounding; more than 28 significant fractional digits in the computed range is `TooLong`. | `docs/topics/ascii-ply/README.md:253-282`, `crates/bunny-codec/src/ply_ascii/decimal.rs:4` |
| Float ingress and egress | `try_from_f32` rejects non-finite and out-of-range input; `from_f32` saturates and maps `NaN` to zero; `to_f32` rounds to nearest, ties to even. | `docs/NUMERIC_CONSTITUTION.md:133-134`, `:142`; `crates/bunny-num/src/fixed_q32_32/conversions.rs:36-72` |
| Tests that exist | Tie rounding at every rounding site (`crates/bunny-num/tests/tie_rounding_tests.rs`, cases `fpr_tp_001` to `fpr_tp_012`); raw encoding (`tests/determinism.rs::q32_32_raw_encoding_golden_vectors_are_stable`); checked overflow (`tests/fixed_q32_32_tests.rs::fixed_q32_32_checked_arithmetic_reports_overflow`); float ingress rejection (`::fallible_f32_ingress_rejects_invalid_values`). | `docs/topics/fixed-point-rounding/test-plan.md:71-170` |
| Canonical encoding | The Constitution says "Serialization writes the raw `i64` in the project-selected byte order" and does not select one; `bunny-wesley` names little-endian. No hashing rule for a scalar is stated in `bunny-num`. | `docs/NUMERIC_CONSTITUTION.md:46`, `profile.rs:57` |
| Generator dependency | `bunny-wesley` depends on `wesley-core = "=0.3.0-alpha.4"` with default features off, and not on `bunny-num`. `wesley-core` on crates.io is at 0.4.0-alpha.2. | `crates/bunny-wesley/Cargo.toml:17` |

_Table 2. Bunny's numerical policy and evidence at `b0d82a4d`. The law is fixed-point only, and the generator already points from Bunny to Wesley._

The coordinator's description of `bunny-num` is confirmed with three corrections: the module list also contains `u32_ellipse_classify`; the crate is not float-free, because it exposes an `f32` alias and `f32` conversions; and it does not hold "versioned numeric profiles" for Q32.32, only contract identifiers for four operations. Decimal literal parsing does exist in Bunny, in `bunny-codec`, as a direct conversion to Q32.32 rather than a lossless intermediate form.

## Wesley

Wesley's default branch lowers numeric defaults without consulting the declared type, and the only written numeric rules are for the command-line canon, which excludes `Float`. Entries are **Delegate-read** unless marked; the pull request and issue states are **Verified** from the GitHub API on 2026-12-09.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Stated policy, schema IR | None. `docs/architecture.md` has no numeric rule; the IR's canonical JSON is described as "sorted keys, no whitespace" with nothing about numbers. | `crates/wesley-core/src/domain/ir.rs:189` |
| Stated policy, CLI canon | "custom scalars, Float, ID, and unsupported coercions MUST be rejected in the v1 argument profile"; `Int` is signed 32-bit with no leading plus, leading zero, negative zero, fraction or exponent; identity is RFC 8785 JCS with "no nonfinite numbers, only exactly representable numeric constants". | `docs/rfc/0001-wesley-cli.md:241`, `:243`, `:377` |
| Default lowering on `origin/main` | A float literal becomes `parse::<f64>` then `from_f64` (non-finite refused); an integer literal becomes `i64`, else `u64`, else a string. No test covers `Float` defaults. | `crates/wesley-core/src/adapters/apollo/schema_directives.rs:94-129` |
| `Int` range | The 32-bit check covers directive definitions and usages only; field and input defaults are unchecked; operations use `i64`. A test exists: `lowering_rejects_directive_argument_literals_that_do_not_fit_the_declared_type`. | `crates/wesley-core/src/adapters/apollo/directive_literal.rs:167-176`, `crates/wesley-core/tests/directive_definitions.rs:136` |
| Hashing | The registry hash is SHA-256 over `serde_json::to_string` with sorted keys, which is `serde_json` number formatting, not JCS. The CLI canon has its own JCS writer and a domain-separated SHA-256. | `ir.rs:20-26`, `:194-198`; `jcs.rs:55-62`, `:105-138` |
| PR #1101 (open, not draft, unmerged, author `flyingrobots`) | Adds type-directed lowering for `Float` defaults of field arguments and input fields. An integer-spelled literal must equal its `f64` exactly; a decimal or exponent literal is `parse::<f64>` plus a finiteness check. Directive applications stay untyped. Its changelog says `9007199254740993.0` "is still rounded to the nearest f64 … Only the integer spelling is refused". | `crates/wesley-core/tests/float_defaults.rs:48`, `:93-113`, `:142-147`, `:184-209` on the PR head |
| Issue flyingrobots/wesley#1119 | Open **task** (not a container), `.blocked_by` flyingrobots/wesley#1031, #1035 and #1121. It asks for a normative Canonicalization Contract page and a conformance suite with six invariants, and decides no numeric rule. **Verified.** | issue body |
| Issue flyingrobots/wesley#1031 | Open bug, `.blocked_by: []` when read. flyingrobots/wesley#1112 (the release issue) already lists #1031 in `.blocked_by` (**Verified**). An owner comment records the decision to canonicalize `Float` defaults and accepts the resulting hash change for 0.4.0-alpha.3 (Delegate-read). | issue bodies and comment |
| Toolchain | `rust-version = "1.88"` for the workspace; toolchain pinned to 1.100.1. **Verified.** | `Cargo.toml:17`, `rust-toolchain.toml:2` |

_Table 3. Wesley's numerical behaviour at `713a6cd0` and on the head of PR #1101. The default branch has no type-directed conversion, and the pull request applies the precision rule to integer spellings only._

Table 4 compares the owner's ruling with both code states, literal by literal. It is the direct evidence for the first gap in the proposal.

| Ruling | `origin/main` | PR #1101 head |
| --- | --- | --- |
| `1`, `1.0`, `1e0` give one canonical value | Contradicted: an integer spelling lowers to integer `1` | Met for defaults (test exists); directive applications still contradicted |
| `9007199254740992.0` accepted exactly | Met, untested | Met; tested in integer spelling only |
| `9007199254740993` refused | Contradicted: kept as an exact `i64` (Inferred) | Met (test exists) |
| `9007199254740993.0`, `9007199254740993e0` refused | Contradicted: rounded (Inferred) | Contradicted by the PR's own changelog; untested |
| `0.1` correctly rounded | Met through Rust's `parse::<f64>`, untested | Same |
| `1e400` refused | Met for the exponent form, untested | Met (test exists, with `1e999`) |
| `1e-400` refused | Contradicted: parses to `0.0` and is accepted (Inferred) | Contradicted, untested |
| `5e-324` accepted | Met, untested | Met, untested |
| `-0.0` keeps its sign | Met for `-0.0`, untested; `-0` becomes integer `0` | Met (test exists) |
| `NaN`, `Infinity` refused | Refused in directive definitions and usages; field defaults would lower as strings (Inferred) | Same |
| Lossless parse before conversion | Not implemented | Integer spellings only |

_Table 4. The owner's ruling for GraphQL `Float` against Wesley's code. Neither state meets the ruling; the gaps are exactly the cases that need an exact comparison of a decimal literal with its binary64 rounding._

## Ambyte and Edict

Ambyte adopts Bunny's checked Q32.32 as a Rust library facade only, and Edict has no fixed-point at all. The Ambyte specification lines and the facade source are **Verified**; the remaining entries are **Delegate-read**.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Ambyte stated policy | "Bunny is the normative authority for Ambyte fixed-point arithmetic". "Ambyte's integration profile `bunny.q32_32.checked/v1` selects the **checked** Q32.32 subset of `bunny-num` 0.6.0's Numeric Constitution." "This Ambyte integration identifier is distinct from Bunny's SDL scalar profile name `q32.32`." Mul and div round ties to even, then reject an out-of-range rounded result; a zero divisor is a distinct failure; "No host float participates in canonical math." | `docs/SPEC_edict-language-v1.md:2087-2112` |
| Ambyte limits | "It adds no fixed-point source type, literal, prelude operation, Core value tag, Target instruction, or provider capability." No canonical CBOR tag for Q32.32 exists. Before a compiler fold can claim the profile, "its accepted representation and capability must be explicit and hash-bound." | `docs/SPEC_edict-language-v1.md:2119-2132` |
| Ambyte code | `pub const Q32_32_PROFILE: &str = "bunny.q32_32.checked/v1";`, a private wrapper over `bunny_num::FixedQ32_32`, errors `Overflow` and `DivisionByZero`; dependency `bunny-num = "=0.6.0"`. Tests exist: `multiplication_uses_signed_ties_to_even`, `division_uses_signed_ties_to_even`, `checked_products_and_quotients_refuse_invalid_results`. | `crates/amblicit-syntax/src/numeric.rs:7-27`, `crates/amblicit-syntax/Cargo.toml:15`, `crates/amblicit/tests/numeric_foundation.rs:70-125` |
| Ambyte integers | Widths I32, I64, U8, U32, U64 in source; integer literals are kept as digit strings until checked against the target width and refused when out of range; signed `/` and `%` truncate toward zero; "`Float` is not a core v1 type." | `docs/SPEC_edict-language-v1.md:1557-1558`, `:2020`, `:2754-2765`; `core_ir.rs:209-236` |
| Ambyte encoding | Canonical CBOR accepts shortest integer encodings within `u64` magnitude and rejects floats and tags; digest is SHA-256 over a framed array. No test feeds float bytes to the decoder. The oracle's observation encoding writes integers as 8 big-endian bytes. | `canonical.rs:1947-1972`, `:2085-2096`, `:172-188`; `observation.rs:7-8` |
| Edict | Same integer text and CBOR rules as Ambyte. No Q32.32, no fixed-point arithmetic and no Bunny reference: `git grep -i -E "q32\|fixed[-_ ]?point\|ties to even\|bunny"` finds only "fixed point" in the resolver sense (**Verified**). Integer arithmetic is specified but not implemented in the compiler. | `docs/SPEC_edict-language-v1.md:1635`, `:1946-1977`; `compiler.rs:4279` |

_Table 5. Ambyte and Edict at `4f88f5b1` and `3f81f759`. Ambyte's fixed-point is a pinned facade over Bunny 0.6.0, and the profile identifier is Ambyte's own._

## Echo and its satellite crates

Echo's normative fixed-point is Bunny's Q32.32, pinned at 0.6.0, but its default numeric lane is canonicalized `f32`, and three different float canonicalizations coexist. The specification lines, the CBOR float encoder and the `echo-scalar` type are **Verified**; other entries are **Delegate-read**.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Stated policy, `f32` lane | "`new()` maps `-0.0` to `+0.0`"; "All `NaN` values are mapped to `0x7fc00000`"; inputs with biased exponent 0 "are flushed to `+0.0`"; `sin`/`cos` use software or a lookup table. The default `warp-math` build uses this lane. | `docs/determinism/SPEC_DETERMINISTIC_MATH.md:26-30`, `:88-91` |
| Stated policy, fixed-point | "Echo and Edict pin `bunny-num` exactly to **0.6.0** as the normative fixed-point arithmetic foundation." Canonical callers use the checked operations; overflow and division by zero return `None`. | `docs/determinism/SPEC_DETERMINISTIC_MATH.md:48-60`; `Cargo.toml:37` |
| Code and tests | `F32Scalar` canonicalizes on construction and compares with `total_cmp`; Q32.32 is a re-export of `bunny_num::FixedQ32_32`. Tests exist: `test_policy_subnormal_flushing`, `test_comprehensive_nan_coverage`, `canonical_checked_raw_arithmetic`, `trig_oracle_matches_golden_vectors` against `testdata/trig_golden_2048.bin`. | `crates/warp-math/src/scalar.rs:141-176`, `src/fixed_q32_32.rs:16`, `tests/bunny_numeric_contract.rs:45` |
| Canonical CBOR | A float with an integral value is encoded as an integer, `NaN` and infinities as half-precision, anything else as the shortest of f16, f32, f64 that round-trips. The decoder rejects integral-valued and over-wide floats. No test passes `NaN`, infinity or `-0.0` through CBOR. | `crates/echo-wasm-abi/src/canonical.rs:166-219`, `:418-446`; `tests/non_canonical_floats.rs:12`, `:46` |
| Other encodings | The little-endian codec canonicalizes `f32` (`NaN` to `0x7fc00000`, subnormals and `-0` to `+0`). Scene hashing uses a different `canonicalize_f32` that panics on `NaN` or infinity and truncates to multiples of 1e-6. Digests are BLAKE3 with little-endian `u64`, with some big-endian length prefixes. | `src/codec.rs:348-357`; `crates/echo-scene-port/src/canon.rs:16-33`; `crates/warp-core/src/causal_facts.rs:652` |
| `echo-scalar` | `DFix64(pub i64)` with `FIXED_POINT_SHIFT = 16`: Q48.16, not Q32.32. Plain `i64` operators (panic in debug, wrap in release); `sqrt` and `rsqrt` return `Self(0)` as placeholders. `F32Det` is an uncanonicalized `f32` wrapper. | `src/lib.rs:166-171`, `:193-200` |
| `echo-vector`, `echo-geom` | `echo-vector` is generic over `echo-scalar` and states no policy. `echo-geom` holds a licence and a `.gitignore` only. Echo itself references neither crate. | repository trees |

_Table 6. Echo at `d35b68a2` and its satellites. Bunny already governs Echo's fixed-point; the float lane and the CBOR mapping are Echo's own and disagree with each other about signed zero and non-finite values._

### JS-ABI

Nothing named "JS-ABI" exists on any default branch searched. A case-insensitive search for `js-abi`, `jsabi`, `js_abi` and `JS ABI` over the eleven repositories in Table 1 and over `git-warp`, `warp-ttd`, `warp-drive` and `graft` found nothing, and `gh search code` and `gh search repos` under the `flyingrobots`, `git-stunts` and `ambyte-lang` owners found nothing (two of the five spellings were not retried for `ambyte-lang` after a rate limit). The closest artefacts are in Echo: `docs/spec/js-cbor-mapping.md` ("JS to Canonical CBOR Mapping") and the implementing crate `echo-wasm-abi`. The delegate reports from git history that a JS-ABI v1.0 framing crate, `crates/echo-session-proto`, was deleted in commit `101baf46` (**Delegate-read**).

The mapping states "`null`, booleans, strings, safe integral numbers, and canonical floats are allowed. `undefined` and `BigInt` are rejected" and bans "non-shortest integer encodings, or non-canonical float encodings" (`docs/spec/js-cbor-mapping.md:26`, `:38`, **Verified**). It does not define a canonical float, and it states no rule for `NaN`, `-0` or infinity. The codec accepts the whole `u64` and `i64` range, wider than "safe integral numbers", and no JavaScript implementation with a safe-integer check was found.

## Parley-vous and Reader

Parley-vous has the most complete written number rules of any repository here, and Reader has none. The Parley-vous specification and corpus lines are **Verified**; code entries are **Delegate-read**.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Parley-vous integers | "An integer is a whole number from -(2^53-1) to 2^53-1, written as one." Integers "**MUST NOT** carry a fraction or an exponent"; "**`-0` is not an integer on a line**". A reader must not "round an integer that is too large, or read `1.0` as `1`". | `spec/parley-vous-v0.3.md:168-180`, `:198-201` |
| Parley-vous free values | "`1`, `1.0` and `1e0` are one value, while `9007199254740992` and `9007199254740993` are two, and so are `0.1` and `0.10000000000000001`." Outside the safe range an integer is a `bigint` decided from the text; a decimal is a `number` only when it equals its double's `JSON.stringify` form, so `0.10000000000000001` and `1e-400` are unrepresentable; an integer of more than 4,096 digits is unrepresentable. | `spec/parley-vous-v0.3.md:689-690`; `conformance/numbers/README.md:29-40` |
| Parley-vous code | `render()` returns `Unrepresentable` and never rounds; `serde_json` runs with `arbitrary_precision`. Tests exist over the shared corpus in Rust and TypeScript (`tests/write_numbers.rs`, `tests/read_numbers.rs`, `packages/parley-vous/test/write/exact.test.ts`). | `crates/parley-vous-core/src/number.rs:310-326` |
| Parley-vous exception | `fn integer(value: u64) -> i64 { i64::try_from(value).unwrap_or(i64::MAX) }`: a clamp where the comment says values are bounded by 2^53−1. | `crates/parley-vous-core/src/bridge/read/open.rs:155-158` |
| Parley-vous identity | `inv` is SHA-256 over a compact preimage with keys in RFC 8785 order; "numbers are written exactly, as the numeric corpus pins them". | `spec/parley-vous-v0.3.md:271-275` |
| Reader | No stated numeric policy. `canonical()` uses `sort_keys` and `allow_nan=False`; `document_revision` is an integer from 1 to 2^63−1; several SHA-256 digests over `json.dumps(sort_keys=True)` do not set `allow_nan=False`. Reader does not use Parley-vous. | `src/reader_mcp/catalog.py:72-73`, `metadata.py:33`, `:185` |

_Table 7. Parley-vous at `d265b1a5` and Reader at `edbc4fb3`. Parley-vous already parses numbers losslessly and classifies them without rounding; its rules are a second, independent statement of what the proposal asks Bunny to own._

## Continuum

Continuum states no numerical policy for its authored families, and its one written number rule is in a page marked proposed. All entries are **Verified**.

| Topic | Finding | Evidence |
| --- | --- | --- |
| Authored families | The four schemas use GraphQL `Int` with `@wes_constraint(min: 0)` for frame indexes, ticks and counts, and a custom `scalar UInt64` for worldline ticks and slot counts. No `Float`. No profile identity is bound to any numeric field. | `schemas/continuum-receipt-family.graphql:50-57`, `schemas/continuum-runtime-boundary-family.graphql:25`, `:174-216` |
| Proposed observer contract | "Canonical numbers must be finite JSON numbers within the range allowed by the schema. `NaN`, `Infinity`, `-Infinity`, `-0`, unsafe integers, and platform-specific float encodings are not valid canonical values." "Large integers, decimals, timestamps, byte counts, and content lengths should be encoded as strings with schema-level numeric meaning." | `docs/explanation/observer-api-contract.md:529-534` |

_Table 8. Continuum at `c1b4c276`. A frame index is a signed 32-bit `Int` while a tick is a `UInt64`, and nothing records which numerical rules either one follows._

## Inconsistencies

The inconsistencies fall into four groups: identity, signed zero and exceptional values, rounding and overflow, and documents that disagree with code. Table 9 lists them; each row cites sections above for its evidence.

| # | Inconsistency | Where |
| --- | --- | --- |
| 1 | One semantics, four names: `q32.32` and `i64-le-q32.32` (Bunny's generator), `bunny.q32_32.checked/v1` (Ambyte), and no identifier in `bunny-num` itself, whose other contracts are spelt `bunny-<name>/<n>`. | Bunny, Ambyte |
| 2 | The downstream consumers pin `bunny-num = "=0.6.0"`; Bunny is at 0.7.1. Whether 0.7.x changed any bit of the checked Q32.32 subset was not checked. | Ambyte, Echo, Bunny |
| 3 | Byte order: Bunny's Constitution leaves it "project-selected"; Bunny's generator and Echo's ADR 0017 say little-endian; Ambyte's oracle writes integers as 8 big-endian bytes; Echo uses big-endian length prefixes in two digests. | Bunny, Ambyte, Echo |
| 4 | Signed zero: preserved (owner's `Float` ruling), refused (Parley-vous integer fields; Continuum's proposed observer contract), mapped to `+0.0` (Echo `F32Scalar` and codec), encoded as integer `0` (Echo CBOR, Inferred), read as zero (Bunny's decimal rule). | all |
| 5 | Underflow: refused by Parley-vous (`1e-400` is unrepresentable) and by the owner's ruling; accepted as `0.0` by Wesley on both code states; flushed to `+0.0` for every `f32` subnormal by Echo; rounded to zero without error by Bunny's decimal rule below half a raw unit. | Parley-vous, Wesley, Echo, Bunny |
| 6 | Inexact decimals: Parley-vous refuses `0.10000000000000001` in a free value; the owner's ruling accepts ordinary fractions with correct rounding. These are different jobs (transport and conversion) and need different policies, not one rule. | Parley-vous, Wesley |
| 7 | Rounding inside Bunny: the default is ties-to-even, and `FixedAngle::from_degrees` and `from_radians` "round half up on the magnitude". Documented in the Constitution's audit table, but an exception to its own default. | Bunny `docs/NUMERIC_CONSTITUTION.md:147` |
| 8 | Fixed-point conversion from float has three behaviours in the Echo family: Bunny ties-to-even, Echo's legacy `fx_from_f32` truncation, and `echo-scalar`'s `as` cast. | Echo, echo-scalar |
| 9 | Two types named `DFix64`: Q48.16 with wrapping operators and stubbed roots in `echo-scalar`; Q32.32 saturating in Echo. | Echo, echo-scalar |
| 10 | Overflow: Bunny offers checked and saturating forms and its operators saturate, with `x / 0` saturating by sign; Ambyte exposes only the checked subset; `echo-scalar` wraps or panics. | Bunny, Ambyte, echo-scalar |
| 11 | Integer width: Parley-vous fields stop at 2^53−1; Reader's revision at 2^63−1; Ambyte and Echo canonical CBOR at `u64` magnitude; the Echo JS mapping says "safe integral numbers" while its codec accepts `u64`; GraphQL `Int` is 32-bit and Wesley checks that in directives only; Continuum mixes `Int` and `UInt64`. | all |
| 12 | Canonical JSON: Wesley's CLI canon uses RFC 8785; Wesley's registry hash uses `serde_json` formatting; Parley-vous uses RFC 8785 key order with its own exact number rule; Reader uses Python's `json.dumps`. | Wesley, Parley-vous, Reader |
| 13 | Echo's CBOR encoder can emit bytes its own decoder refuses for an integral float of 2^64 or more, and the decoder accepts any half-precision `NaN` payload (both Inferred, untested). | Echo |
| 14 | Documents ahead of code: Edict specifies checked integer forms the compiler lacks; Ambyte's signed checked forms are "not implemented"; Echo's `VISION.md` bans floats while `f32` is the default lane; Bunny's Constitution recommends `tests/golden_vectors.rs` and `bunny-num` has no file of that name. | Edict, Ambyte, Echo, Bunny |
| 15 | Bunny's code standard bans native float in canonical math, and the proposal places a binary64 profile in Bunny. | Bunny `CODE_STANDARDS.md:59-71` |

_Table 9. Inconsistencies found. Rows 1, 4, 5 and 15 bear directly on the first deliverable; the others are inputs to the deliberate migrations the proposal asks for._

Rows 13 and 14 describe defects or stale documents in other repositories. They are recorded here as evidence and are not fixed or filed by this change; whether to file them is in the proposal's follow-up list.

## The owner's recollection, checked

The recollection is right about direction and wrong in several particulars. Table 10 sets each statement against the evidence.

| Recollection | Finding |
| --- | --- |
| Echo: deterministic fixed-point, explicit float canonicalization | Partly. Fixed-point is normative but comes from Bunny, and the default lane is `f32`. Float canonicalization is explicit in three places that do not agree. |
| Ambyte / Edict: checked Q32.32, ties-to-even, explicit arithmetic failures | True for Ambyte's Rust facade only. Edict has no fixed-point. Ambyte has no fixed-point source type, literal or canonical encoding, and its integer division truncates. |
| Parley-vous / Reader: exact integer preservation, no silent rounding of evidence | True for Parley-vous, with a 4,096-digit cap and one clamp. Reader states no policy. |
| Wesley: type-directed canonicalization, precision refusal | Not on the default branch. Partly on unmerged PR #1101, for integer spellings of `Float` defaults only. |
| JS-ABI: deterministic canonical CBOR with explicit numeric rules | No artefact has that name. Echo's mapping is deterministic CBOR, but it states no rule for `NaN`, `-0` or infinity. |
| `bunny-num` already has versioned numeric profiles; Ambyte adopts `bunny.q32_32.checked/v1` | `bunny-num` versions four operation contracts, not the scalar. The dotted identifier is Ambyte's label for a subset of `bunny-num` 0.6.0. |
| `wesley-core` depending on `bunny-num` would not be a crate cycle | Confirmed: `bunny-num` has no dependencies and `bunny-wesley` depends on `wesley-core` only. The two repositories would then depend on each other, which affects release order. |

_Table 10. The owner's recollection against the repositories. The proposal should not assume any existing policy outside Bunny, Parley-vous and Ambyte's facade._

## What to do with this record

This record is evidence for one decision and does not change any repository. The decisions it informs are listed at the end of [0008 — Numerical contract](0008-numerical-contract.md). Before any row here is used to change another repository, re-read the cited line at that repository's current tip, and confirm every **Delegate-read** and **Inferred** entry.

## Appendices

### Colophon

Written on 2026-12-09 by Fable 5.2 (an AI agent) for James Ross, from read-only searches by the drafting agent and four read-only search agents. No test or build of an inventoried repository was run. Checked with `markdownlint-cli2` and `wide-md --check` as recorded in the pull request. Human review is pending.

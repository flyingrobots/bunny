# Finite Binary64 Test Plan

This document defines how Bunny proves the
[`bunny.binary64.finite/v1` contract](README.md) in `bunny-num`.

## Scope

- Bounded lossless decimal literal parsing (`DecimalLiteral::parse`, resource bounds).
- Exact rational classification (`DecimalLiteral::classify_binary64`).
- Finite binary64 domain (`Binary64Finite`), bit equality, total order, and `f64` boundary.
- All three v1 conversion policies (`Exact`, `RoundNearestTiesEven`, `ExactIntegralOtherwiseRound`)
  and exact vs rounded outcomes.
- Policy-aware canonical text formatting (Closure, Round-trip, Uniqueness, Idempotence).
- Language-neutral JSON Lines conformance corpus (`crates/bunny-num/corpus/binary64_finite_v1.jsonl`).

## Requirements

| ID | Requirement | Current Source |
| --- | --- | --- |
| F64-REQ-001 | Strict core decimal literal grammar and resource bounds accommodate every canonical output without allocating. | `README.md#bounded-lossless-literal` |
| F64-REQ-002 | Exact classification decides zero, integral, exact, rounded, underflow, and overflow from the literal text independent of spelling. | `README.md#exact-classification` |
| F64-REQ-003 | `Binary64Finite` excludes `NaN` and infinities, preserves signed zero with bit equality and total order (`-0.0 < +0.0`), and restricts `f64` to boundary methods. | `README.md#value-domain-equality-and-ordering` |
| F64-REQ-004 | All three conversion policies enforce their exactness, rounding, underflow, and overflow rules and report `Exact` vs `Rounded` accurately. | `README.md#conversion-policies` |
| F64-REQ-005 | Integer-only conversion matches IEEE 754 round-to-nearest ties-to-even (including subnormals, normal promotion, and sticky digits beyond 768 significant digits). | `README.md#conversion-policies` |
| F64-REQ-006 | Canonical text per policy satisfies Closure, Round-trip, Uniqueness, and Idempotence, preserving `1.0` and `-0.0`. | `README.md#canonical-text` |

```toml
[[requirement]]
id = "F64-REQ-001"
summary = "Strict core decimal literal grammar and resource bounds accommodate every canonical output without allocating."
status = "active"

[[requirement]]
id = "F64-REQ-002"
summary = "Exact classification decides zero, integral, exact, rounded, underflow, and overflow from the literal text independent of spelling."
status = "active"

[[requirement]]
id = "F64-REQ-003"
summary = "Binary64Finite excludes NaN and infinities, preserves signed zero with bit equality and total order, and restricts f64 to boundary methods."
status = "active"

[[requirement]]
id = "F64-REQ-004"
summary = "All three conversion policies enforce their exactness, rounding, underflow, and overflow rules and report Exact vs Rounded accurately."
status = "active"

[[requirement]]
id = "F64-REQ-005"
summary = "Integer-only conversion matches IEEE 754 round-to-nearest ties-to-even across normal, subnormal, tie, and sticky-digit inputs."
status = "active"

[[requirement]]
id = "F64-REQ-006"
summary = "Canonical text per policy satisfies Closure, Round-trip, Uniqueness, and Idempotence, preserving 1.0 and -0.0."
status = "active"
```

## Fixtures

`crates/bunny-num/corpus/binary64_finite_v1.jsonl` holds 144 language-neutral
JSON Lines rows (48 literals × 3 policies), including all 23 Table 8 seed
vectors from `docs/design/0008-numerical-contract.md`, signed-zero equivalents,
negative underflow, exact max finite and smallest subnormal expansions, and
malformed grammar cases. Every expected bit pattern, exactness decision, and
canonical spelling was independently derived with Python's exact `Fraction`
oracle.

## Test Cases

| ID | Requirements | Oracle | Test |
| --- | --- | --- | --- |
| F64-TP-001 | F64-REQ-001, F64-REQ-004, F64-REQ-006 | All `exact-integral-otherwise-round` corpus rows match expected outcome, bits, canonical text, and round-trip idempotence. | `binary64_finite_tests.rs::f64_tp_001_corpus_exact_integral_otherwise_round` |
| F64-TP-002 | F64-REQ-001, F64-REQ-004, F64-REQ-006 | All `round-nearest-ties-even` corpus rows match expected outcome, bits, canonical text, and round-trip idempotence. | `binary64_finite_tests.rs::f64_tp_002_corpus_round_nearest_ties_even` |
| F64-TP-003 | F64-REQ-001, F64-REQ-004, F64-REQ-006 | All `exact` corpus rows match expected outcome, bits, canonical text, and round-trip idempotence. | `binary64_finite_tests.rs::f64_tp_003_corpus_exact_policy` |
| F64-TP-004 | F64-REQ-003, F64-REQ-004 | Equivalent signed zeros (`-0`, `-0.0`, `-0e5`) and negative nonzero underflow under RNE produce `-0.0` (`8000000000000000`). | `binary64_finite_tests.rs::f64_tp_004_signed_zero_and_negative_underflow` |
| F64-TP-005 | F64-REQ-002 | Exact classification matches independent of decimal/scientific spelling. | `binary64_finite_tests.rs::f64_tp_005_exact_classification_independent_of_spelling` |
| F64-TP-006 | F64-REQ-003 | Bit equality, total ordering (`-0.0 < +0.0`), non-finite bit refusal, and `f64` boundary conversion. | `binary64_finite_tests.rs::f64_tp_006_domain_equality_ordering_and_f64_boundary` |
| F64-TP-007 | F64-REQ-005 | Normal/subnormal ties-to-even, subnormal-to-normal promotion, and sticky digits beyond 768 significant digits. | `binary64_finite_tests.rs::f64_tp_007_ties_to_even_normal_and_subnormal` |
| F64-TP-008 | F64-REQ-001 | Literals at and one past byte-length, significant-digit, and exponent bounds, plus worst-case exact canonical text (`-2^-1074`). | `binary64_finite_tests.rs::f64_tp_008_resource_bounds_at_and_one_past_each_limit` |
| F64-TP-009 | F64-REQ-005 | 4,000 seeded decimal literals match Rust `core` `str::parse::<f64>` bit-for-bit under `RoundNearestTiesEven`. | `binary64_finite_tests.rs::f64_tp_009_differential_against_core_f64_parse` |
| F64-TP-010 | F64-REQ-006 | 513 boundary and seeded finite 64-bit patterns satisfy Closure, Round-trip, and Idempotence under all three policies. | `binary64_finite_tests.rs::f64_tp_010_canonical_round_trip_closure_idempotence_property` |

```toml
[[case]]
id = "F64-TP-001"
requirements = ["F64-REQ-001", "F64-REQ-004", "F64-REQ-006"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_001_corpus_exact_integral_otherwise_round"
oracle = "JSONL corpus rows for exact-integral-otherwise-round independently derived via Python Fraction."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-002"
requirements = ["F64-REQ-001", "F64-REQ-004", "F64-REQ-006"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_002_corpus_round_nearest_ties_even"
oracle = "JSONL corpus rows for round-nearest-ties-even independently derived via Python Fraction."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-003"
requirements = ["F64-REQ-001", "F64-REQ-004", "F64-REQ-006"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_003_corpus_exact_policy"
oracle = "JSONL corpus rows for exact policy independently derived via Python Fraction."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-004"
requirements = ["F64-REQ-003", "F64-REQ-004"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_004_signed_zero_and_negative_underflow"
oracle = "Ratified signed-zero and negative-underflow rules (D8, Q7, A1)."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-005"
requirements = ["F64-REQ-002"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_005_exact_classification_independent_of_spelling"
oracle = "Exact rational classification across decimal, integer, and scientific spellings."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-006"
requirements = ["F64-REQ-003"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_006_domain_equality_ordering_and_f64_boundary"
oracle = "IEEE 754 finite domain bit equality, total order, and NaN/Infinity refusal."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-007"
requirements = ["F64-REQ-005"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_007_ties_to_even_normal_and_subnormal"
oracle = "Hand-derived IEEE 754 midpoint ties, subnormal promotion, and >768-digit sticky tie break."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-008"
requirements = ["F64-REQ-001"]
evidence = "test"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_008_resource_bounds_at_and_one_past_each_limit"
oracle = "Boundary checks at and one past byte, significant-digit, and exponent limits plus -2^-1074 round-trip."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-009"
requirements = ["F64-REQ-005"]
evidence = "property"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_009_differential_against_core_f64_parse"
oracle = "4,000 seeded decimal literals compared bit-for-bit against Rust core str::parse::<f64>."
tier = "fast"
status = "implemented"

[[case]]
id = "F64-TP-010"
requirements = ["F64-REQ-006"]
evidence = "property"
test = "crates/bunny-num/tests/binary64_finite_tests.rs::f64_tp_010_canonical_round_trip_closure_idempotence_property"
oracle = "513 boundary and seeded finite 64-bit patterns verified for Closure, Round-trip, and Idempotence."
tier = "fast"
status = "implemented"
```

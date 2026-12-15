# Angles And Trigonometry Test Plan

This document defines how Bunny proves the [angle and trigonometry contract](README.md).

## Scope

- the `FixedAngle` representation and its wrapping arithmetic
- conversions from turns, degrees and radians
- `sin`, `cos` and `sin_cos`: exact cases, symmetry, the error bound and golden bits
- conversions out of `FixedAngle` (`to_turns`, `to_degrees`, `to_radians`) and `atan2`
  (flyingrobots/bunny#244): rounding, bounds, round trips, exact cases, branch and golden bits
- `atan` of a single ratio, `asin`, `acos` and the signed conversions out
  (`to_turns_signed`, `to_degrees_signed`, `to_radians_signed`, flyingrobots/bunny#244):
  domain, bounds, exact cases, identities, relation to the unsigned forms and golden bits
- checked tangent over the full signed representable range, including both pole boundaries

## Test Goals

- Lock the exact output bits of `sin_cos` for cardinal, diagonal, boundary and wraparound
  angles, so any change to the table, interpolation or quadrant logic is caught.
- Prove the one-raw-unit error bound against an independent oracle.
- Prove the exactness claims: cardinal values, negation symmetry, exact turn and
  quarter-degree conversions.
- Run natively and in the WASM gate.

## Non-Goals

- Timing; see the performance chapter.

## Requirements

The table is the human-readable view. The fenced TOML block immediately after it is the
contract graph consumed by `cargo run --locked -p xtask -- topic-docs`.

| ID | Requirement | Current Source |
| --- | --- | --- |
| AT-REQ-001 | Canonical angles are binary angles with `2^64` units per turn and wrapping arithmetic. | `README.md#canonical-angle` |
| AT-REQ-002 | `sin` and `cos` are within one raw Q32.32 unit of the exact value. | `README.md#sine-and-cosine` |
| AT-REQ-003 | Quarter-turn multiples give exactly `0`, `1` or `-1`. | `README.md#sine-and-cosine` |
| AT-REQ-004 | `sin(-a) == -sin(a)` and `cos(-a) == cos(a)` bit for bit. | `README.md#sine-and-cosine` |
| AT-REQ-005 | `from_turns` is exact and discards whole turns. | `README.md#conversions` |
| AT-REQ-006 | `from_degrees` is exact for whole multiples of 90 degrees. | `README.md#conversions` |
| AT-REQ-007 | `from_radians` and `from_degrees` are symmetric under negation. | `README.md#conversions` |
| AT-REQ-008 | `sin_cos` output bits are identical on every supported target. | `README.md#how-it-is-computed` |
| AT-REQ-009 | The interpolated value, with 62 fractional bits, is rounded to Q32.32 to nearest with ties to even, and exact ties are reachable. | `README.md#how-it-is-computed` |
| AT-REQ-010 | `to_turns` and `to_degrees` are the exact value `raw / 2^64` turn or `raw * 360 / 2^64` degrees rounded once to Q32.32, to nearest with ties to even, in `[0, 1]` and `[0, 360]`. | `README.md#conversions-out` |
| AT-REQ-011 | `to_radians` is within `1/2 + 2^-30` raw Q32.32 units of the exact `raw * 2 pi / 2^64`. | `README.md#conversions-out` |
| AT-REQ-012 | `to_turns(from_turns(t))` is exactly the fractional part of `t` in `[0, 1)`, and `from_turns(to_turns(a))` is `a` rounded to the nearest multiple of `2^32` units, ties to even, wrapping. | `README.md#conversions-out` |
| AT-REQ-013 | `atan2(y, x)` is within `1/2 + 2^-9` angle units of the exact angle of `(x, y)`, and `None` only at the origin. | `README.md#atan2` |
| AT-REQ-014 | `atan2` gives exact results on the axes and diagonals, a half turn on the negative x axis, and is bit for bit symmetric under conjugation, mirroring and swapping, and invariant under doubling both inputs. | `README.md#atan2` |
| AT-REQ-020 | `atan(x)` is `atan2(x, 1.0)` bit for bit, within `1/2 + 2^-9` angle units of the exact angle, strictly inside a quarter turn either side of zero read as a signed `i64`, exact at `0` and `±1.0`, and odd: `atan(-x)` is `atan(x).wrapping_neg()`. | `README.md#single-ratio-atan` |
| AT-REQ-021 | `asin(x)` and `acos(x)` accept exactly `\|x\| <= 1.0` (raw `[-2^32, 2^32]`) and return `None` for every other input. | `README.md#asin-and-acos` |
| AT-REQ-022 | `asin` and `acos` are within `2/3` of an angle unit of the exact angle. | `README.md#asin-and-acos` |
| AT-REQ-023 | `asin(0)`, `asin(±1.0)`, `acos(1.0)`, `acos(0)` and `acos(-1.0)` are exactly `0`, `±1/4`, `0`, `1/4` and `1/2` turn. | `README.md#asin-and-acos` |
| AT-REQ-024 | `asin(x) + acos(x)` is exactly a quarter turn, `asin(-x)` is `asin(x).wrapping_neg()` and `acos(-x)` is `HALF_TURN - acos(x)`, bit for bit; `asin` is in `[-1/4, 1/4]` turn read as signed and `acos` in `[0, 1/2]`. | `README.md#asin-and-acos` |
| AT-REQ-025 | `to_turns_signed`, `to_degrees_signed` and `to_radians_signed` read the raw angle as a signed `i64`, turn `[-1/2, 1/2)`, and round the exact signed value once to Q32.32 with ties to even: turns and degrees correctly rounded, radians within `1/2 + 2^-30` raw units. | `README.md#signed-conversions-out` |
| AT-REQ-026 | Below a half turn each signed conversion equals the unsigned one bit for bit; from a half turn up, turns and degrees are exactly `1.0` and `360` less and radians `26_986_075_409` or `26_986_075_410` raw units less; and each signed conversion of `a.wrapping_neg()` is the negation of that of `a`, except at the half turn. | `README.md#signed-conversions-out` |
| AT-REQ-030 | Checked tangent accepts exactly the finite in-range values, is within one Q32.32 raw unit, and has identical bits on every supported target. | `README.md#checked-tangent` |

```toml
[[requirement]]
id = "AT-REQ-001"
summary = "Canonical angles are binary angles with 2^64 units per turn and wrapping arithmetic."
status = "active"

[[requirement]]
id = "AT-REQ-002"
summary = "sin and cos are within one raw Q32.32 unit of the exact value."
status = "active"

[[requirement]]
id = "AT-REQ-003"
summary = "Quarter-turn multiples give exactly 0, 1 or -1."
status = "active"

[[requirement]]
id = "AT-REQ-004"
summary = "sin(-a) == -sin(a) and cos(-a) == cos(a) bit for bit."
status = "active"

[[requirement]]
id = "AT-REQ-005"
summary = "from_turns is exact and discards whole turns."
status = "active"

[[requirement]]
id = "AT-REQ-006"
summary = "from_degrees is exact for whole multiples of 90 degrees."
status = "active"

[[requirement]]
id = "AT-REQ-007"
summary = "from_radians and from_degrees are symmetric under negation."
status = "active"

[[requirement]]
id = "AT-REQ-008"
summary = "sin_cos output bits are identical on every supported target."
status = "active"

[[requirement]]
id = "AT-REQ-009"
summary = "The interpolated value, with 62 fractional bits, is rounded to Q32.32 to nearest with ties to even, and exact ties are reachable."
status = "active"

[[requirement]]
id = "AT-REQ-010"
summary = "to_turns and to_degrees are the exact value rounded once to Q32.32, to nearest with ties to even, in [0, 1] and [0, 360]."
status = "active"

[[requirement]]
id = "AT-REQ-011"
summary = "to_radians is within 1/2 + 2^-30 raw Q32.32 units of the exact raw * 2 pi / 2^64."
status = "active"

[[requirement]]
id = "AT-REQ-012"
summary = "to_turns(from_turns(t)) is the fractional part of t exactly; from_turns(to_turns(a)) is a rounded to the nearest multiple of 2^32 units, ties to even."
status = "active"

[[requirement]]
id = "AT-REQ-013"
summary = "atan2(y, x) is within 1/2 + 2^-9 angle units of the exact angle of (x, y), and None only at the origin."
status = "active"

[[requirement]]
id = "AT-REQ-014"
summary = "atan2 is exact on the axes and diagonals, a half turn on the negative x axis, bit-exact symmetric under conjugation, mirroring and swapping, and invariant under doubling."
status = "active"

[[requirement]]
id = "AT-REQ-020"
summary = "atan(x) is atan2(x, 1.0) bit for bit, within 1/2 + 2^-9 angle units, strictly inside a quarter turn either side of zero, exact at 0 and +-1.0, and odd."
status = "active"

[[requirement]]
id = "AT-REQ-021"
summary = "asin and acos accept exactly |x| <= 1.0 (raw [-2^32, 2^32]) and return None otherwise."
status = "active"

[[requirement]]
id = "AT-REQ-022"
summary = "asin and acos are within 2/3 of an angle unit of the exact angle."
status = "active"

[[requirement]]
id = "AT-REQ-023"
summary = "asin(0), asin(+-1.0), acos(1.0), acos(0) and acos(-1.0) are exact multiples of a quarter turn."
status = "active"

[[requirement]]
id = "AT-REQ-024"
summary = "asin(x) + acos(x) is exactly a quarter turn; asin is odd and acos(-x) is HALF_TURN - acos(x), bit for bit."
status = "active"

[[requirement]]
id = "AT-REQ-025"
summary = "The signed conversions out read the angle as a signed i64 and round the exact signed value once, ties to even; radians within 1/2 + 2^-30 raw units."
status = "active"

[[requirement]]
id = "AT-REQ-026"
summary = "The signed conversions equal the unsigned ones below a half turn, differ by one full turn from it up (radians by 26 986 075 409 or 26 986 075 410 raw), and are odd except at the half turn."
status = "active"

[[requirement]]
id = "AT-REQ-030"
summary = "Checked tangent accepts exactly the finite in-range values, is within one Q32.32 raw unit, and has identical bits on every supported target."
status = "active"
```

## Fixtures

The golden vectors are inline in `crates/bunny-num/tests/fixed_angle_tests.rs`. Each
expected value is the correctly rounded Q32.32 of the exact result. They were recorded from
the implementation and checked against 60-digit decimal arithmetic before being committed.
Regenerate them only for an intentional algorithm change, and re-check every value against
an independent high-precision oracle when you do.

## Test Cases

| ID | Category | Requirements | Oracle | Test |
| --- | --- | --- | --- | --- |
| AT-TP-001 | Golden vectors | AT-REQ-008, AT-REQ-002 | Exact raw `sin` and `cos` for 20 cardinal, diagonal, boundary, segment and converted angles. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_001_golden_vectors_are_bit_exact` |
| AT-TP-002 | Exact values | AT-REQ-003 | Exact raw values at the four quarter turns. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_002_cardinal_angles_are_exact` |
| AT-TP-003 | Symmetry | AT-REQ-004, AT-REQ-001 | Bit equality of `sin(-a)` with `-sin(a)` and `cos(-a)` with `cos(a)` over 20 000 seeded angles. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_003_negation_symmetry_is_bit_exact` |
| AT-TP-004 | Error bound | AT-REQ-002 | At most one raw unit from `f64` sine and cosine over 20 000 seeded angles, 4 097 segment-aligned angles and five probes in each of the 4 096 segments (a quarter, half and three quarters across, and the units next to each boundary). | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_004_error_is_within_one_raw_unit` |
| AT-TP-008 | Error bound | AT-REQ-002 | Without any oracle, `sin^2 + cos^2` stays within the drift two errors of one raw unit allow, over 20 000 seeded angles. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_004b_pythagorean_identity_holds_within_the_bound` |
| AT-TP-005 | Conversion | AT-REQ-005, AT-REQ-001 | Exact raw angles for fractional, multi-turn and negative turns, and wrapping arithmetic. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_005_turns_wrap_exactly` |
| AT-TP-006 | Conversion | AT-REQ-006 | Exact raw angles for 0, ±90, 180, 270, 360 and 450 degrees. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_006_whole_quarter_degrees_convert_exactly` |
| AT-TP-007 | Conversion | AT-REQ-007 | `from_radians(-x)` equals the wrapped negation of `from_radians(x)` over 20 000 seeded values. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_007_radians_round_to_the_nearest_unit_symmetrically` |
| AT-TP-009 | Final rounding tie | AT-REQ-009 | Six quarter-wave positions whose interpolated sine is exactly half a raw unit above an integer (three even, three odd, found by bisection over a replica of the interpolation) give the even neighbour from `sin` and from `cos` at the mirrored angle; rounding ties away from zero or toward zero fails. | `crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_009_an_exact_tie_in_the_last_rounding_goes_to_even` |
| AT-TP-010 | Conversion out | AT-REQ-010 | Exact rational rounded by `u128` quotient and remainder, over 20 000 seeded angles and eight listed tie values of the conversions, each with one unit either side. `to_turns` alone has `2^32` ties, so the ties are sampled, not exhausted. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_010_turns_and_degrees_are_rounded_once_to_nearest_even` |
| AT-TP-011 | Conversion out | AT-REQ-011 | Independent 124-bit oracle (`pi` by Machin's formula) over the same angles. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_011_radians_are_within_half_a_unit_and_two_to_the_minus_thirty` |
| AT-TP-012 | Round trip | AT-REQ-012 | `rem_euclid` of the turns and the exactly rounded multiple of `2^32`, over 20 000 seeded values each. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_012_turn_round_trips_are_exact` |
| AT-TP-013 | Error bound | AT-REQ-013 | Independent 124-bit oracle (Machin `pi`, Taylor `atan`) over 20 000 seeded directions of every magnitude and the directions on and one raw unit either side of the axes, the diagonals and the extremes. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_013_atan2_is_within_half_a_unit_and_two_to_the_minus_nine` |
| AT-TP-014 | Exact values and branch | AT-REQ-013, AT-REQ-014 | Hand-derived exact angles on the axes and diagonals, `None` at the origin, and one raw unit either side of the negative and positive x axis. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_014_atan2_axes_diagonals_branch_and_origin` |
| AT-TP-015 | Symmetry | AT-REQ-014 | Bit equality of `atan2(-y, x)`, `atan2(y, -x)`, `atan2(x, y)` and `atan2(2y, 2x)` with the wrapped transforms of `atan2(y, x)` over 20 000 seeded directions. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_015_atan2_symmetries_and_scale_are_bit_exact` |
| AT-TP-016 | Golden vectors | AT-REQ-008, AT-REQ-010, AT-REQ-011, AT-REQ-013 | Raw conversions of 11 angles and 12 `atan2` angles, each the correctly rounded value from a 60-digit decimal model. | `crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_016_golden_vectors_are_bit_exact` |
| AT-TP-017 | Mutation | AT-REQ-010, AT-REQ-011, AT-REQ-013, AT-REQ-014 | Each rule broken on purpose makes at least one of AT-TP-010 to AT-TP-016 fail. | [Mutation checks](#mutation-checks) |
| AT-TP-030 | Error bound | AT-REQ-020 | Bit equality with `atan2(x, 1.0)` and the independent 124-bit oracle, over 4 000 seeded ratios of every magnitude and the ratios on and one raw unit either side of `0`, `±1`, `±2` and the extremes. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_030_atan_is_atan2_over_one_and_within_its_bound` |
| AT-TP-031 | Exact values and range | AT-REQ-020 | Hand-derived exact angles at `0` and `±1`, the signed range and sign of every case, odd symmetry bit for bit, and the extremes at least `2^30` units inside the quarter turns. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_031_atan_exact_values_range_and_odd_symmetry` |
| AT-TP-032 | Domain | AT-REQ-021 | `None` one raw unit outside `±1.0` and at the extremes; an angle at `±1.0`, one unit inside and `0`. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_032_asin_and_acos_refuse_ratios_outside_minus_one_to_one` |
| AT-TP-033 | Error bound | AT-REQ-022 | Independent oracle (integer Newton square root of a 248-bit number, Taylor `atan`) over every `2^18`-th ratio of the domain (32 769), the 2 048 ratios at each end, the 128 around zero and 4 000 seeded ratios; the largest error is printed, not asserted. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_033_asin_and_acos_are_within_two_thirds_of_a_unit` |
| AT-TP-034 | Exact values | AT-REQ-023, AT-REQ-021 | Exact angles at `0` and `±1.0`, and one raw unit inside each end and either side of zero lands on the expected side by the expected margin. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_034_asin_and_acos_exact_cases_and_one_unit_inside_each_end` |
| AT-TP-035 | Identity | AT-REQ-024 | Bit equality of `asin + acos` with a quarter turn, `asin(-x)` with the negation and `acos(-x)` with `HALF_TURN - acos(x)`, and the ranges, over the AT-TP-033 ratios. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_035_asin_and_acos_identities_are_bit_exact` |
| AT-TP-036 | Conversion out | AT-REQ-025 | The exact signed rational rounded by `i128` Euclidean quotient and remainder (turns, degrees) and the 124-bit oracle (radians), over 20 000 seeded angles and the ties of both signs, each with one unit either side. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_036_signed_conversions_round_once_within_their_bounds` |
| AT-TP-037 | Relation | AT-REQ-026, AT-REQ-025 | Bit equality with the unsigned conversions below a half turn and with them less a full turn from it up, negation symmetry, and the half turn reading as `-1/2` while one unit below it rounds to `+1/2`. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_037_signed_conversions_match_the_unsigned_ones_and_negation` |
| AT-TP-038 | Golden vectors | AT-REQ-020, AT-REQ-022, AT-REQ-025, AT-REQ-008 | Raw results of `atan`, `asin`, `acos` and the signed conversions for listed inputs, each the correctly rounded value from a 60-digit decimal model. | `crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_038_golden_vectors_are_bit_exact` |
| AT-TP-039 | Mutation | AT-REQ-020, AT-REQ-021, AT-REQ-022, AT-REQ-024, AT-REQ-025 | Each rule broken on purpose makes at least one of AT-TP-030 to AT-TP-038 fail. | [Mutation checks](#mutation-checks) |
| AT-TP-040 | Error sweep | AT-REQ-002 | Every 2^42-th angle of a full turn; compare both signed components against an independent Q124 oracle and reproduce the two first maximum witnesses. | `crates/bunny-num/tests/fixed_angle_sweep_tests.rs::at_tp_040_full_turn_error_sweep_reproduces_both_witnesses` |
| AT-TP-041 | Boundary | AT-REQ-030 | Q124 inverse cotangent of each signed output limit on both sides of both poles. | `crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_041_exact_poles_and_signed_overflow_boundaries` |
| AT-TP-042 | Golden vectors | AT-REQ-030 | Signed raw vector values independently checked with 85-digit decimal arithmetic. | `crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_042_signed_golden_bits_symmetry_and_periodicity` |
| AT-TP-043 | Oracle | AT-REQ-030 | Strict Q124 inverse brackets at every sample, including 129 ticks centered on the branch seam. | `crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_043_stratified_angles_stay_inside_the_inverse_oracle_bracket` |

```toml
[[case]]
id = "AT-TP-001"
requirements = ["AT-REQ-008", "AT-REQ-002"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_001_golden_vectors_are_bit_exact"
oracle = "Exact raw sin and cos for 20 cardinal, diagonal, boundary, segment and converted angles."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-002"
requirements = ["AT-REQ-003"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_002_cardinal_angles_are_exact"
oracle = "Exact raw values at the four quarter turns."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-003"
requirements = ["AT-REQ-004", "AT-REQ-001"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_003_negation_symmetry_is_bit_exact"
oracle = "Bit equality of sin(-a) with -sin(a) and cos(-a) with cos(a) over 20 000 seeded angles."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-004"
requirements = ["AT-REQ-002"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_004_error_is_within_one_raw_unit"
oracle = "At most one raw unit from f64 sine and cosine over seeded and segment-aligned angles."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-008"
requirements = ["AT-REQ-002"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_004b_pythagorean_identity_holds_within_the_bound"
oracle = "sin^2 + cos^2 stays within the drift two errors of one raw unit allow."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-005"
requirements = ["AT-REQ-005", "AT-REQ-001"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_005_turns_wrap_exactly"
oracle = "Exact raw angles for fractional, multi-turn and negative turns, and wrapping arithmetic."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-006"
requirements = ["AT-REQ-006"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_006_whole_quarter_degrees_convert_exactly"
oracle = "Exact raw angles for 0, +-90, 180, 270, 360 and 450 degrees."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-007"
requirements = ["AT-REQ-007"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_007_radians_round_to_the_nearest_unit_symmetrically"
oracle = "from_radians(-x) equals the wrapped negation of from_radians(x) over 20 000 seeded values."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-009"
requirements = ["AT-REQ-009"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tests.rs::at_tp_009_an_exact_tie_in_the_last_rounding_goes_to_even"
oracle = "Six quarter-wave positions whose interpolated sine is exactly half a raw unit above an integer (three even, three odd, found by bisection over a replica of the interpolation) give the even neighbour from `sin` and from `cos` at the mirrored angle; rounding ties away from zero or toward zero fails."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-010"
requirements = ["AT-REQ-010"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_010_turns_and_degrees_are_rounded_once_to_nearest_even"
oracle = "Exact rational rounded by u128 quotient and remainder, over seeded angles and eight listed tie values, each with one unit either side; ties are sampled, not exhausted."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-011"
requirements = ["AT-REQ-011"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_011_radians_are_within_half_a_unit_and_two_to_the_minus_thirty"
oracle = "Independent 124-bit oracle with pi by Machin's formula."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-012"
requirements = ["AT-REQ-012"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_012_turn_round_trips_are_exact"
oracle = "rem_euclid of the turns and the exactly rounded multiple of 2^32 units."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-013"
requirements = ["AT-REQ-013"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_013_atan2_is_within_half_a_unit_and_two_to_the_minus_nine"
oracle = "Independent 124-bit oracle (Machin pi, Taylor atan) over seeded and boundary directions."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-014"
requirements = ["AT-REQ-013", "AT-REQ-014"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_014_atan2_axes_diagonals_branch_and_origin"
oracle = "Hand-derived exact angles, None at the origin, one raw unit either side of the x axis."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-015"
requirements = ["AT-REQ-014"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_015_atan2_symmetries_and_scale_are_bit_exact"
oracle = "Bit equality with the wrapped conjugate, mirror, swap and doubled results."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-016"
requirements = ["AT-REQ-008", "AT-REQ-010", "AT-REQ-011", "AT-REQ-013"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_tests.rs::at_tp_016_golden_vectors_are_bit_exact"
oracle = "Correctly rounded raw values from a 60-digit decimal model."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-017"
requirements = ["AT-REQ-010", "AT-REQ-011", "AT-REQ-013", "AT-REQ-014"]
evidence = "manual-audit"
artifact = "docs/topics/angle-trigonometry/test-plan.md#mutation-checks"
oracle = "Each rule broken on purpose makes at least one implemented case fail."
tier = "manual"
status = "implemented"

[[case]]
id = "AT-TP-030"
requirements = ["AT-REQ-020"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_030_atan_is_atan2_over_one_and_within_its_bound"
oracle = "Bit equality with atan2(x, 1.0) and the 124-bit oracle over seeded and boundary ratios."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-031"
requirements = ["AT-REQ-020"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_031_atan_exact_values_range_and_odd_symmetry"
oracle = "Exact angles at 0 and +-1, signed range, odd symmetry, extremes inside the quarter turns."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-032"
requirements = ["AT-REQ-021"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_032_asin_and_acos_refuse_ratios_outside_minus_one_to_one"
oracle = "None one raw unit outside +-1.0 and at the extremes; Some at and inside them."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-033"
requirements = ["AT-REQ-022"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_033_asin_and_acos_are_within_two_thirds_of_a_unit"
oracle = "Independent oracle with a Newton square root over a dense sweep, both ends and seeded ratios."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-034"
requirements = ["AT-REQ-023", "AT-REQ-021"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_034_asin_and_acos_exact_cases_and_one_unit_inside_each_end"
oracle = "Exact quarter-turn multiples at 0 and +-1.0, and one raw unit inside each end."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-035"
requirements = ["AT-REQ-024"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_035_asin_and_acos_identities_are_bit_exact"
oracle = "Bit equality of the complement, odd and mirror identities over the sweep."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-036"
requirements = ["AT-REQ-025"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_036_signed_conversions_round_once_within_their_bounds"
oracle = "Exact signed rational by Euclidean division, and the 124-bit oracle for radians."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-037"
requirements = ["AT-REQ-026", "AT-REQ-025"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_037_signed_conversions_match_the_unsigned_ones_and_negation"
oracle = "Bit equality with the unsigned forms and with negation; the half-turn ends."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-038"
requirements = ["AT-REQ-020", "AT-REQ-022", "AT-REQ-025", "AT-REQ-008"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs::at_tp_038_golden_vectors_are_bit_exact"
oracle = "Correctly rounded raw values from a 60-digit decimal model."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-039"
requirements = ["AT-REQ-020", "AT-REQ-021", "AT-REQ-022", "AT-REQ-024", "AT-REQ-025"]
evidence = "manual-audit"
artifact = "docs/topics/angle-trigonometry/test-plan.md#mutation-checks"
oracle = "Each rule broken on purpose makes at least one of AT-TP-030 to AT-TP-038 fail."
tier = "manual"
status = "implemented"

[[case]]
id = "AT-TP-040"
requirements = ["AT-REQ-002"]
evidence = "test"
oracle = "Independent 124-bit Machin/Taylor sine over a uniform full-turn grid. Check both components, their maximum errors and the first witnesses."
test = "crates/bunny-num/tests/fixed_angle_sweep_tests.rs::at_tp_040_full_turn_error_sweep_reproduces_both_witnesses"
tier = "slow"
status = "implemented"

[[case]]
id = "AT-TP-041"
requirements = ["AT-REQ-030"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_041_exact_poles_and_signed_overflow_boundaries"
oracle = "Q124 inverse cotangent of each signed output limit on both sides of both poles."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-042"
requirements = ["AT-REQ-030"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_042_signed_golden_bits_symmetry_and_periodicity"
oracle = "Signed raw vector values independently checked with 85-digit decimal arithmetic."
tier = "fast"
status = "implemented"

[[case]]
id = "AT-TP-043"
requirements = ["AT-REQ-030"]
evidence = "test"
test = "crates/bunny-num/tests/fixed_angle_tangent_tests.rs::at_tp_043_stratified_angles_stay_inside_the_inverse_oracle_bracket"
oracle = "Strict Q124 inverse brackets at every sample, including 129 ticks centered on the branch seam."
tier = "fast"
status = "implemented"
```

## Mutation Checks

Each rule below was broken on purpose in a local copy of
`crates/bunny-num/src/fixed_angle/conversions_out.rs` or `fixed_angle/atan2.rs`, and
`cargo test --locked --no-fail-fast -p bunny-num --test fixed_angle_inverse_tests` was run;
the source was restored after each. The unmutated source passed every case.

| Mutation | Rule broken | Cases that fail |
| --- | --- | --- |
| `to_turns` floors | Round to nearest | 010, 012, 016 |
| A `to_turns` tie goes half up | Ties to even | 010, 016 |
| A `to_degrees` tie goes half up | Ties to even | 010, 016 |
| A `to_degrees` tie goes down | Ties to even | 010, 016 |
| `to_radians` floors | Round to nearest | 011, 016 |
| `to_radians` uses `2 pi` with 32 fractional bits | `2 pi` with 61 fractional bits | 011, 016 |
| `atan2` runs 64 CORDIC steps | 72 steps | 013, 016 |
| `atan2` runs 70 CORDIC steps | 72 steps | 013 |
| `atan2` floors the sum of step angles | Round to nearest | 013, 016 |
| The first step angle is a sixteenth turn | `atan(1)` is an eighth turn | 013, 014, 015, 016 |
| A swapped octant is added to the quarter turn | `QUARTER_TURN - a` | 013, 015, 016 |
| A mirrored quadrant is added to the half turn | `HALF_TURN - a` | 013, 014, 015, 016 |
| The sign of `y` is ignored | Conjugation | 013, 014, 015, 016 |
| The origin gives `ZERO` | `None` at the origin | 014, 015 |

The cases AT-TP-030 to AT-TP-038 were checked the same way against
`fixed_angle/inverse_ratio.rs`, `fixed_angle/conversions_out.rs` and `fixed_angle/atan2.rs`,
running `cargo test --locked -q --no-fail-fast -p bunny-num --test fixed_angle_inverse_ratio_tests
--test fixed_angle_inverse_tests`. The `atan2` mutations above were run again after
`atan2.rs` was refactored to share its fold with `asin` and `acos`; each still fails the
cases listed above, and the new cases listed here as well.

| Mutation | Rule broken | Cases that fail |
| --- | --- | --- |
| `asin` and `acos` take the floor root at Q32.32, without the 32 extra bits | Legs 32 bits wider | 033, 034, 038 |
| `asin` and `acos` refuse `±1.0` | `\|x\| <= 1.0` accepted | 032, 033, 034, 035 |
| The floor root plus one | Floor square root | 038 only: the error stays inside `2/3`, so only the goldens see it |
| `asin` takes the `acos` direction | `(sqrt(1 - x²), x)` | 033, 034, 035, 038 |
| `acos` puts the sign of `x` on `y` | `(x, sqrt(1 - x²))` | 033, 034, 035, 038 |
| `atan` divides by `0.5` | `atan2(x, 1.0)` | 030, 031, 038 |
| `atan` ignores the sign of `x` | Odd symmetry | 030, 031, 038 |
| The signed forms drop the sign | Signed reading | 036, 037, 038 |
| The half turn reads as `+1/2` | `[-1/2, 1/2)` | 036, 037, 038 |
| A signed degrees tie goes up | Ties to even | 036, 037 |
| Signed turns floor the magnitude | Round to nearest | 036, 037, 038 |
| Signed radians use `2 pi` with 32 fractional bits | `2 pi` with 61 fractional bits | 036, 037, 038 |
| `atan2` runs 64 CORDIC steps | 72 steps | 013, 016, 030, 033, 038 |
| `atan2` runs 70 CORDIC steps | 72 steps | 013, 030 |
| `atan2` floors the sum of step angles | Round to nearest | 013, 016, 030, 033, 038 |
| The first step angle is a sixteenth turn | `atan(1)` is an eighth turn | 013 to 016, 030, 031, 033, 034, 038 |
| A swapped octant is added to the quarter turn | `QUARTER_TURN - a` | 013, 015, 016, 030, 031, 033, 034, 035, 038 |
| A mirrored quadrant is added to the half turn | `HALF_TURN - a` | 013 to 016, 033, 034, 035, 038 |
| The sign of `y` is ignored | Conjugation | 013 to 016, 030, 031, 033, 034, 035, 038 |

The origin mutation of the first table was not run again: the origin check is unchanged.

## Oracles For The Conversions Out And Atan2

`crates/bunny-num/tests/angle_oracle/mod.rs` is unsigned fixed point with 124 fractional
bits in `u128`. It derives `pi` by Machin's formula, `16 atan(1/5) - 4 atan(1/239)`, and
`atan(n / d)` by its Taylor series, reducing arguments above `1/2` by
`atan(z) = pi/4 - atan((1 - z) / (1 + z))`; division is binary long division. It shares no
algorithm, constant or helper with the kernel, which uses CORDIC, a compile-time step table
scaled by `round(2^127 / 2 pi)`, and `round(2 pi 2^61)`. Its own error is below `2^-100` of
an output unit; the tests allow two units of `2^-32` of an output unit for it. `to_turns`
and `to_degrees` are checked against the exact rational rounded by `u128` quotient and
remainder (the kernel rounds by a shift and a mask).

The golden vectors of AT-TP-016 are inline in
`crates/bunny-num/tests/fixed_angle_inverse_tests.rs`. Each is the correctly rounded value
from a separate 60-digit Python `decimal` model (Machin `pi`, Taylor `atan`), which is not
committed; it is posted on the pull request. For every `atan2` and `to_radians` golden the
exact value is at least 0.02 raw units from a rounding boundary, so the kernel's bound
forces the nearest value.

## Oracles For Atan, Asin, Acos And The Signed Conversions

`atan` is checked against `angle_oracle::Oracle::atan2(x, 1.0)` and the signed radians
against `Oracle::radians` of the magnitude, negated. `crates/bunny-num/tests/inverse_oracle/mod.rs`
adds `asin` and `acos`: the cosine leg `sqrt(1 - x²)` with 124 fractional bits is the exact
floor square root of a 248-bit number, by integer Newton iteration from above over the
oracle's binary long division, and the angle is the oracle's Taylor `atan`. The kernel
takes `u128::isqrt` of a 128-bit radicand and runs CORDIC; the two share no algorithm,
constant or helper. The oracle's error is below `2^-50` of an angle unit. The signed turns
and degrees are checked against the exact signed rational rounded by `i128` Euclidean
quotient and remainder (the kernel rounds the magnitude by a shift and a mask, then applies
the sign).

The golden vectors of AT-TP-038 are inline in
`crates/bunny-num/tests/fixed_angle_inverse_ratio_tests.rs`. They were recorded from the
implementation and each checked against a separate 60-digit Python `decimal` model (Machin
`pi`, Taylor `atan`, `Decimal.sqrt`), which is not committed; it is posted on the pull
request. Every `atan` and signed golden is the correctly rounded value and forced by its
bound. Of the `asin` and `acos` goldens, those whose exact angle is within `1/3` of a unit
of an integer are forced to it; the others pin the kernel's bits, and at `-0.875` they are
the other neighbour.

## Oracle For The Full-Turn Error Sweep

AT-TP-040 calls the public kernel for every sample, including each quadrant. The oracle
in `crates/bunny-num/tests/sine_oracle/mod.rs` computes quarter-wave sine independently
from Machin’s formula for π and a Taylor series with 124 fractional bits. Complementary
angles give cosine, and quarter-turn identities give the signs. The sweep compares
signed components before taking absolute errors. Ties go to the smallest unsigned input.

The largest loss in the oracle comes from truncating π before multiplying by the
quarter-wave position (at most `2^32`), below `2^-60` raw units from this step.
The remaining series and fixed-point roundings are far below a billionth of a raw unit.
As a separate check at the two recorded maxima, a 65-digit decimal series gives
`4293409282.50004657213872307064985123312856…` raw units and the kernel returns
`4293409282`. The test pins the first witnesses and their errors floored to nano-raw
units. Its sample set contains no angles between adjacent grid points.

## Checked tangent oracle

AT-TP-041 and AT-TP-043 compare the original angle to inverse cotangents computed with
`angle_oracle`'s 124-fraction-bit arithmetic. The kernel uses neither the oracle's Machin
formula nor its arctangent series. For a returned magnitude of `m` raw units, the input's
radian pole distance must lie above inverse cotangent of `(m+1)/2³²` and, when `m > 1`,
below inverse cotangent of `(m−1)/2³²`. The sign check and nonnegative exact magnitude
give the lower bound directly for `m ≤ 1`. Both angle comparisons reserve 2⁻¹⁰⁶ radians
for the oracle's own error **inside** the bracket. Separately, comparing with the exact
positive or negative signed limit checks the return domain. The oracle retains the
full Q124 angle even near a pole.

AT-TP-042 pins signed outputs from an independent 85-digit decimal computation.
AT-TP-043 checks the sign, odd symmetry and half-turn period across the full encoded
domain using a fixed seed, stratified distances from the pole and 129 consecutive
distances at each of the first finite distance, the algorithm seam and an eighth turn.
The same tests run on the native determinism matrix and Headless Node/WebAssembly.
The proof for untested inputs is in the [angle chapter](README.md#checked-tangent).

## Determinism Obligations And Evidence

`sin_cos` uses only integer arithmetic on a table computed at compile time by integer code:
no floating point, platform math library, randomness or hardware-dependent instruction is
involved, so the golden vectors in AT-TP-001 must hold bit for bit on every target. The
tests carry `wasm_bindgen_test`, so the same assertions run in the headless WASM gate. The
error-bound test (AT-TP-004) uses `f64` only as an oracle in test code; it never feeds a
result.

## Gaps

- AT-TP-010, AT-TP-011 and AT-TP-013 sample inputs; they are not exhaustive. The bounds of
  `to_radians` and `atan2` rest on the error analyses in the living reference, which the
  samples check.
- AT-TP-030, AT-TP-033 and AT-TP-036 sample inputs; AT-TP-033 covers every `2^18`-th
  ratio of the `2^33 + 1` in the domain and the 2 048 at each end, not all of them. The
  `asin` and `acos` bound rests on the error analysis in the living reference; the
  measured worst case it reports applies to that set only.
- AT-TP-004 samples angles; it is not exhaustive over all `2^64` angles. The interpolation
  error analysis (cubic Hermite error at most `h^4 / 384` for segment width
  `h = π / 2048`, about `1.4e-14`) is the argument for angles between samples.

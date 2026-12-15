# Finite Binary64 Profile (`bunny.binary64.finite/v1`)

`bunny-num` implements the ratified finite IEEE 754 binary64 numerical profile
`bunny.binary64.finite/v1` (`BINARY64_FINITE_PROFILE_ID`) from §4 of
[`docs/design/0008-numerical-contract.md`](../../design/0008-numerical-contract.md).
The profile provides bounded, lossless decimal literal parsing, exact rational
classification, a finite binary64 value domain with bit equality and total
order, three explicit conversion policies with exact/rounded outcomes,
policy-aware canonical text formatting, and a language-neutral JSON Lines
conformance corpus. It defines no binary64 arithmetic.

## Bounded Lossless Literal

`DecimalLiteral::parse` borrows `&str` and never allocates. It accepts one
strict core decimal grammar:

```text
[-] digits [. digits] [(e|E) [+-] digits]
```

with at least one ASCII digit on each side of a decimal point when present.
`MAX_LITERAL_BYTES` is checked before grammar validation, so oversized inputs
return `ConversionError::ResourceExhausted` even if their bytes would also be
malformed. Within the byte limit, `NaN`, `Infinity`, leading `+`, whitespace,
underscores, and non-decimal bases are refused with `ConversionError::Malformed`.

Resource bounds are explicit, host-independent, and accommodate every canonical
output permitted by the profile (amendment A3):

| Constant | Limit | Rationale |
| --- | --- | --- |
| `MAX_LITERAL_BYTES` | `2_048` | Accommodates `-2^-1074` exact expansion (1,077 bytes) with headroom. |
| `MAX_SIGNIFICANT_DIGITS` | `1_024` | Accommodates the 767-significant-digit worst-case exact expansion. |
| `MAX_EXPONENT_ABS` | `100_000` | Prevents exponent overflow while accommodating any finite/subnormal spelling. |

Inputs exceeding any bound are refused with `ConversionError::ResourceExhausted`
without allocating.

## Exact Classification

`DecimalLiteral::classify_binary64` classifies a literal's exact rational value
independent of spelling (`9007199254740993`, `9007199254740993.0`, and
`9007199254740993e0` all classify as `Binary64Class::Rounds { integral: true }`;
`1e22` classifies as `Binary64Class::Exact { integral: true }`):

- `Zero { negative }` for exact zero with preserved sign (`-0`, `-0.0`, `-0e5`).
- `Exact { integral }` for nonzero literals exactly representable in binary64.
- `Rounds { integral }` for nonzero literals that round to a nonzero finite value.
- `Underflows` for nonzero literals whose magnitude rounds to zero.
- `Overflows` for nonzero literals whose magnitude rounds above `Binary64Finite::MAX`.

## Value Domain, Equality, and Ordering

`Binary64Finite` holds a private canonical `u64` bit pattern covering all finite
IEEE 754 binary64 values (including subnormals and both signed zeros) and
excluding `NaN` and `±Infinity`:

- **Equality (`Eq`, `Hash`):** bit equality, so `-0.0 != +0.0`.
- **Ordering (`Ord`):** total numeric order with `-0.0 < +0.0`.
- **Canonical encoding:** the 64-bit IEEE 754 pattern (`to_bits() -> u64`).
  Byte order and digest framing belong to the consumer's codec.
- **Boundary conversions:** `try_from_f64` and `to_f64` are the only sites that
  touch `f64`. Parsing, classification, conversion, and formatting are
  integer-only (`BigUint` on the stack, zero `alloc`, zero `unsafe`).

## Conversion Policies

`ConversionPolicy` is a closed v1 set with stable string identifiers:

| Policy | ID | Integral literal | Non-integral literal | Nonzero rounding to zero |
| --- | --- | --- | --- | --- |
| `Exact` | `"exact"` | `Exact` only; else `PrecisionLoss` | `Exact` only; else `PrecisionLoss` | `Underflow` |
| `RoundNearestTiesEven` | `"round-nearest-ties-even"` | `Exact` if exact, else `Rounded` | `Exact` if exact, else `Rounded` | `Rounded` to signed zero |
| `ExactIntegralOtherwiseRound` | `"exact-integral-otherwise-round"` | `Exact` only; else `PrecisionLoss` | `Exact` if exact, else `Rounded` | `Underflow` |

Overflow is refused with `ConversionError::Overflow` under every policy.
Outcome (`ConversionOutcome::Exact` vs `ConversionOutcome::Rounded`) always
reports what actually happened to the input, independent of policy (amendment A1).

## Canonical Text

`Binary64Finite::canonical_text(policy)` and `format_canonical(value, policy, out)`
produce policy-aware canonical text without allocating. Every value satisfies
Closure, Round-trip, Uniqueness, and Idempotence (amendment A2):

- Signed zeros always format as `"0.0"` and `"-0.0"`.
- `Exact` writes the exact decimal expansion for every value (integral values
  end in `".0"`; non-integral values write exact fixed-point digits with no
  trailing zeros, up to 1,074 fractional positions for `2^-1074`).
- `ExactIntegralOtherwiseRound` writes the exact decimal expansion (`".0"`) for
  integral values (up to 309 digits + `".0"`) and shortest round-trip digits
  for non-integral values.
- `RoundNearestTiesEven` writes shortest round-trip digits (Dragon4, ties to
  closer value, exact ties to even last digit): fixed-point for `-6 <= exp10 < 21`
  (with `".0"` on integral values, preserving `"1.0"`), and lowercase scientific
  `d[.ddd]e[-]exp` otherwise.

## Conformance Corpus and MSRV

The language-neutral JSON Lines corpus lives at
`crates/bunny-num/corpus/binary64_finite_v1.jsonl` and ships inside the
published `bunny-num` crate. `bunny-num` declares `rust-version = "1.88"` and is
verified on Rust `1.88.0` (crate check via `-p bunny-num`, `--no-default-features`,
tests, and unpacked `.crate` build) in CI.

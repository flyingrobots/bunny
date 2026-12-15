# Numeric Constitution — Versioned Numerical Profiles

This document defines the numerical law for Bunny's versioned numerical profiles.
When this document and implementation disagree, one of them is wrong. Usually both need tests.

## General Articles (Profile Family)

1. **Three-way separation:** For profiles that adopt the bounded lossless literal form
   (starting with `bunny.binary64.finite/v1`), a parse boundary produces a bounded, lossless
   literal and stops; no conversion happens until the target profile and its conversion
   policy are known. Representation determinism and computation determinism are separate
   guarantees. *(Existing direct Q32.32 parsing in `bunny-codec`'s `bunny-decimal-q32-32/1`
   is an explicit legacy exception left untouched until its own migration proposal.)*
2. **Binding ownership:** Bunny owns numerical semantics for the ecosystem as explicitly
   identified, versioned profiles under the `bunny.` namespace. Consumers select a profile
   and a conversion policy; they do not reinvent conversion algorithms, exactness tests, or
   canonical number formatting downstream.
3. **Conformance:** Every profile ships executable golden vectors; cross-language profiles
   carry a language-neutral JSON Lines conformance corpus inside `bunny-num`.

## Part 1: Finite Binary64 (`bunny.binary64.finite/v1`)

`bunny.binary64.finite/v1` (`BINARY64_FINITE_PROFILE_ID`) governs finite IEEE 754 binary64
values (`Binary64Finite`) with no arithmetic:

- **Domain:** Finite binary64 including both signed zeros and subnormals; `NaN` and infinities
  are excluded.
- **Equality and ordering:** Bit equality (`-0.0 != +0.0`) and total numeric order
  (`-0.0 < +0.0`).
- **Integer-only conversion:** Parsing (`DecimalLiteral`), exact classification
  (`Binary64Class`), conversion under `ConversionPolicy` (`Exact`, `RoundNearestTiesEven`,
  `ExactIntegralOtherwiseRound`), and policy-aware canonical formatting run in `#![no_std]`
  with zero `alloc`, zero `unsafe`, and zero float arithmetic. Native `f64` appears only at
  `try_from_f64` and `to_f64`.
- **Canonical text:** Defined per policy and guaranteed to satisfy Closure, Round-trip,
  Uniqueness, and Idempotence within the parser's resource bounds.
- **Living specification and corpus:** [`docs/topics/finite-binary64/`](topics/finite-binary64/)
  and `crates/bunny-num/corpus/binary64_finite_v1.jsonl`.

## Part 2: Deterministic Q32.32 Math

`docs/topics/coordinate-law/` defines what canonical Q32.32 numbers mean when they are
used as coordinates, vectors, directions, normals, transforms, projections, or
viewport values.

## Canonical Type

Use a private newtype:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedQ32_32(i64);
```

Required associated constants:

```rust
impl FixedQ32_32 {
    pub const FRACTIONAL_BITS: u32 = 32;
    pub const SCALE: i128 = 1_i128 << Self::FRACTIONAL_BITS;
    pub const MIN_RAW: i64 = i64::MIN;
    pub const MAX_RAW: i64 = i64::MAX;

    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> i64 {
        self.0
    }
}
```

Do not expose the field publicly. A compatibility accessor such as `to_raw` may
exist, but `raw` is the canonical name in this document.

## Raw Representation

- Signed two's-complement `i64` raw value.
- Lower 32 bits are fractional.
- Upper signed bits represent the integer component.
- Serialization writes the raw `i64` in the project-selected byte order.
- Textual debug formatting is not canonical serialization.

## Construction Policy

Construction must be explicit:

- `from_raw(i64)` preserves exact raw bits.
- `from_i32`, `from_i64`, or similar integer constructors must check or document range.
- Validated float ingress is a boundary operation that must reject `NaN`, `+∞`,
  `-∞`, and values outside representable range.
- Float ingress must document rounding mode and must not be used inside core canonical algorithms.
- Saturating float conversion helpers may exist only when their names or docs
  make the saturation policy explicit. They must not be used where API
  validation claims rejection.

## Rounding Policy

Default rounding is **Banker's Rounding / ties-to-even**.

At a discarded-bit boundary:

1. If the discarded value is less than half, round toward zero-magnitude truncation result.
2. If the discarded value is greater than half, round away from the truncation result.
3. If exactly half, choose the result whose least significant retained bit is even.
4. Negative values use the same mathematical ties-to-even rule, not ad hoc sign hacks.

Required tests:

- positive less-than-half
- positive greater-than-half
- positive exact-half to even
- positive exact-half to odd
- negative less-than-half
- negative greater-than-half
- negative exact-half to even
- negative exact-half to odd

Each required test maps to a named test, for every rounding site, in
[`topics/fixed-point-rounding/test-plan.md`](topics/fixed-point-rounding/test-plan.md).

## Intermediate Width

All multiplication and division implementations must use `i128` intermediates unless a local proof demonstrates no overflow before the final policy step.

## Overflow Policy

Every arithmetic operation must declare one of these policies:

### Checked

Returns an error or `Option::None` when the exact mathematical result is not representable.

Use for:

- geometry predicate inputs
- construction from external data
- transformations where overflow invalidates the result

### Saturating

Clamps to `MIN_RAW` or `MAX_RAW`.

Use only when the API explicitly defines saturation as meaningful. Saturation is deterministic, but it can turn invalid geometry into plausible garbage.

### Proven-Infallible

The function documents a local invariant proving overflow cannot occur.

Use for:

- bounded loops
- normalized values
- operations on prevalidated ranges

Proof must be close to the code. Distant tribal knowledge is not a proof.

## Current Public Overflow Audit

Bunny exposes both saturating convenience operators and checked APIs. Geometry
and query algorithms should use checked APIs whenever overflow would invalidate
the geometric predicate.

| API Surface | Policy | Contract |
| --- | --- | --- |
| `FixedQ32_32::from_raw` | Proven-infallible | Preserves the supplied raw `i64` bits exactly. |
| `FixedQ32_32::raw` / `to_raw` | Proven-infallible | Returns the stored raw `i64` bits exactly. |
| `FixedQ32_32::try_from_f32` / `TryFrom<f32>` | Checked | Rejects non-finite and out-of-range float ingress. |
| `FixedQ32_32::from_f32` | Saturating | Maps `NaN` to zero and clamps infinities or out-of-range finite values. |
| `FixedQ32_32::sqrt` | Checked | Returns `None` for negative inputs. |
| `FixedQ32_32::checked_add` / `checked_sub` / `checked_neg` | Checked | Returns `None` when the exact raw result is outside `i64`. |
| `FixedQ32_32::checked_mul` | Checked | Uses Q64.64 intermediate math, ties-to-even rounding, then rejects out-of-range results. |
| `FixedQ32_32::checked_div` | Checked | Returns `None` for division by zero or out-of-range quotient. |
| `FixedDivisor::new` / `FixedDivisor::checked_div` | Checked | `new` returns `None` for a zero divisor; `checked_div` returns exactly the bits of `FixedQ32_32::checked_div`, ties to even. |
| `FixedQ32_32::lerp` / `inverse_lerp` / `remap` / `from_ratio` | Checked | One rounding of an exact wide intermediate, ties to even; `None` for a degenerate range (`inverse_lerp`, `remap`), a zero denominator (`from_ratio`) or a result outside Q32.32 (`docs/topics/lerp/`). |
| `FixedQ32_32::checked_clamp` | Checked | Exact; `None` when `lo > hi`. `Ord::clamp` panics on that input, and `Ord::min` / `Ord::max` are exact. |
| `FixedQ32_32::to_f32` / `to_f32` | Proven-infallible | Lossy egress to the nearest `f32`, ties to even; every `i64` is in `f32` range. |
| `Add` / `Sub` / `Neg` / `Mul` / `Div` operators | Saturating | Clamp to `MIN_RAW` or `MAX_RAW`; division by zero saturates by sign, with `0 / 0 = 0`. |
| `FixedVec2` / `FixedVec3` arithmetic operators | Saturating | Compose saturating scalar operators component-wise. |
| `FixedVec2::length` / `FixedVec3::length` | Checked | Uses wide raw-square accumulation and returns `None` if the length cannot fit in Q32.32. |
| `FixedVec2::try_from_float` / `FixedVec3::try_from_float` | Checked | Rejects invalid float components before fixed-point ingress. |
| `FixedAngle` arithmetic, conversions and `sin_cos` | Proven-infallible | Every `u64` is an angle and arithmetic wraps at a full turn; `from_degrees` and `from_radians` round half up on the magnitude (`docs/topics/angle-trigonometry/`). |
| `bunny-query` ray/sphere and ray/triangle intersections | Checked predicate math | Return `None` when intermediate ray math overflows. |
| `bunny-query::ray_intersects_aabb` | Checked, then exact | A slab distance that overflows saturates by sign; on that path the hit is decided with exact `i128` rationals, so saturation never creates a hit. Hits without overflow are bit-identical to the checked-only version (flyingrobots/bunny#211). |
| `bunny-query::TraceRay::box_entry` | Floor, saturating, conservative | The entry bound is the floor of each slab's lower bound, so it never exceeds the exact entry; the slab upper bound is `floor(far * (r + 1) / 2^31) + 1` and saturates at `u64::MAX`, which can only widen the box and never rejects a box the ray reaches. A box whose minimum is above its maximum is not refused (`docs/topics/ray-tracing/`). |
| `bunny-query::TraceRay::hit_triangle` / `hit_sphere` / `hit_disc` / `hit_cylinder` / `hit_box` | Exact, then floor | Every intermediate fits `i128` (or a 256-bit integer) by the documented domain bounds, so nothing overflows or saturates. The reported distance is the floor of the true distance in raw units; a hit whose distance is outside the requested range, or for the triangle outside `i64`, is a miss (`docs/topics/ray-tracing/`). |
| `bunny-query::ShapeFrame::to_object` / `to_world` | Checked | Exact `i128` dot products (a lengthened direction divided by `2^k` first) rounded once, ties to even; `ObjectRay::world_distance` floors exactly, `object_distance` saturates; a result outside the trace domain or Q32.32 is a typed `ShapeFrameError` (`docs/topics/shape-frame/`). |
| `bunny-query` closest-point helpers | Saturating today | Open audit path: these APIs return values, not `Result`/`Option`, so overflow cannot yet be reported distinctly. |
| `bunny-mesh` quantization | Proven-infallible within `i128` intermediates | Uses wide ratio math; outside points clamp to quantized endpoints. |
| `bunny-mesh` dequantization | Proven-infallible with endpoint clamps | Uses wide ratio math and clamps final raw reconstruction into `i64`. |
| `bunny-geom` box helpers (`bunny-bounds/1`) and `bunny-mesh::mesh_bounds` | Checked | Exact minima and maxima; margins and radii added in `i128` and a result outside `i64` is `BoundsError::OutOfRange`, never saturated; inverted input boxes are refused; the bounding sphere's centre rounds ties to even and its radius rounds outward (`docs/topics/bounding-volumes/`). |

The remaining risky surface is value-returning closest-point query math. Future
query APIs that need to distinguish "valid closest point" from "arithmetic
overflow" should add checked variants rather than weakening the existing
deterministic value-returning functions.

## Division Policy

Division by zero is domain-invalid. It must not panic.

Allowed outcomes:

- `Result<T, NumericError::DivisionByZero>`
- `Option::None`
- documented invalid construction rejection

Saturating division by zero is banned in core geometry unless an algorithm-specific document proves it is the canonical rule.

## Multiplication Policy

Multiplication algorithm:

1. Promote operands to `i128`.
2. Multiply exact raw values.
3. Round from Q64.64 back to Q32.32 using ties-to-even.
4. Apply the declared overflow policy.

The shift and rounding order is part of the API contract. Do not "optimize" it into a different result.

## Equality and Ordering

Equality and ordering compare raw canonical values.

There is no epsilon equality in canonical fixed-point math. Epsilon belongs in lossy boundary adapters or visualization, not in the core truth model.

## Deterministic Test Vectors

Every numeric crate should contain a golden-vector test file covering:

- raw round trips
- integer construction boundaries
- float ingress rejection cases, if float ingress exists
- addition boundaries
- subtraction boundaries
- multiplication rounding
- division rounding
- negative ties
- min/max saturation or checked overflow
- canonical serialization

Recommended location:

```text
crates/<crate>/tests/golden_vectors.rs
```

## Reference Implementation Requirement

Optimized arithmetic must have a simple reference implementation or externally generated golden vectors.

The optimized implementation may be clever. The reference must be boring.

**Sensei's Wisdom™**: One clever implementation is a magic trick. Two equivalent implementations plus golden vectors is engineering.

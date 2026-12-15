# 0008 — Numerical contract: versioned numerical profiles owned by Bunny

Status: **Ratified with amendments A1–A4 by James Ross (`flyingrobots`) on 2026-12-14** (recording flyingrobots/bunny#519); originally drafted 2026-12-09. Nothing in this document is implemented yet, and merging this document changes no code, wire format, schema or fixture. Statements about pre-implementation behaviour cite [0007 — Numerical policy inventory](0007-numerical-policy-inventory.md). The ratified rules land in the living references ([`NUMERIC_CONSTITUTION.md`](../NUMERIC_CONSTITUTION.md), [`CODE_STANDARDS.md`](../../CODE_STANDARDS.md), and topic chapters) only together with the code and tests that make them true (flyingrobots/bunny#520), as [`PROCESS.md`](../PROCESS.md) requires.

## Contents

- [Executive summary](#executive-summary)
- [1. Motivation and scope](#1-motivation-and-scope)
- [2. Literal, value and representation](#2-literal-value-and-representation)
- [3. Ownership and the binding rule](#3-ownership-and-the-binding-rule)
- [4. The first deliverable](#4-the-first-deliverable)
- [5. The long-term profile family](#5-the-long-term-profile-family)
- [6. The eight concerns and where each is specified](#6-the-eight-concerns-and-where-each-is-specified)
- [7. Cross-language conformance](#7-cross-language-conformance)
- [8. Migration stance](#8-migration-stance)
- [9. Where the inventory contradicts the proposal](#9-where-the-inventory-contradicts-the-proposal)
- [10. Alternatives considered](#10-alternatives-considered)
- [11. Open questions](#11-open-questions)
- [12. Decisions to ratify](#12-decisions-to-ratify)
- [Appendices](#appendices)

## Executive summary

The proposal is that Bunny becomes the one owner of numerical semantics for the ecosystem, as a family of explicitly identified, versioned profiles, and that its first step is small: a bounded, lossless literal form and a finite binary64 profile with selectable conversion policies, which Wesley needs to fix GraphQL `Float` defaults (flyingrobots/wesley#1031). Everything else in the family waits for its own decision.

| Part | What it is | Ratification status (2026-12-14) |
| --- | --- | --- |
| Binding rule | "No repository may independently define numerical semantics already governed by Bunny. Missing numerical capabilities must be proposed upstream rather than reinvented downstream." | Ratified as written (D1) |
| First deliverable (§4) | Lossless literal parsing with resource bounds, exact classification, `bunny.binary64.finite/v1`, explicit conversion policies with precision-loss detection, canonical encoding and round-trip text, pinned conformance vectors | Ratified with amendments A1–A3; scope frozen to §4.1 (D3, D4, D6–D9, D11); implementation in flyingrobots/bunny#520 |
| Long-term family (§5) | `bunny.integer.exact/v1`, `bunny.decimal.exact/v1`, `bunny.q32_32.checked/v1`, `bunny.binary64.ieee/v1` and the Constitution's place for them | Ratified direction only (D4, D12, D14, A4); `bunny.binary64.ieee/v1` reserved and deferred without commitment |
| Migration (§8) | Inventory and deliberate, versioned migration; no existing wire format changes | Ratified stance (D13) |

_Table 1. What ratification covers. The release that Wesley waits for contains only the second row._

The inventory supports the direction and contradicts three assumptions. Bunny today has no binary64, no lossless literal form and no identifier for Q32.32 itself; the identifier `bunny.q32_32.checked/v1` is Ambyte's. Bunny's code standard bans native float in canonical math, so a binary64 profile needs a stated place in that standard. And `wesley-core` taking a dependency on `bunny-num` makes the two repositories depend on each other, through the existing `bunny-wesley` generator, and conflicts on minimum Rust version (Wesley declares 1.88; Bunny declares 1.96), resolved by testing and retaining Rust 1.88 for `bunny-num` (D11, Q10). Section 12 records the owner's ratified rulings on all fourteen decisions and amendments A1–A4.

## 1. Motivation and scope

Numerical questions are being decided again in each repository, and the answers differ. This section says why one contract is proposed and what this document does and does not cover.

### 1.1 Motivation

The inventory found no two repositories with the same rules. Signed zero is preserved in one place, refused in two, collapsed to `+0.0` in a third and to integer `0` in a fourth; underflow is refused by Parley-vous and silently accepted by Wesley; one fixed-point semantics has four names; and Wesley's pull request for `Float` defaults refuses `9007199254740993` and rounds `9007199254740993.0` ([0007, Table 4 and Table 9](0007-numerical-policy-inventory.md#inconsistencies)). Each of those was a reasonable local decision, and together they mean an artifact's numeric meaning depends on which repository last touched it.

The owner's response is one contract with several profiles, not one universal number type. A GraphQL `Float` stays binary64, a simulation coordinate stays Q32.32, and a transport stays lossless; what changes is that each of those behaviours has one owner, one identifier and one set of conformance vectors.

### 1.2 Scope

This document proposes the ownership model, the terms, the first deliverable in enough detail to write its test plan, and the shape of the long-term family. It contains no implementation. Type and function sketches are labelled illustrative and are not an API proposal.

Out of scope: any change to an existing wire format, schema, fixture or published crate; any arithmetic design for binary64; GraphQL grammar and schema semantics, which stay in Wesley; and the migration of any existing consumer, each of which needs its own issue in the repository concerned.

A reader who stops here should know that this is a proposal about who owns numbers and what is built first, and that it changes nothing by being merged.

## 2. Literal, value and representation

The proposal separates three things that current code tends to merge: what was written, what it means, and how it is encoded. This section defines the terms the rest of the document uses.

| Term | Meaning | Example |
| --- | --- | --- |
| Literal | The numeral as written, held without loss: sign, coefficient digits, radix and exponent. | `-0.0`, `1e0`, `9007199254740993` |
| Value | The literal's meaning under a declared numerical type: a member of that type's value domain. | The real number 1; negative zero in binary64 |
| Representation | How a value is encoded, computed on and hashed. | The 64 bits `3ff0000000000000`; a raw `i64` |
| Profile | A named, versioned specification of one value domain with its parsing, conversion, rounding, equality, ordering, canonical encoding, overflow, underflow and exceptional-value rules, and its arithmetic if it computes. | `bunny.binary64.finite/v1` (ratified) |
| Conversion policy | A named rule, within a profile, for turning a literal or a value of another profile into a value: what is exact, what may round and how, and what is refused. | `RoundNearestTiesEven` (ratified) |
| Admission | A consumer's decision about which inputs it accepts. Selecting a policy is an admission decision; the policy's mathematics is not. | Wesley refusing `1e300` |

_Table 2. Terms. The separation that matters most is between a profile's value domain and a consumer's admission decision._

Two rules follow, both ratified. First, a parse boundary produces a lossless literal and stops: **no conversion happens until the declared type and its conversion policy are known.** Wesley's pull request shows the cost of the alternative, where `parse::<f64>` runs first and the exactness question can no longer be asked ([0007, Table 3](0007-numerical-policy-inventory.md#wesley)). Second, **representation determinism and computation determinism are separate guarantees.** A profile can promise that equal values always encode to the same bytes without promising that arithmetic on them gives the same bits on every target; `bunny.binary64.finite/v1` promises the first and has no arithmetic at all.

The lossless form has explicit resource bounds. The literal is bounded in digits, exponent magnitude, and total input length; a literal beyond a bound is refused with a typed error, and no bound depends on the host. Bunny's decimal rule already refuses computed values with more than 28 significant fractional digits, and Parley-vous caps integers at 4,096 digits ([0007, Table 2 and Table 7](0007-numerical-policy-inventory.md#bunny)); the bounds for the new form are set in flyingrobots/bunny#520 subject to amendment A3 (Q3).

## 3. Ownership and the binding rule

Numerical semantics get one owner, and every other repository selects from what that owner provides. This section states the rule, the responsibilities, and what the rule does to dependencies and releases.

### 3.1 The binding rule

The owner's statement, proposed as binding on every repository in the ecosystem:

> No repository may independently define numerical semantics already governed by Bunny. Missing numerical capabilities must be proposed upstream rather than reinvented downstream.

"Bunny supplies the mathematics. Consumers declare their numerical contract." A consumer chooses a profile and a conversion policy and implements neither.

### 3.2 Responsibilities

Table 3 is the owner's revised division of responsibility. It replaces his earlier proposal that Continuum own the normative contract and Wesley provide reference codecs.

| Repository | Owns | Does not own |
| --- | --- | --- |
| Bunny | Numerical types, representations, arithmetic, conversions, canonical numeric encodings, numerical conformance vectors | Any consumer's grammar, schema semantics or admission decision |
| Wesley | Schema semantics, GraphQL grammar, type-directed selection of numerical profiles and policies, generated codecs | Conversion algorithms; exactness tests; number formatting rules |
| Continuum | Binding numerical profile identities into the protocol | The profiles' content |
| Ambyte | Language-level numerical semantics and permitted operations | The arithmetic it permits |
| Echo | Execution according to pinned numerical profiles | Defining a profile |
| Parley-vous, Reader | Lossless transport and observation of numerical values | Conversion or rounding of what they carry |

_Table 3. Proposed responsibilities. Each repository keeps the decisions only it can make and gives up the mathematics._

Continuum's role is narrow and it gets no numerical text of its own. Where a number's meaning affects an artifact's identity or execution, the artifact carries the profile identifier, so that changing a rounding rule is a new identifier and a visible, versioned semantic change. Ambyte's specification already asks for this of itself: before a compiler fold can claim the fixed-point profile, "its accepted representation and capability must be explicit and hash-bound" ([0007, Table 5](0007-numerical-policy-inventory.md#ambyte-and-edict)). Continuum's four authored families bind no numerical identity today ([0007, Table 8](0007-numerical-policy-inventory.md#continuum)).

### 3.3 Dependency direction

`bunny-num` must not depend on Wesley or on any consumer. It has no dependencies today, so `wesley-core` depending on it creates no crate cycle. Figure 1 shows the crates and the one edge this proposal adds.

```mermaid
flowchart LR
  WC[wesley-core] -->|proposed| BN[bunny-num]
  BW[bunny-wesley] -->|"exists: =0.3.0-alpha.4"| WC
  AM[amblicit-syntax] -->|"exists: =0.6.0"| BN
  WM[warp-math] -->|"exists: =0.6.0"| BN
  BC[bunny-codec] -->|exists: path| BN
```

_Figure 1. Crate dependencies around `bunny-num` (conceptual; only the crates that matter here). The graph stays acyclic, but the Bunny and Wesley repositories then depend on each other through `bunny-wesley`._

The repositories do become mutually dependent, and that has three consequences the owner should decide on (decision D10).

- **Release order.** Bunny publishes every crate at one workspace version in dependency order. With the new edge, a Bunny release that contains the first deliverable must be published before the Wesley release that uses it, and `bunny-wesley` can only move to that Wesley release in a later Bunny release. `bunny-wesley` therefore always generates with a `wesley-core` that was built against an older `bunny-num` than its own workspace's.
- **Two copies of `bunny-num`.** Once `bunny-wesley` pins a `wesley-core` that depends on `bunny-num` from the registry, Bunny's own workspace builds two `bunny-num` packages, the path crate and the registry crate. They do not share types. Today that is harmless, because `bunny-wesley` passes no numeric value to `wesley-core`; it would matter the day generated code and generator share a numeric type.
- **The rule itself.** The dependency-direction rule is about `bunny-num` and the mathematical crates. `bunny-wesley` is a consumer of Wesley that lives in Bunny's repository. The options are to accept that as an explicit, documented exception; to take `bunny-wesley` out of Bunny's release train; or to move the generator to Wesley's side as an extension. This document recommends the first for now, because it changes nothing, and asks for the decision.

### 3.4 Toolchain and `no_std` constraints

Both sides have constraints that the first deliverable must meet. Table 4 lists them with their sources.

| Constraint | Bunny side | Wesley side |
| --- | --- | --- |
| Minimum Rust version | `rust-version = "1.96"` for the workspace, toolchain 1.96.0 | `rust-version = "1.88"`, toolchain 1.100.1 |
| `std` | `bunny-num` builds `#![no_std]` with `core` only and no `alloc`; the `std` feature "adds no item and changes no code path" | `wesley-core` uses `std` |
| Dependencies | `bunny-num` has none | `wesley-core` keeps a checked lean dependency set (`cargo xtask lean-core-check`) |
| Unsafe and panics | `unsafe_code = "forbid"`; uncontrolled panic paths are API bugs | not constrained by this proposal |
| Float | Native float only at boundaries; float arithmetic banned in canonical math | not constrained |

_Table 4. Constraints on both sides ([0007, Table 2 and Table 3](0007-numerical-policy-inventory.md#bunny)). The minimum Rust versions conflict, and the `no_std` rule shapes the literal form._

Three consequences are ratified. The new capability lives in `bunny-num` and keeps its guarantees: no dependencies, no `alloc`, no `unsafe`, the same public items with and without `std` (D9). That means the lossless literal borrows the caller's text and holds fixed-width fields, and the conversion uses bounded, fixed-size integer arithmetic; a design that needs a heap-allocated big integer would break the `no_std` contract and is excluded. The conversion computes the 64 bits of the result with integer arithmetic only, so it performs no float operation and stays inside Rule 2 of [`CODE_STANDARDS.md`](../../CODE_STANDARDS.md); an `f64` appears only as a boundary type. For the minimum Rust version (D11), `bunny-num` was empirically verified on Rust `1.88.0` on 2026-12-14 (Q10), so flyingrobots/bunny#520 lowers `bunny-num`'s declared `rust-version` to `"1.88"` with a permanent MSRV CI gate rather than raising Wesley's MSRV, creating `bunny-literal`, or lowering the MSRV of unrelated Bunny crates.

The rule and the constraints together mean the first deliverable is an addition to `bunny-num` and nothing else.

## 4. The first deliverable

The first deliverable is the smallest part of the family that unblocks Wesley, and it must not grow. This section specifies it far enough to write a test plan; the Bunny release that ships it is the prerequisite for Wesley 0.4.0-alpha.3, by the owner's decision that there is no interim Wesley-local implementation.

### 4.1 What is in it and what is not

It contains exactly seven things: bounded, lossless numeric literal parsing; exact numerical classification; a finite binary64 representation; explicit, deterministic conversion policies; precision-loss detection; canonical encoding and round-trip serialization; and pinned conformance vectors. It does not contain exact-integer or exact-decimal profiles as public value types, any change to Q32.32, any binary64 arithmetic, a TypeScript implementation, or the migration of any consumer other than what Wesley does in its own repository.

### 4.2 The lossless literal

A literal is parsed once into sign, coefficient digits and decimal exponent, with nothing rounded and nothing discarded, including the sign of a zero. Parsing fails with a typed error for malformed text and for a literal beyond a resource bound, and it never allocates.

The ratified grammar (Q2) is one strict core grammar, `[-] digits [. digits] [(e|E) [+-] digits]` with at least one digit on each side of a point that is present, and existing Q32.32 decimal parsing (`bunny-decimal-q32-32/1`) is left untouched. GraphQL's rules for `IntValue` and `FloatValue` (no leading zeros, no leading plus, a digit on both sides of the point) are GraphQL grammar and stay in Wesley; a consumer with a wider or narrower grammar validates its own token first and passes the parts. `NaN` and `Infinity` are not numerals in this grammar and are refused as malformed.

Resource bounds are set in flyingrobots/bunny#520 subject to a conformance requirement (amendment A3, Q3): significant digits are distinct from total literal length. For example, the worst-case exact decimal expansion of a finite binary64 value has 767 significant digits, whereas the smallest positive subnormal (`2^-1074`) requires 1,074 fractional positions in its exact decimal expansion (`0.000…49406564584124654…`). Parser digit limits, exponent limits, and total input length limits must accommodate every canonical output permitted by the profile so that canonical round-tripping never fails on a resource bound.

### 4.3 Exact classification

Classification answers questions about the literal's exact rational value without converting it: whether it is zero, whether it is mathematically integral, and, for a target profile, whether it is exactly representable, rounds, overflows or underflows. It is decided from the text, so `9007199254740993`, `9007199254740993.0` and `9007199254740993e0` classify identically, and `1e300` is integral although no digit string spells it out. Parley-vous already classifies this way, "decided from the text" ([0007, Table 7](0007-numerical-policy-inventory.md#parley-vous-and-reader)).

### 4.4 `bunny.binary64.finite/v1`

The value domain is the finite IEEE 754 binary64 values, including both zeros and the subnormals, and excluding `NaN` and the infinities. The profile has no arithmetic. Table 5 states each rule a profile must state.

| Rule | `bunny.binary64.finite/v1` (ratified) |
| --- | --- |
| Value domain | Finite binary64, with `-0` distinct from `+0` and subnormals included |
| Exceptional values | `NaN` and infinities are not in the domain; nothing produces them |
| Overflow | A literal whose correctly rounded magnitude exceeds the largest finite value is refused under every policy, because the result is not in the domain |
| Underflow | A nonzero literal that rounds to a subnormal rounds as any other inexact value; a nonzero literal that rounds to zero is decided by the policy's underflow rule |
| Signed zero | A zero literal keeps its sign: `-0.0` gives negative zero |
| Equality | Two values are equal when their 64 bits are equal, so `-0` and `+0` are different values of the profile |
| Ordering | Numeric order, with `-0` before `+0`, a total order on the domain |
| Canonical encoding | The 64 bits; byte order is a property of the carrying format and is stated by the consumer's codec |
| Arithmetic | None |

_Table 5. The rules of `bunny.binary64.finite/v1`. Because `NaN` is excluded, bit equality is a sound equality and a total order exists._

Equality is ratified as bit equality, keeping `-0` and `+0` distinct (Q5), because the profile exists for identity and hashing, where two encodings of "the same" value are the failure being prevented.

### 4.5 Conversion policies: conversion is not admission

Bunny provides several conversion policies for the profile, and each consumer selects one. A policy never becomes an unconditional restriction on other consumers. Table 6 gives the three ratified policies for the first deliverable (D6, amendment A1).

| Policy (illustrative name) | Mathematically integral literal | Non-integral literal | Nonzero literal that rounds to zero |
| --- | --- | --- | --- |
| `Exact` | Accepted only if exactly representable (`Exact`) | Accepted only if exactly representable (`Exact`) | Refused: underflow |
| `RoundNearestTiesEven` | `Exact` if exactly representable; otherwise correctly rounded (ties to even), reported as `Rounded` | `Exact` if exactly representable; otherwise correctly rounded (ties to even), reported as `Rounded` | Rounded to zero with the literal's sign, reported as `Rounded` |
| `ExactIntegralOtherwiseRound` | Accepted only if exactly representable (`Exact`); otherwise refused: precision loss | `Exact` if exactly representable; otherwise correctly rounded (ties to even), reported as `Rounded` | Refused: underflow |

_Table 6. Ratified conversion policies (D6, amendment A1). The third is the owner's ruling for GraphQL `Float`; the second is conventional correctly rounded conversion, which Bunny must also provide._

Rounding policy and conversion outcome are independent (amendment A1): the outcome (`Exact` versus `Rounded`) describes what actually happened to the input, not merely what the policy permits. Under `RoundNearestTiesEven`, an exactly representable input (such as `1`, `1.0`, or `0.5`) reports `Exact`, whereas an inexact or underflowing input reports `Rounded`.

`ExactIntegralOtherwiseRound` is what Wesley selects. It applies to mathematically integral values, not to integer-looking spellings, which is why `1e300` and `1e23` are refused and `1e22` is accepted. Refusing `1e300` is Wesley's admission decision about its inputs. It is not a property of the binary64 value domain, where the nearest value to 10^300 is a perfectly good finite number, and it is not something the GraphQL specification unambiguously requires.

The result of a conversion says whether rounding happened, so that a consumer can refuse, record or accept it. The sketch below is illustrative only.

```rust
// Illustrative only: not a proposed API, and not implemented anywhere.
enum Conversion<T> {
    Exact(T),
    Rounded(T),
}

enum ConversionError {
    Malformed,          // not a numeral in the grammar
    ResourceExhausted,  // a digit or exponent bound was exceeded
    Overflow,           // the result is outside the finite domain
    Underflow,          // a nonzero literal would become zero, and the policy refuses that
    PrecisionLoss,      // the policy requires exactness and the literal is not representable
}
```

_Listing 1. An illustrative result shape (not runnable, not an API). The point is that "exact" and "rounded" are different successes, and every refusal has a distinct, typed cause._

The policy set is ratified as a closed, named set for v1 (Q4). Each policy has an identifier, and a consumer that binds a profile into an artifact binds the policy too.

### 4.6 Canonical encoding and round-trip text

The canonical encoding of a value is its 64 bits. Canonical text is the harder part, because it must satisfy the owner's rule that "the formatter must never emit a spelling the parser refuses", and that rule depends on the policy.

Shortest round-trip formatting, the usual choice, breaks the rule under `ExactIntegralOtherwiseRound`. The binary64 value nearest to 10^23 is exactly 99999999999999991611392. Its shortest round-trip text is `1e23`, which the policy refuses as precision loss. The same holds for every integral value at or above 2^53 whose shortest text is not its exact value, which includes the largest finite value: `1.7976931348623157e308` is integral and inexact, and is refused. Therefore **canonical text is defined per conversion policy**, and must satisfy all four properties of the ratified canonicalization law (D7, amendment A2):

- **Closure:** for every value in the profile domain, the canonical formatter emits a spelling accepted by the parser under the same policy, within the profile's ratified resource bounds (amendment A3).
- **Round-trip:** parsing and converting the canonical text under the same policy yields `Exact` or `Rounded` with the identical 64 bits.
- **Uniqueness:** each value in the domain has exactly one canonical spelling under a given policy, enforced by deterministic tie-breaking and notation-selection rules.
- **Idempotence:** formatting the converted value of any canonical text produces the identical canonical text (`format(convert(format(v))) == format(v)`).

Table 7 gives the ratified rules per policy.

| Policy | Canonical text of an integral value | Canonical text of a non-integral value |
| --- | --- | --- |
| `RoundNearestTiesEven` | Shortest digits that round-trip | Shortest digits that round-trip |
| `ExactIntegralOtherwiseRound` | The exact decimal expansion, up to 309 digits | Shortest digits that round-trip |
| `Exact` | The exact decimal expansion | The exact decimal expansion (up to 767 significant digits; up to 1,074 fractional positions for the smallest subnormal) |

_Table 7. Ratified canonical text by policy (D7, amendments A2 and A3). Under Wesley's policy, equivalent exact exponent spellings (such as `1e22` or `99999999999999991611392e0`) are also accepted by the parser; the formatter selects one unique canonical spelling (the exact decimal expansion) to guarantee uniqueness and idempotence._

Per Q6, canonical formatting preserves `1.0` and `-0.0`, and all remaining spelling, notation-selection, and tie-breaking rules are pinned in flyingrobots/bunny#520 and its conformance corpus. Per amendment A3, the parser's digit limits, exponent limits, and total input length limits must accommodate every canonical output permitted by the profile (including the 1,074 fractional positions of the smallest subnormal under `Exact`, which exceeds its 767 significant digits). Wesley's canonical JSON and normalized SDL then use Bunny's formatter and stop using `serde_json`'s number formatting for `Float`.

### 4.7 Seed conformance vectors

The owner's ruling table and his later additions are the seed of the conformance corpus. Table 8 gives each row with the expected result under two policies, to show in the corpus itself that the refusals belong to the policy.

| Literal | `ExactIntegralOtherwiseRound` | `RoundNearestTiesEven` | Bits when accepted | Source |
| --- | --- | --- | --- | --- |
| `1` | Exact | Exact | `3ff0000000000000` | Owner |
| `1.0` | Exact | Exact | `3ff0000000000000` | Owner |
| `1e0` | Exact | Exact | `3ff0000000000000` | Owner |
| `9007199254740992` | Exact | Exact | `4340000000000000` | Derived |
| `9007199254740992.0` | Exact | Exact | `4340000000000000` | Owner |
| `9007199254740993` | Refuse: precision loss | Rounded | `4340000000000000` | Owner |
| `9007199254740993.0` | Refuse: precision loss | Rounded | `4340000000000000` | Owner |
| `9007199254740993e0` | Refuse: precision loss | Rounded | `4340000000000000` | Owner |
| `9007199254740994` | Exact | Exact | `4340000000000001` | Derived |
| `1e22` | Exact | Exact | `4480f0cf064dd592` | Owner |
| `1e23` | Refuse: precision loss | Rounded | `44b52d02c7e14af6` | Owner |
| `99999999999999991611392` | Exact | Exact | `44b52d02c7e14af6` | Derived |
| `1e300` | Refuse: precision loss | Rounded | `7e37e43c8800759c` | Owner |
| `0.1` | Rounded | Rounded | `3fb999999999999a` | Owner |
| `5e-324` | Rounded | Rounded | `0000000000000001` | Owner |
| `3e-324` | Rounded | Rounded | `0000000000000001` | Derived |
| `2e-324` | Refuse: underflow | Rounded | `0000000000000000` | Derived |
| `1e-400` | Refuse: underflow | Rounded | `0000000000000000` | Owner |
| `-0.0` | Exact | Exact | `8000000000000000` | Owner |
| `1.7976931348623157e308` | Refuse: precision loss | Rounded | `7fefffffffffffff` | Derived |
| `1e400` | Refuse: overflow | Refuse: overflow | none | Owner |
| `NaN` | Refuse: malformed | Refuse: malformed | none | Owner |
| `Infinity` | Refuse: malformed | Refuse: malformed | none | Owner |

_Table 8. Seed vectors (confirmed under D8). "Owner" rows are the owner's original decided cases; all six "Derived" rows (`9007199254740992`, `9007199254740994`, `99999999999999991611392`, `3e-324`, `2e-324`, `1.7976931348623157e308`) were verified and confirmed on 2026-12-14._

The bit patterns in Table 8 were computed on 2026-12-09 with CPython's `float()`, which is correctly rounded, and compared with exact rational arithmetic to decide "exact"; they are a reference for review, not the output of any Bunny code. Under D8 and Q7, signed zero is preserved across equivalent spellings: `-0`, `-0.0`, and `-0e5` all produce `8000000000000000`, while `0`, `0.0`, and `0e5` produce `0000000000000000`. Under `RoundNearestTiesEven`, negative nonzero inputs rounding to zero also produce `-0.0` (`8000000000000000`).

### 4.8 What Wesley consumes

Wesley keeps the GraphQL grammar and the decision of which type a literal is for, and takes everything numerical from Bunny. Concretely, for a literal in a position declared `Float`, Wesley validates the token against GraphQL's grammar, passes it to Bunny's lossless parser, converts it under `ExactIntegralOtherwiseRound`, stores the resulting value, and writes canonical text with Bunny's formatter for that policy. Wesley implements no exactness test, no rounding and no number formatting, and removes the ones in pull request flyingrobots/wesley#1101 (`f64_is_exact_integer_literal` and the `parse::<f64>` path).

The dependency is `wesley-core` on `bunny-num`, with default features, at an exact or compatible version to be decided in Wesley. Wesley's `Int` range checks and its treatment of custom scalars are schema semantics and are not part of this deliverable, although the lossless literal makes a correct 32-bit check trivial.

### 4.9 GraphQL interoperability

Wesley's selected policy makes Wesley stricter than other GraphQL implementations, deliberately. Three effects should be documented in Wesley when it adopts the policy.

- **Valid GraphQL that Wesley refuses.** A schema with a `Float` default of `1e300`, `1e23` or `9007199254740993` is valid GraphQL, and an implementation that reads `FloatValue` with its host float parser accepts it by rounding (which implementations do so was not surveyed for this draft). Wesley refuses it. An author must write the exact value they mean, for example `99999999999999991611392.0`.
- **Long canonical defaults.** Wesley's normalized SDL writes large `Float` defaults as exact digit strings (§4.6). Other tools read those correctly; they are unusual to look at.
- **Signed zero and JSON.** A `Float` default of `-0.0` keeps its sign in Wesley's IR and hash. Many JSON consumers, and Continuum's proposed observer contract, drop or refuse `-0` ([0007, Table 9, row 4](0007-numerical-policy-inventory.md#inconsistencies)). A consumer of Wesley's IR that reads it with a parser that loses the sign will compute a different value from the one hashed.

None of these is a defect of the policy; each is the visible cost of refusing silent approximation, and each belongs in Wesley's Canonicalization Contract (flyingrobots/wesley#1119).

The first deliverable is complete when the seven items in §4.1 exist in `bunny-num`, the vectors in Table 8 are pinned as executable tests, and a Bunny release contains them.

## 5. The long-term profile family

The first deliverable is one profile of a family, and the rest of the family is proposed as a direction only. This section lists the candidates and what each would need, so that ratifying the direction does not ratify five designs.

| Candidate (ratified `bunny.` namespace per D4) | Value domain | Computes | Exists today | Needs before adoption |
| --- | --- | --- | --- | --- |
| `bunny.binary64.finite/v1` | Finite binary64 | No | Nowhere | §4 (ratified for flyingrobots/bunny#520) |
| `bunny.integer.exact/v1` | Integers within a declared bound | Open | Parley-vous's exact integers; Ambyte's width-checked literals | Its own proposal: bounds, encoding, relation to fixed widths |
| `bunny.decimal.exact/v1` | Decimal fractions within a declared bound | Open | Parley-vous's exact decimal rule | Its own proposal |
| `bunny.q32_32.checked/v1` | Signed Q32.32 | Yes: checked add, sub, neg, mul, div | In `bunny-num` without an identifier; named by Ambyte | A Bunny-owned identifier, executable equivalence verification of `sqrt_u128` delegation against v0.6.0 (amendment A4), and vectors; no behaviour change |
| `bunny.binary64.ieee/v1` (reserved candidate, not ratified) | All of IEEE 754 binary64 | Yes | Nowhere | Deferred without commitment (D14); requires a decision on whether Bunny computes in float at all |

_Table 9. Candidate profiles under the ratified `bunny.` namespace (D4, D14). The first row is not yet implemented and is assigned to flyingrobots/bunny#520; the fourth describes existing Q32.32 behaviour without a Bunny profile identifier (mostly a naming and conformance exercise, subject to amendment A4); the last is reserved and deferred without commitment._

Three points about the family are settled by ratification, because the first deliverable sets precedents for them.

- **Identifier spelling (D4).** Bunny's numerical profiles use the `bunny.` namespace prefix: `bunny.binary64.finite/v1`, `bunny.q32_32.checked/v1`, `bunny.integer.exact/v1`, and `bunny.decimal.exact/v1`, with `bunny.binary64.ieee/v1` reserved as an unratified candidate. Existing published identifiers (`bunny-lerp/1`, `q32.32`, `i64-le-q32.32`) remain untouched until explicitly migrated; an alias or mapping is not permission to silently reinterpret historical artifacts.
- **The Constitution (D12).** [`NUMERIC_CONSTITUTION.md`](../NUMERIC_CONSTITUTION.md) is titled "Deterministic Q32.32 Math" and is a living reference. It becomes the constitution of the profile family: general articles (the three-way separation, the profile obligations, the binding rule, the conformance requirement) followed by one part per profile, with the present text as the Q32.32 part. It is amended only when the corresponding code and tests land.
- **The float rule (D5, D14).** Rule 2 of [`CODE_STANDARDS.md`](../../CODE_STANDARDS.md) permits native float "only as boundary convenience formats". `bunny.binary64.finite/v1` is consistent with the rule's intent, because it has no arithmetic and its conversion is integer-only, but it makes a binary64 value a canonical, hash-bound representation, which the standard's sentence "DTO float formats are lossy boundary formats and must not be used as canonical snapshots" speaks against. Rule 2 is ratified in principle to be amended alongside flyingrobots/bunny#520 so a profile-governed binary64 value is canonical for consumers that select that profile and is still not canonical geometry (D5). `bunny.binary64.ieee/v1` goes further and would need float arithmetic; it is deferred without commitment (D14).

The family is the direction; the only commitment is that each later profile arrives by its own proposal and extends the same Constitution.

## 6. The eight concerns and where each is specified

The proposal keeps eight concerns separate so that a change to one is visible and does not disturb the others. Table 10 names where each would be specified for the first deliverable.

| Concern | Specified by | In the first deliverable |
| --- | --- | --- |
| Lossless literal representation | The literal form, shared by every profile | §4.2 |
| Semantic value domains | Each profile | `bunny.binary64.finite/v1`, §4.4 |
| Conversion and refusal rules | Conversion policies within a profile | §4.5 |
| Arithmetic semantics | Computing profiles only | None |
| Equality and ordering | Each profile | §4.4 |
| Canonical encoding and digest identity | Each profile for the bits; each policy for canonical text; the consumer for byte order and digest framing | §4.6 |
| Resource bounds | The literal form and each conversion | §4.2, §4.6 (amendment A3, Q3) |
| Cross-language conformance | The conformance corpus | §4.7, §7 |

_Table 10. The eight concerns. Digest identity is split on purpose: Bunny fixes the number's bits and text, and the consumer fixes how those enter a hash._

Bunny does not take over anyone's digest. Wesley's registry hash, Parley-vous's `inv` and Echo's commits keep their framing; what Bunny fixes is the one part they currently each decide alone, the encoding of a number inside them.

## 7. Cross-language conformance

A profile is only shared if implementations in different languages can be checked against the same cases. The proposal is one corpus, owned by Bunny, in a language-neutral file format, that Rust runs in the first deliverable and that TypeScript and future implementations run later.

Bunny's Constitution already requires that "Optimized arithmetic must have a simple reference implementation or externally generated golden vectors", and its contributor guide tells authors not to "regenerate golden fixtures casually". Parley-vous already runs one numeric corpus in Rust and TypeScript ([0007, Table 7](0007-numerical-policy-inventory.md#parley-vous-and-reader)). Bunny's own numeric vectors are inline in Rust tests today, with no shared file ([0007, Table 2](0007-numerical-policy-inventory.md#bunny)).

The corpus for the first deliverable holds, per row, the literal, the policy identifier, the expected outcome, and the expected bits and canonical text when accepted. Per Q8, it is stored as language-neutral JSON Lines, version-controlled in the repository, and included in the published crate. A TypeScript implementation is not part of the first deliverable, and nothing may claim cross-language conformance until a second implementation runs the corpus.

## 8. Migration stance

No existing wire format, schema, fixture or published identifier changes because this proposal is ratified. Inconsistencies are inventoried and each one is migrated deliberately, by its own issue in the repository concerned, as a versioned change with its own evidence.

Three rules are proposed. A consumer that keeps its current numbers keeps its current bytes: Echo's `f32` lane, Parley-vous's integer rule, Ambyte's pinned `=0.6.0` and Reader's revisions are untouched. A consumer that adopts a profile says so in the artifact, with the profile and policy identifiers, and treats the adoption as a breaking, versioned change where bytes or hashes move; Wesley has already accepted a hash change for `Float` defaults in 0.4.0-alpha.3 (owner's comment on flyingrobots/wesley#1031, [0007, Table 3](0007-numerical-policy-inventory.md#wesley)). And an existing behaviour that Bunny later governs is first given a Bunny identifier for exactly what it does today, and changed, if at all, under a new version.

The inventory's Table 9 is the starting list. Its rows are candidates for issues, not decisions; the only migration this proposal asks for is Wesley's.

## 9. Where the inventory contradicts the proposal

The proposal assumes more existing policy than the repositories have. This section lists each contradiction, because ratifying the proposal without them would ratify a wrong picture.

1. **"Bunny already has versioned numeric profiles."** `bunny-num` versions four operation contracts. Q32.32 itself has no identifier in Bunny, and `bunny.q32_32.checked/v1` is defined in Ambyte's source and specification as "Ambyte's integration label". Under the binding rule that label is a numerical identity defined downstream; it should move upstream or be mapped.
2. **"Bunny is the shared mathematical authority."** Its documents describe a graphics and geometry commons: the Constitution "defines the arithmetic law for Bunny's canonical fixed-point math" and the crate description is "Deterministic numeric profiles for Bunny graphics primitives." Ambyte and Echo do name Bunny as normative for fixed-point. Ratifying this proposal widens Bunny's charter, and its capability map and crate description would need to say so.
3. **Binary64 in Bunny.** Bunny's standard treats float as a lossy boundary format (§5). The proposal makes a binary64 profile a Bunny contract.
4. **The original ownership proposal.** The owner first proposed that Continuum own the normative contract and Wesley the reference codecs. Continuum states no numerical rule for its authored families, and its documentation standard forbids copying sibling runtime truth into it; Wesley has no numerical policy for schema values. The revised model (§3.2) fits the evidence better.
5. **Wesley "type-directed canonicalization, precision refusal".** Absent on the default branch and partial on the open pull request ([0007, Table 4](0007-numerical-policy-inventory.md#wesley)).
6. **Edict, Reader, JS-ABI.** Edict has no fixed-point; Reader states no policy; no artefact is named JS-ABI ([0007, Table 10](0007-numerical-policy-inventory.md#the-owners-recollection-checked)).
7. **One rounding rule.** "Ties-to-even" is Bunny's default, not its only rule: binary angles round half up, Ambyte's integer division truncates, and Echo's scene hashing truncates to multiples of 1e-6.
8. **Lossless parsing already exists twice.** Parley-vous classifies numbers from their text with a shared Rust and TypeScript corpus, and Bunny's decimal rule converts decimal text to Q32.32 exactly. Under the binding rule both would in time be expressed through Bunny's literal form; neither is asked to change now.

None of these blocks the first deliverable. Items 1 to 3 change what must be written in Bunny alongside it.

## 10. Alternatives considered

Four alternatives were weighed against the proposal. Each is rejected or deferred for a stated reason, and the owner may prefer one.

| Alternative | For | Against |
| --- | --- | --- |
| Wesley implements the `Float` rule locally and upstreams later | Unblocks Wesley's release soonest | Rejected by the owner: it is the reinvention the binding rule forbids, and the code in PR #1101 shows how a local version drifts from the ruling |
| A new crate (for example `bunny-literal`) instead of `bunny-num` | Keeps `bunny-num` purely fixed-point; lets the new crate carry a lower minimum Rust version and its own release cadence | Another crate in a workspace that versions together; the owner named `bunny-num`. Worth reconsidering if D11 goes against lowering `bunny-num`'s minimum |
| Continuum owns the contract | Continuum is the coordination hub | It owns no runtime and its standard forbids holding sibling runtime truth; the mathematics needs code and vectors beside it |
| One universal number type | One rule to learn | Contradicts every existing consumer; the owner rejected it at the outset |
| Use Rust's `core` float parsing as the conversion | Correctly rounded, already in `core`, no code to write | It cannot report exact versus rounded or underflow, which the policies need; it is suitable as a differential test oracle, not as the implementation |

_Table 11. Alternatives. The second row is the live one, and it turns on the minimum Rust version._

The recommendation stays with `bunny-num`, on the condition that the minimum Rust version question is settled first.

## 11. Open questions

All eleven open questions from the draft were ruled on by James Ross (`flyingrobots`) on 2026-12-14. Table 12 records each question and its ratified resolution.

| # | Question | Ruling (2026-12-14) |
| --- | --- | --- |
| Q1 | Does ratification widen Bunny's charter in its README, capability map and crate description? | Expand Bunny charter alongside implementation (flyingrobots/bunny#520). |
| Q2 | Which grammar does Bunny's literal parser accept, and does `bunny-decimal-q32-32/1` later move onto it? | Approve strict core literal grammar (§4.2); leave existing Q32.32 parsing untouched. |
| Q3 | What are the digit and exponent bounds of the literal form? | Set resource bounds in flyingrobots/bunny#520, subject to amendment A3 (parser digit limits, exponent limits, and total input length must accommodate every canonical output permitted by the profile, distinguishing 767 significant digits from 1,074 fractional positions). |
| Q4 | Are policies a closed set or composed from axes? | Closed, named policy set for v1 (§4.5). |
| Q5 | Is equality in `bunny.binary64.finite/v1` bit equality or IEEE equality? | Bit equality; signed zeros remain distinct. |
| Q6 | What is the exact canonical spelling (`.0`, exponent form, negative zero)? | Preserve `1.0` and `-0.0`; pin all formatting and tie-breaking rules in flyingrobots/bunny#520. |
| Q7 | Do `-0` and `-0e5` give negative zero? | Yes — preserve signed zero across equivalent spellings (`-0`, `-0.0`, `-0e5` → `8000000000000000`; `0`, `0.0`, `0e5` → `0000000000000000`; negative nonzero rounding to zero under `RoundNearestTiesEven` → `8000000000000000`). |
| Q8 | Corpus file format, location, and whether it ships in the crate | Language-neutral JSON Lines, version-controlled and included in the published crate. |
| Q9 | Does `bunny-num` 0.7.x change any bit of the checked Q32.32 subset that Ambyte and Echo pin at 0.6.0? | Provisionally supported by `git diff v0.6.0..v0.7.1 -- crates/bunny-num/src/fixed_q32_32.rs` (only `sqrt_u128` delegates to `crate::isqrt_u128`); source inspection is not proof of behavioral equivalence, so executable equivalence verification (boundary, rounding, and error behavior) is deferred to `bunny.q32_32.checked/v1` adoption (amendment A4; not a blocker for flyingrobots/bunny#520). |
| Q10 | Does `bunny-num` build on Rust 1.88 today? | Verified empirically on 2026-12-14 with Rust `1.88.0` (`6b00bc388 2025-06-23`): `rustup run 1.88.0 cargo check --ignore-rust-version -p bunny-num` (PASS), `rustup run 1.88.0 cargo check --ignore-rust-version -p bunny-num --no-default-features` (PASS), `rustup run 1.88.0 cargo test --ignore-rust-version -p bunny-num` (PASS, complete test suite, 0 failures), and unpacked `bunny-num-0.7.1.crate` (`cargo package -p bunny-num --no-verify`) built and passed `check`, `check --no-default-features`, and `test --lib` under `rustup run 1.88.0 cargo ... --ignore-rust-version`. flyingrobots/bunny#520 will lower `bunny-num`'s declared `rust-version` to `"1.88"`, add a permanent MSRV CI gate, and repeat all four checks after implementation. |
| Q11 | Should the defects and stale documents found in other repositories ([0007, Table 9, rows 13 and 14](0007-numerical-policy-inventory.md#inconsistencies)) be filed there? | File evidence-backed follow-up issues separately; do not block flyingrobots/bunny#520. |

_Table 12. Resolutions of open questions Q1–Q11, ratified on 2026-12-14. No open question remains unruled._

All eleven open questions are resolved, unblocking flyingrobots/bunny#520 with no remaining ambiguity in scope, grammar, formatting, corpus format, or MSRV.

## 12. Decisions to ratify

James Ross (`flyingrobots`) ratified decisions D1–D14 with amendments A1–A4 on 2026-12-14 (flyingrobots/bunny#519). Table 13 records each decision and its exact ruling, and Table 14 summarizes the four amendments applied to this specification.

| # | Decision | Ruling (2026-12-14) |
| --- | --- | --- |
| D1 | Bunny owns numerical semantics for the ecosystem, and the binding rule in §3.1 holds as written | Ratified (Bunny owns numerical semantics; §3.1 binding rule holds as written) |
| D2 | The responsibilities in Table 3, including that Continuum only binds identities | Ratified (Table 3 responsibilities; Continuum only binds identities) |
| D3 | The first deliverable is exactly §4.1 and the release prerequisite does not grow beyond it | Ratified; scope frozen to §4.1 |
| D4 | One spelling for numerical profile identifiers, and whether it carries a `bunny.` prefix | Ratified with `bunny.` namespace prefix: `bunny.binary64.finite/v1`, `bunny.q32_32.checked/v1`, `bunny.integer.exact/v1`, `bunny.decimal.exact/v1`; `bunny.binary64.ieee/v1` reserved candidate, not ratified. Existing published identifiers remain untouched until explicitly migrated; an alias or mapping is not permission to silently reinterpret historical artifacts |
| D5 | Amend Rule 2 of the code standard to give profile-governed binary64 a canonical place | Ratified in principle (Rule 2 amendment text lands with implementation in flyingrobots/bunny#520) |
| D6 | The three conversion policies in Table 6 and that Wesley selects `ExactIntegralOtherwiseRound` | Ratified with clarification A1 (Table 6 corrected so `RoundNearestTiesEven` reports `Exact` for exact inputs and `Rounded` for inexact/underflow inputs — outcome describes what actually happened, not merely what policy permits) |
| D7 | Canonical text is defined per policy, with exact expansions for integral values under Wesley's policy (Table 7) | Ratified with clarification A2 (canonicalization law strengthened to require all four properties: Closure, Round-trip, Uniqueness, Idempotence; deterministic tie-breaking and notation-selection rules; corrected the claim that full decimal expansion is the only spelling accepted by Wesley's policy — equivalent exact exponent spellings are accepted too, and the formatter selects one canonical spelling) |
| D8 | The derived rows in Table 8 and the signed-zero answer in Q7 | Confirmed — all six derived vectors in Table 8 verified (`9007199254740992`, `9007199254740994`, `99999999999999991611392`, `3e-324`, `2e-324`, `1.7976931348623157e308`), and Q7 = Yes (`-0`, `-0.0`, `-0e5` all produce `8000000000000000`; `0`, `0.0`, `0e5` produce `0000000000000000`; under `RoundNearestTiesEven`, negative nonzero inputs rounding to zero also produce `-0.0` / `8000000000000000`) |
| D9 | The capability lives in `bunny-num`, with no dependencies, no `alloc` and integer-only conversion | Ratified (`bunny-num`, zero dependencies, `no_std`, no `alloc`, integer-only conversion) |
| D10 | How `bunny-wesley`'s dependency on `wesley-core` is treated under the dependency-direction rule, and the release order in §3.3 | Ratified as documented explicit exception for `bunny-wesley -> wesley-core` (generator adapter only, not the numerical foundation) |
| D11 | Wesley raises its minimum Rust version to 1.96, or `bunny-num` declares and tests a lower one | Ratified — test and retain Rust `1.88` for `bunny-num` (lower `bunny-num`'s declared MSRV to `1.88` with a permanent MSRV CI gate in flyingrobots/bunny#520; do not raise Wesley's MSRV, do not create `bunny-literal`, do not lower MSRV of unrelated Bunny crates) |
| D12 | The Constitution becomes the constitution of the profile family (§5) | Ratified direction (`NUMERIC_CONSTITUTION.md` becomes constitution of the profile family) |
| D13 | The migration stance in §8 | Ratified (§8 migration stance) |
| D14 | The long-term candidates in Table 9 are a direction only, and `bunny.binary64.ieee/v1` is deferred without commitment | Ratified as direction only (`bunny.binary64.ieee/v1` deferred without commitment) |

_Table 13. Ratified decisions D1–D14 (James Ross, `flyingrobots`, 2026-12-14). Implementation proceeds in flyingrobots/bunny#520 under these exact rulings._

| Amendment | Section | Ratified change |
| --- | --- | --- |
| A1 | §4.5, Table 6 | `RoundNearestTiesEven` reports `Exact` for exact inputs and `Rounded` for inexact or underflowing inputs; rounding policy and conversion outcome are independent (outcome describes what actually happened, not merely what the policy permits). |
| A2 | §4.6, Table 7 | Canonicalization law requires all four properties (Closure, Round-trip, Uniqueness, Idempotence) plus deterministic tie-breaking and notation-selection rules; corrected the claim that full decimal expansion is the only spelling accepted by Wesley's policy (equivalent exact exponent spellings are also accepted, and the formatter selects one canonical spelling). |
| A3 | §4.2, §4.6, Q3 | Significant digits (worst case 767) are distinct from literal length (smallest positive subnormal exact decimal expansion needs 1,074 fractional positions); it is a conformance requirement that parser digit limits, exponent limits, and total input length accommodate every canonical output permitted by the profile. |
| A4 | §5, Q9 | Source inspection (`git diff v0.6.0..v0.7.1 -- crates/bunny-num/src/fixed_q32_32.rs`, showing only `sqrt_u128` delegating to `crate::isqrt_u128`) is provisionally encouraging, not proof of behavioral equivalence; before assigning `bunny.q32_32.checked/v1`, verify the delegated implementation against the previous one via executable vectors covering boundary, rounding, and error behavior (not a blocker for flyingrobots/bunny#520). |

_Table 14. Summary of amendments A1–A4 applied upon ratification on 2026-12-14._

The planning issues are grouped under flyingrobots/bunny#522: flyingrobots/bunny#519 records the ratification, flyingrobots/bunny#520 is the implementation of §4 with a test plan built on Table 8 and amendments A1–A3, and flyingrobots/bunny#521 is the Bunny release that ships it. flyingrobots/wesley#1031 lists flyingrobots/bunny#521 in its `.blocked_by`, so the Wesley release flyingrobots/wesley#1112 waits on it transitively.

## Appendices

### References

- [0007 — Numerical policy inventory across the ecosystem](0007-numerical-policy-inventory.md): the evidence for every statement here about current behaviour.
- [Numeric Constitution](../NUMERIC_CONSTITUTION.md): Bunny's current fixed-point law, which this proposal would extend.
- [Code standards](../../CODE_STANDARDS.md), Rule 0 and Rule 2: bit-level determinism and the float rule.
- [`no_std` topic](../topics/no-std/README.md): the guarantees `bunny-num` must keep.
- flyingrobots/wesley#1031, flyingrobots/wesley#1101, flyingrobots/wesley#1119 and flyingrobots/wesley#1112: the Wesley bug, its pull request, the Canonicalization Contract task and the release issue.
- IEEE Std 754-2019, for the binary64 format and round-to-nearest, ties-to-even; the GraphQL specification, for `IntValue` and `FloatValue`; RFC 8785, for the number formatting Wesley's command-line canon uses. Cited from memory and not re-read for this draft.

### Colophon

Originally drafted on 2026-12-09 by Fable 5.2 (an AI agent) for James Ross, whose proposal and rulings it records. Ratified with amendments A1–A4 and open-question resolutions Q1–Q11 by James Ross (`flyingrobots`) on 2026-12-14 (recorded on 2026-12-14 in flyingrobots/bunny#519). Evidence is from the inventory at the commits it lists; the bit patterns in Table 8 were computed with CPython, and Q10 was verified empirically with Rust `1.88.0` (`6b00bc388 2025-06-23`). Checked with `markdownlint-cli2`, `wide-md --check`, and `cargo run --locked -p xtask -- topic-docs` as recorded in pull request flyingrobots/bunny#523.

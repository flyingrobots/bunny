//! Finite IEEE 754 binary64 profile (`bunny.binary64.finite/v1`).
//!
//! Implements §4 of the Bunny numerical contract (`docs/design/0008-numerical-contract.md`):
//! bounded lossless decimal literal parsing, exact classification, finite
//! binary64 values with bit equality and total order, explicit conversion
//! policies with exact/rounded outcomes, and policy-aware canonical formatting.
//!
//! All parsing, conversion, and formatting are integer-only, allocation-free,
//! and `#![no_std]` compatible. Native `f64` appears only at the boundary
//! conversion methods [`Binary64Finite::try_from_f64`] and
//! [`Binary64Finite::to_f64`].

mod bigint;
mod convert;
mod dragon4;
mod format;
mod literal;

use core::cmp::Ordering;
use core::fmt::{self, Display, Formatter, Write};

pub use format::format_canonical;
pub use literal::{DecimalLiteral, MAX_EXPONENT_ABS, MAX_LITERAL_BYTES, MAX_SIGNIFICANT_DIGITS};

/// Stable profile identifier for finite IEEE 754 binary64 (`bunny.binary64.finite/v1`).
pub const BINARY64_FINITE_PROFILE_ID: &str = "bunny.binary64.finite/v1";

/// Exponent mask for IEEE 754 binary64 (`0x7FF0_0000_0000_0000`).
const EXP_MASK: u64 = 0x7FF0_0000_0000_0000;

/// Sign bit mask for IEEE 754 binary64 (`0x8000_0000_0000_0000`).
const SIGN_MASK: u64 = 0x8000_0000_0000_0000;

/// Magnitude mask (all bits except sign).
const MAG_MASK: u64 = 0x7FFF_FFFF_FFFF_FFFF;

/// Fraction mask (low 52 bits).
const FRAC_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;

/// Closed set of v1 conversion policies for `bunny.binary64.finite/v1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConversionPolicy {
    /// Accepts only literals exactly representable in finite binary64.
    Exact,
    /// Accepts every finite literal using round-to-nearest ties-to-even,
    /// including nonzero literals that underflow to signed zero.
    RoundNearestTiesEven,
    /// Requires mathematically integral literals to be exact; rounds
    /// non-integral literals (ties-to-even) and refuses nonzero underflow.
    ExactIntegralOtherwiseRound,
}

impl ConversionPolicy {
    /// Returns the stable identifier string for this conversion policy.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::RoundNearestTiesEven => "round-nearest-ties-even",
            Self::ExactIntegralOtherwiseRound => "exact-integral-otherwise-round",
        }
    }

    /// Parses a conversion policy from its stable identifier string.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "exact" => Some(Self::Exact),
            "round-nearest-ties-even" => Some(Self::RoundNearestTiesEven),
            "exact-integral-otherwise-round" => Some(Self::ExactIntegralOtherwiseRound),
            _ => None,
        }
    }
}

/// Outcome of a successful conversion, reporting whether rounding occurred.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConversionOutcome<T> {
    /// The input was represented without any rounding.
    Exact(T),
    /// The input was rounded to the nearest finite binary64 (ties-to-even).
    Rounded(T),
}

impl<T> ConversionOutcome<T> {
    /// Extracts the converted value.
    #[must_use]
    pub fn value(self) -> T {
        match self {
            Self::Exact(v) | Self::Rounded(v) => v,
        }
    }

    /// Returns true when the conversion was exact.
    #[must_use]
    pub const fn is_exact(&self) -> bool {
        matches!(self, Self::Exact(_))
    }

    /// Returns true when the conversion rounded the input.
    #[must_use]
    pub const fn is_rounded(&self) -> bool {
        matches!(self, Self::Rounded(_))
    }
}

/// Typed refusal from parsing or converting a decimal literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConversionError {
    /// The input text does not match the strict core decimal grammar.
    Malformed,
    /// The input exceeded byte-length, significant-digit, or exponent bounds.
    ResourceExhausted,
    /// The correctly rounded magnitude exceeds the largest finite binary64.
    Overflow,
    /// A nonzero literal rounded to zero and the policy refuses underflow.
    Underflow,
    /// The literal is not exactly representable and the policy requires exactness.
    PrecisionLoss,
}

impl Display for ConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "malformed decimal literal",
            Self::ResourceExhausted => "decimal literal exceeds resource bounds",
            Self::Overflow => "decimal literal overflows finite binary64",
            Self::Underflow => "nonzero decimal literal underflows to zero",
            Self::PrecisionLoss => "decimal literal is not exactly representable",
        })
    }
}

impl core::error::Error for ConversionError {}

/// Policy-independent classification of a decimal literal in binary64.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Binary64Class {
    /// Exact zero, preserving its written sign.
    Zero {
        /// True for negative zero (`-0`, `-0.0`, `-0e5`).
        negative: bool,
    },
    /// Nonzero value that is exactly representable in finite binary64.
    Exact {
        /// True when the exact mathematical value is an integer.
        integral: bool,
    },
    /// Nonzero value that rounds to a nonzero finite binary64.
    Rounds {
        /// True when the exact mathematical value is an integer.
        integral: bool,
    },
    /// Nonzero value whose magnitude rounds to zero under ties-to-even.
    Underflows,
    /// Nonzero value whose magnitude rounds above the largest finite binary64.
    Overflows,
}

/// A finite IEEE 754 binary64 value (`bunny.binary64.finite/v1`).
///
/// Equality is bit equality (`-0.0 != +0.0`), and ordering is total numeric
/// order with `-0.0 < +0.0`. `NaN` and infinities are excluded from the domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Binary64Finite(u64);

impl Binary64Finite {
    /// Positive zero (`0x0000_0000_0000_0000`).
    pub const POSITIVE_ZERO: Self = Self(0x0000_0000_0000_0000);

    /// Negative zero (`0x8000_0000_0000_0000`).
    pub const NEGATIVE_ZERO: Self = Self(0x8000_0000_0000_0000);

    /// Largest finite value (`(2^53 - 1) * 2^971`, `0x7FEF_FFFF_FFFF_FFFF`).
    pub const MAX: Self = Self(0x7FEF_FFFF_FFFF_FFFF);

    /// Most negative finite value (`-(2^53 - 1) * 2^971`, `0xFFEF_FFFF_FFFF_FFFF`).
    pub const MIN: Self = Self(0xFFEF_FFFF_FFFF_FFFF);

    /// Smallest positive subnormal (`2^-1074`, `0x0000_0000_0000_0001`).
    pub const MIN_POSITIVE_SUBNORMAL: Self = Self(0x0000_0000_0000_0001);

    /// Constructs a finite binary64 from its 64-bit IEEE 754 representation.
    ///
    /// Returns `None` for `NaN`, `+Infinity`, and `-Infinity`.
    #[must_use]
    pub const fn from_bits(bits: u64) -> Option<Self> {
        if (bits & EXP_MASK) == EXP_MASK {
            None
        } else {
            Some(Self(bits))
        }
    }

    /// Internal constructor for bits already proven finite by integer conversion.
    pub(crate) const fn from_finite_bits_unchecked(bits: u64) -> Self {
        Self(bits)
    }

    /// Returns the canonical 64-bit IEEE 754 representation.
    #[must_use]
    pub const fn to_bits(self) -> u64 {
        self.0
    }

    /// Boundary ingress from a native `f64`, rejecting `NaN` and infinities.
    #[must_use]
    // dojo: allow float-boundary -- boundary conversion into profile-governed finite binary64
    pub const fn try_from_f64(value: f64) -> Option<Self> {
        // dojo: allow float-boundary -- bit extraction at the f64 boundary
        Self::from_bits(value.to_bits())
    }

    /// Boundary egress to a native `f64` preserving all 64 bits.
    #[must_use]
    // dojo: allow float-boundary -- boundary conversion out of profile-governed finite binary64
    pub const fn to_f64(self) -> f64 {
        // dojo: allow float-boundary -- bit reconstruction at the f64 boundary
        f64::from_bits(self.0)
    }

    /// Returns true when the sign bit is set (including `-0.0`).
    #[must_use]
    pub const fn is_negative(self) -> bool {
        (self.0 & SIGN_MASK) != 0
    }

    /// Returns true for `+0.0` and `-0.0`.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        (self.0 & MAG_MASK) == 0
    }

    /// Returns true when the value is a nonzero subnormal.
    #[must_use]
    pub const fn is_subnormal(self) -> bool {
        (self.0 & EXP_MASK) == 0 && !self.is_zero()
    }

    /// Returns true when the exact mathematical value is an integer.
    #[must_use]
    pub const fn is_integral(self) -> bool {
        if self.is_zero() {
            return true;
        }
        let biased = (self.0 & EXP_MASK) >> 52;
        if biased < 1023 {
            return false;
        }
        if biased >= 1075 {
            return true;
        }
        let frac_bits = 1075 - biased;
        let mask = (1_u64 << frac_bits) - 1;
        (self.0 & FRAC_MASK & mask) == 0
    }

    /// Parses and converts a decimal literal under `policy`.
    ///
    /// # Errors
    ///
    /// Returns a typed [`ConversionError`] when parsing fails or `policy`
    /// refuses the conversion.
    pub fn parse_str(
        input: &str,
        policy: ConversionPolicy,
    ) -> Result<ConversionOutcome<Self>, ConversionError> {
        DecimalLiteral::parse(input)?.to_binary64_finite(policy)
    }

    /// Returns a [`Display`] wrapper that writes canonical text for `policy`.
    #[must_use]
    pub const fn canonical_text(self, policy: ConversionPolicy) -> CanonicalText {
        CanonicalText { value: self, policy }
    }

    /// Writes canonical text for `policy` into `out` without allocating.
    ///
    /// # Errors
    ///
    /// Propagates any [`fmt::Error`] returned by `out`.
    pub fn format_canonical(self, policy: ConversionPolicy, out: &mut impl Write) -> fmt::Result {
        format_canonical(self, policy, out)
    }

    const fn order_key(self) -> u64 {
        if (self.0 & SIGN_MASK) != 0 {
            !self.0
        } else {
            self.0 ^ SIGN_MASK
        }
    }
}

impl Ord for Binary64Finite {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order_key().cmp(&other.order_key())
    }
}

impl PartialOrd for Binary64Finite {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// [`Display`] adapter for policy-aware canonical text formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanonicalText {
    value: Binary64Finite,
    policy: ConversionPolicy,
}

impl Display for CanonicalText {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        format_canonical(self.value, self.policy, f)
    }
}

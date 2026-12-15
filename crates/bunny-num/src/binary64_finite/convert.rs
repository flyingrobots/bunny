//! Integer-only decimal-to-binary64 conversion with exactness detection.

use core::cmp::Ordering;

use super::bigint::BigUint;
use super::literal::DecimalLiteral;
use super::{Binary64Class, Binary64Finite, ConversionError, ConversionOutcome, ConversionPolicy};

/// Minimum normal binary64 exponent (`-1022`).
const MIN_NORMAL_EXP: i32 = -1022;

/// Minimum subnormal ULP exponent (`-1074`).
const MIN_SUBNORMAL_SHIFT: i32 = -1074;

/// Maximum biased finite exponent (`2046`).
const MAX_BIASED_EXP: i32 = 2046;

/// Policy-independent raw conversion result.
#[derive(Clone, Copy, Debug)]
pub(super) enum RawConversion {
    Zero { negative: bool },
    Finite { bits: u64, exact: bool, integral: bool },
    Underflow { negative: bool },
    Overflow,
}

/// Converts a parsed literal into its policy-independent raw binary64 outcome.
pub(super) fn convert_raw(lit: &DecimalLiteral<'_>) -> RawConversion {
    if lit.is_zero() {
        return RawConversion::Zero { negative: lit.is_negative() };
    }
    let order = lit.decimal_order();
    if order >= 309 {
        return RawConversion::Overflow;
    }
    if order <= -325 {
        return RawConversion::Underflow { negative: lit.is_negative() };
    }
    convert_in_range(lit)
}

/// Classifies a raw conversion result into [`Binary64Class`].
pub(super) const fn classify(raw: RawConversion) -> Binary64Class {
    match raw {
        RawConversion::Zero { negative } => Binary64Class::Zero { negative },
        RawConversion::Finite { exact: true, integral, .. } => Binary64Class::Exact { integral },
        RawConversion::Finite { exact: false, integral, .. } => Binary64Class::Rounds { integral },
        RawConversion::Underflow { .. } => Binary64Class::Underflows,
        RawConversion::Overflow => Binary64Class::Overflows,
    }
}

/// Applies `policy` to a raw conversion result.
pub(super) const fn apply_policy(
    raw: RawConversion,
    policy: ConversionPolicy,
) -> Result<ConversionOutcome<Binary64Finite>, ConversionError> {
    match raw {
        RawConversion::Zero { negative } => Ok(ConversionOutcome::Exact(signed_zero(negative))),
        RawConversion::Overflow => Err(ConversionError::Overflow),
        RawConversion::Underflow { negative } => apply_underflow(negative, policy),
        RawConversion::Finite { bits, exact, integral } => {
            apply_finite(bits, exact, integral, policy)
        }
    }
}

const fn signed_zero(negative: bool) -> Binary64Finite {
    if negative {
        Binary64Finite::NEGATIVE_ZERO
    } else {
        Binary64Finite::POSITIVE_ZERO
    }
}

const fn apply_underflow(
    negative: bool,
    policy: ConversionPolicy,
) -> Result<ConversionOutcome<Binary64Finite>, ConversionError> {
    match policy {
        ConversionPolicy::RoundNearestTiesEven => {
            Ok(ConversionOutcome::Rounded(signed_zero(negative)))
        }
        ConversionPolicy::Exact | ConversionPolicy::ExactIntegralOtherwiseRound => {
            Err(ConversionError::Underflow)
        }
    }
}

const fn apply_finite(
    bits: u64,
    exact: bool,
    integral: bool,
    policy: ConversionPolicy,
) -> Result<ConversionOutcome<Binary64Finite>, ConversionError> {
    let value = Binary64Finite::from_finite_bits_unchecked(bits);
    if exact {
        return Ok(ConversionOutcome::Exact(value));
    }
    match policy {
        ConversionPolicy::Exact => Err(ConversionError::PrecisionLoss),
        ConversionPolicy::ExactIntegralOtherwiseRound if integral => {
            Err(ConversionError::PrecisionLoss)
        }
        ConversionPolicy::RoundNearestTiesEven | ConversionPolicy::ExactIntegralOtherwiseRound => {
            Ok(ConversionOutcome::Rounded(value))
        }
    }
}

fn convert_in_range(lit: &DecimalLiteral<'_>) -> RawConversion {
    let sig = lit.to_truncated_significand();
    let (mut num, mut den, bin_exp) = build_ratio(sig.value, sig.exp10);
    let q = floor_log2_ratio(&num, &den, bin_exp);
    let p = (q - 52).max(MIN_SUBNORMAL_SHIFT);
    align_ratio(&mut num, &mut den, bin_exp - p);
    let (quot, rem_zero, cmp_half) = div_53_and_round_info(num, &den);
    let exact = rem_zero && !sig.truncated;
    let rounded = round_ties_even(quot, cmp_half, sig.truncated);
    let pack = PackArgs { q, p, mantissa: rounded, exact };
    pack_result(lit, pack)
}

#[derive(Clone, Copy)]
struct PackArgs {
    q: i32,
    p: i32,
    mantissa: u64,
    exact: bool,
}

fn build_ratio(mut sig: BigUint, exp10: i32) -> (BigUint, BigUint, i32) {
    let mut den = BigUint::from_u64(1);
    if exp10 >= 0 {
        sig.mul_pow5(exp10.unsigned_abs());
    } else {
        den.mul_pow5(exp10.unsigned_abs());
    }
    (sig, den, exp10)
}

#[allow(clippy::cast_possible_wrap)]
fn floor_log2_ratio(num: &BigUint, den: &BigUint, bin_exp: i32) -> i32 {
    let nb = num.bit_len() as i32;
    let db = den.bit_len() as i32;
    let diff = nb - db;
    let cmp = compare_shifted(num, den, diff);
    if cmp == Ordering::Less {
        bin_exp + diff - 1
    } else {
        bin_exp + diff
    }
}

fn compare_shifted(num: &BigUint, den: &BigUint, diff: i32) -> Ordering {
    if diff >= 0 {
        let mut shifted = den.clone();
        shifted.shl_bits(diff.unsigned_abs());
        num.cmp_val(&shifted)
    } else {
        let mut shifted = num.clone();
        shifted.shl_bits(diff.unsigned_abs());
        shifted.cmp_val(den)
    }
}

fn align_ratio(num: &mut BigUint, den: &mut BigUint, shift: i32) {
    if shift >= 0 {
        num.shl_bits(shift.unsigned_abs());
    } else {
        den.shl_bits(shift.unsigned_abs());
    }
}

fn div_53_and_round_info(mut num: BigUint, den: &BigUint) -> (u64, bool, Ordering) {
    let mut shifted = den.clone();
    shifted.shl_bits(52);
    let mut quot = 0_u64;
    for step in 0..53 {
        quot <<= 1;
        if num.cmp_val(&shifted) != Ordering::Less {
            num.sub_assign(&shifted);
            quot |= 1;
        }
        if step < 52 {
            shifted.shr1();
        }
    }
    let rem_zero = num.is_zero();
    num.shl1();
    let cmp_half = num.cmp_val(den);
    (quot, rem_zero, cmp_half)
}

const fn round_ties_even(quot: u64, cmp_half: Ordering, truncated: bool) -> u64 {
    match cmp_half {
        Ordering::Greater => quot + 1,
        Ordering::Equal if truncated || (quot & 1) == 1 => quot + 1,
        Ordering::Less | Ordering::Equal => quot,
    }
}

const fn pack_result(lit: &DecimalLiteral<'_>, args: PackArgs) -> RawConversion {
    let sign = if lit.is_negative() { 1_u64 << 63 } else { 0 };
    if args.q < MIN_NORMAL_EXP {
        return pack_subnormal(sign, args, lit);
    }
    pack_normal(sign, args, lit.is_integral())
}

const fn pack_subnormal(sign: u64, args: PackArgs, lit: &DecimalLiteral<'_>) -> RawConversion {
    if args.mantissa == 0 {
        return RawConversion::Underflow { negative: lit.is_negative() };
    }
    let bits =
        if args.mantissa == (1_u64 << 52) { sign | (1_u64 << 52) } else { sign | args.mantissa };
    RawConversion::Finite { bits, exact: args.exact, integral: lit.is_integral() }
}

const fn pack_normal(sign: u64, args: PackArgs, integral: bool) -> RawConversion {
    let (m, adj_p) = if args.mantissa == (1_u64 << 53) {
        (args.mantissa >> 1, args.p + 1)
    } else {
        (args.mantissa, args.p)
    };
    let biased = adj_p + 1075;
    if biased > MAX_BIASED_EXP {
        return RawConversion::Overflow;
    }
    let frac = m & ((1_u64 << 52) - 1);
    let bits = sign | ((biased.unsigned_abs() as u64) << 52) | frac;
    RawConversion::Finite { bits, exact: args.exact, integral }
}

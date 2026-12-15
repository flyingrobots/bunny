//! Bounded, lossless decimal literal parser (`bunny.binary64.finite/v1`, §4.2).
//!
//! Strict core grammar: `[-] digits [. digits] [(e|E) [+-] digits]`, with at
//! least one ASCII digit on each side of a decimal point when present.

use super::bigint::{BigUint, POW10_9, SMALL_POW10};
use super::convert::{apply_policy, classify, convert_raw};
use super::{Binary64Class, Binary64Finite, ConversionError, ConversionOutcome, ConversionPolicy};

/// Maximum accepted input byte length.
///
/// Accommodates every canonical output of `bunny.binary64.finite/v1`, including
/// the 1,077-byte exact decimal expansion of `-2^-1074` (amendment A3).
pub const MAX_LITERAL_BYTES: usize = 2_048;

/// Maximum accepted significant decimal digits (leading and trailing zeros excluded).
///
/// Exceeds the 767-significant-digit worst-case exact expansion of any finite
/// binary64 value (amendment A3).
pub const MAX_SIGNIFICANT_DIGITS: usize = 1_024;

/// Maximum accepted absolute value of the written decimal exponent.
pub const MAX_EXPONENT_ABS: i32 = 100_000;

/// Maximum significant digits retained before collapsing remaining digits into
/// a sticky digit (768 exceeds both the 767-digit exact value bound and the
/// 768-digit exact midpoint bound for IEEE 754 binary64).
pub(super) const MAX_EXACT_BINARY64_DIGITS: usize = 768;

/// A bounded, losslessly parsed decimal literal borrowing the caller's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecimalLiteral<'a> {
    negative: bool,
    integer: &'a str,
    fraction: &'a str,
    exponent: i32,
    is_zero: bool,
    significant_digits: usize,
    adjusted_exponent: i64,
}

/// Result of parsing significant digits into a `BigUint` for binary64 conversion.
pub(super) struct TruncatedSignificand {
    /// Decimal significand value (at most 768 digits).
    pub value: BigUint,
    /// Decimal exponent of the least-significant digit in `value`.
    pub exp10: i32,
    /// True when nonzero digits beyond 768 were dropped.
    pub truncated: bool,
}

impl<'a> DecimalLiteral<'a> {
    /// Parses a decimal literal in the strict core grammar without allocating.
    ///
    /// # Errors
    ///
    /// Returns [`ConversionError::ResourceExhausted`] when input bytes,
    /// significant digits, or exponent magnitude exceed the profile bounds, or
    /// [`ConversionError::Malformed`] when the text does not match the grammar.
    pub fn parse(input: &'a str) -> Result<Self, ConversionError> {
        if input.len() > MAX_LITERAL_BYTES {
            return Err(ConversionError::ResourceExhausted);
        }
        let (negative, rest) = strip_sign(input)?;
        let (integer, rest) = split_digits(rest)?;
        let (fraction, rest) = split_fraction(rest)?;
        let exponent = parse_optional_exponent(rest)?;
        build_literal(negative, integer, fraction, exponent)
    }

    /// Returns true when the literal carries a leading `-` sign.
    #[must_use]
    pub const fn is_negative(&self) -> bool {
        self.negative
    }

    /// Returns true when the literal's exact mathematical value is zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.is_zero
    }

    /// Returns true when the literal's exact mathematical value is an integer.
    #[must_use]
    pub const fn is_integral(&self) -> bool {
        self.is_zero || self.adjusted_exponent >= 0
    }

    /// Returns the number of significant decimal digits (`0` for zero).
    #[must_use]
    pub const fn significant_digits(&self) -> usize {
        self.significant_digits
    }

    /// Returns the written decimal exponent (`0` when omitted).
    #[must_use]
    pub const fn exponent(&self) -> i32 {
        self.exponent
    }

    /// Returns the scientific base-10 order (`floor(log10(|v|))`) for nonzero literals.
    #[allow(clippy::cast_possible_wrap)]
    pub(super) const fn decimal_order(&self) -> i64 {
        self.adjusted_exponent + (self.significant_digits as i64) - 1
    }

    /// Classifies the literal's exact value with respect to `bunny.binary64.finite/v1`.
    #[must_use]
    pub fn classify_binary64(&self) -> Binary64Class {
        classify(convert_raw(self))
    }

    /// Converts the literal to [`Binary64Finite`] under `policy`.
    ///
    /// # Errors
    ///
    /// Returns [`ConversionError::Overflow`], [`ConversionError::Underflow`], or
    /// [`ConversionError::PrecisionLoss`] when `policy` refuses the conversion.
    pub fn to_binary64_finite(
        self,
        policy: ConversionPolicy,
    ) -> Result<ConversionOutcome<Binary64Finite>, ConversionError> {
        apply_policy(convert_raw(&self), policy)
    }

    /// Builds a `BigUint` of up to 768 significant digits plus a sticky flag.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub(super) fn to_truncated_significand(self) -> TruncatedSignificand {
        let max_keep = self.significant_digits.min(MAX_EXACT_BINARY64_DIGITS);
        let mut acc = DigitAccum::new(max_keep);
        acc.push_bytes(self.integer.as_bytes());
        acc.push_bytes(self.fraction.as_bytes());
        let value = acc.finish();
        let dropped = self.significant_digits - max_keep;
        let exp10 = (self.adjusted_exponent + dropped as i64) as i32;
        TruncatedSignificand { value, exp10, truncated: dropped > 0 }
    }
}

struct DigitAccum {
    value: BigUint,
    chunk: u32,
    chunk_len: usize,
    emitted: usize,
    max_keep: usize,
    started: bool,
}

impl DigitAccum {
    const fn new(max_keep: usize) -> Self {
        Self {
            value: BigUint::zero(),
            chunk: 0,
            chunk_len: 0,
            emitted: 0,
            max_keep,
            started: false,
        }
    }

    fn push_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.emitted >= self.max_keep {
                break;
            }
            if !self.started && byte == b'0' {
                continue;
            }
            self.push_digit(u32::from(byte - b'0'));
        }
    }

    fn push_digit(&mut self, digit: u32) {
        self.started = true;
        self.chunk = self.chunk * 10 + digit;
        self.chunk_len += 1;
        self.emitted += 1;
        if self.chunk_len == 9 {
            flush_chunk(&mut self.value, self.chunk, 9);
            self.chunk = 0;
            self.chunk_len = 0;
        }
    }

    fn finish(mut self) -> BigUint {
        flush_chunk(&mut self.value, self.chunk, self.chunk_len);
        self.value
    }
}

fn flush_chunk(value: &mut BigUint, chunk: u32, len: usize) {
    if len == 0 {
        return;
    }
    let scale = if len == 9 { POW10_9 } else { SMALL_POW10.get(len).copied().unwrap_or(1) };
    value.mul_u32(scale);
    value.add_u32(chunk);
}

fn strip_sign(input: &str) -> Result<(bool, &str), ConversionError> {
    if input.is_empty() {
        return Err(ConversionError::Malformed);
    }
    if let Some(rest) = input.strip_prefix('-') {
        Ok((true, rest))
    } else {
        Ok((false, input))
    }
}

fn split_digits(input: &str) -> Result<(&str, &str), ConversionError> {
    let count = input.bytes().take_while(u8::is_ascii_digit).count();
    if count == 0 {
        return Err(ConversionError::Malformed);
    }
    Ok(input.split_at(count))
}

fn split_fraction(input: &str) -> Result<(&str, &str), ConversionError> {
    let Some(after_dot) = input.strip_prefix('.') else {
        return Ok(("", input));
    };
    split_digits(after_dot)
}

fn parse_optional_exponent(input: &str) -> Result<i32, ConversionError> {
    if input.is_empty() {
        return Ok(0);
    }
    let rest = input
        .strip_prefix('e')
        .or_else(|| input.strip_prefix('E'))
        .ok_or(ConversionError::Malformed)?;
    parse_signed_exponent(rest)
}

fn parse_signed_exponent(input: &str) -> Result<i32, ConversionError> {
    let (neg, digits) = if let Some(rest) = input.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = input.strip_prefix('+') {
        (false, rest)
    } else {
        (false, input)
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ConversionError::Malformed);
    }
    accumulate_exponent(digits, neg)
}

fn accumulate_exponent(digits: &str, negative: bool) -> Result<i32, ConversionError> {
    let mut mag = 0_i32;
    let mut overflow = false;
    for byte in digits.bytes() {
        let d = i32::from(byte - b'0');
        mag = mag.saturating_mul(10).saturating_add(d);
        if mag > MAX_EXPONENT_ABS {
            overflow = true;
        }
    }
    if overflow {
        return Err(ConversionError::ResourceExhausted);
    }
    Ok(if negative { -mag } else { mag })
}

#[allow(clippy::cast_possible_wrap)]
fn build_literal<'a>(
    negative: bool,
    integer: &'a str,
    fraction: &'a str,
    exponent: i32,
) -> Result<DecimalLiteral<'a>, ConversionError> {
    let mut lit = zero_literal(negative, integer, fraction, exponent);
    let Some((first_nz, last_nz)) = find_nonzero_span(integer, fraction) else {
        return Ok(lit);
    };
    let significant_digits = last_nz - first_nz + 1;
    if significant_digits > MAX_SIGNIFICANT_DIGITS {
        return Err(ConversionError::ResourceExhausted);
    }
    let trailing = integer.len() + fraction.len() - 1 - last_nz;
    lit.is_zero = false;
    lit.significant_digits = significant_digits;
    lit.adjusted_exponent = i64::from(exponent) - (fraction.len() as i64) + (trailing as i64);
    Ok(lit)
}

const fn zero_literal<'a>(
    negative: bool,
    integer: &'a str,
    fraction: &'a str,
    exponent: i32,
) -> DecimalLiteral<'a> {
    DecimalLiteral {
        negative,
        integer,
        fraction,
        exponent,
        is_zero: true,
        significant_digits: 0,
        adjusted_exponent: 0,
    }
}

fn find_nonzero_span(integer: &str, fraction: &str) -> Option<(usize, usize)> {
    let mut first = None;
    let mut last = 0_usize;
    let bytes = integer.as_bytes().iter().chain(fraction.as_bytes().iter());
    for (idx, &byte) in bytes.enumerate() {
        if byte != b'0' {
            if first.is_none() {
                first = Some(idx);
            }
            last = idx;
        }
    }
    first.map(|start| (start, last))
}

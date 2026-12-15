//! Policy-aware canonical text formatting for `bunny.binary64.finite/v1` (§4.6).
//!
//! Works in `#![no_std]` with zero heap allocation by writing directly to a
//! `core::fmt::Write` sink from fixed stack buffers.

use core::fmt::{self, Write};

use super::bigint::{BigUint, POW10_9};
use super::dragon4::{shortest_digits, unpack_positive};
use super::{Binary64Finite, ConversionPolicy};

/// Lower inclusive scientific-exponent bound for fixed-point notation (`1e-6`).
const FIXED_EXP_MIN: i32 = -6;

/// Upper exclusive scientific-exponent bound for fixed-point notation (`1e21`).
const FIXED_EXP_MAX: i32 = 21;

/// Writes the canonical text of `value` under `policy` into `out`.
///
/// # Errors
///
/// Propagates any [`fmt::Error`] returned by `out`.
pub fn format_canonical(
    value: Binary64Finite,
    policy: ConversionPolicy,
    out: &mut impl Write,
) -> fmt::Result {
    if value.is_zero() {
        return out.write_str(if value.is_negative() { "-0.0" } else { "0.0" });
    }
    if value.is_negative() {
        out.write_char('-')?;
    }
    if use_exact_format(value, policy) {
        format_exact_positive(value.to_bits(), out)
    } else {
        format_shortest_positive(value.to_bits(), out)
    }
}

const fn use_exact_format(value: Binary64Finite, policy: ConversionPolicy) -> bool {
    match policy {
        ConversionPolicy::Exact => true,
        ConversionPolicy::RoundNearestTiesEven => false,
        ConversionPolicy::ExactIntegralOtherwiseRound => value.is_integral(),
    }
}

fn format_exact_positive(bits: u64, out: &mut impl Write) -> fmt::Result {
    let (m, p, _) = unpack_positive(bits);
    let tz = m.trailing_zeros();
    let m_odd = m >> tz;
    #[allow(clippy::cast_possible_wrap)]
    let p_eff = p + (tz as i32);
    if p_eff >= 0 {
        format_exact_integer(m_odd, p_eff.unsigned_abs(), out)
    } else {
        format_exact_fraction(m_odd, p_eff.unsigned_abs(), out)
    }
}

fn format_exact_integer(m_odd: u64, shift: u32, out: &mut impl Write) -> fmt::Result {
    let mut value = BigUint::from_u64(m_odd);
    value.shl_bits(shift);
    let mut buf = [b'0'; 320];
    let start = write_biguint_decimal(value, &mut buf);
    write_ascii_slice(buf.get(start..).unwrap_or(&[]), out)?;
    out.write_str(".0")
}

fn format_exact_fraction(m_odd: u64, frac_places: u32, out: &mut impl Write) -> fmt::Result {
    let mut value = BigUint::from_u64(m_odd);
    value.mul_pow5(frac_places);
    let mut buf = [b'0'; 800];
    let start = write_biguint_decimal(value, &mut buf);
    let digits = buf.get(start..).unwrap_or(&[]);
    let k = frac_places as usize;
    if digits.len() > k {
        let split = digits.len() - k;
        write_ascii_slice(digits.get(..split).unwrap_or(&[]), out)?;
        out.write_char('.')?;
        write_ascii_slice(digits.get(split..).unwrap_or(&[]), out)
    } else {
        out.write_str("0.")?;
        write_zeros(k - digits.len(), out)?;
        write_ascii_slice(digits, out)
    }
}

fn write_biguint_decimal(mut value: BigUint, buf: &mut [u8]) -> usize {
    let mut pos = buf.len();
    if value.is_zero() {
        pos = pos.saturating_sub(1);
        if let Some(slot) = buf.get_mut(pos) {
            *slot = b'0';
        }
        return pos;
    }
    while !value.is_zero() {
        let rem = value.div_rem_u32(POW10_9);
        let more = !value.is_zero();
        pos = write_u32_chunk(rem, more, buf, pos);
    }
    pos
}

fn write_u32_chunk(mut rem: u32, pad_nine: bool, buf: &mut [u8], mut pos: usize) -> usize {
    let mut count = 0_usize;
    while count < 9 && (pad_nine || rem > 0) {
        pos = pos.saturating_sub(1);
        if let Some(slot) = buf.get_mut(pos) {
            *slot = b'0' + (rem % 10) as u8;
        }
        rem /= 10;
        count += 1;
    }
    pos
}

fn format_shortest_positive(bits: u64, out: &mut impl Write) -> fmt::Result {
    let sd = shortest_digits(bits);
    let digits = sd.digits.get(..sd.len).unwrap_or(&[]);
    if sd.exp10 >= FIXED_EXP_MIN && sd.exp10 < FIXED_EXP_MAX {
        write_fixed(digits, sd.exp10, out)
    } else {
        write_scientific(digits, sd.exp10, out)
    }
}

fn write_fixed(digits: &[u8], exp10: i32, out: &mut impl Write) -> fmt::Result {
    if exp10 < 0 {
        let lead_zeros = exp10.unsigned_abs().saturating_sub(1) as usize;
        out.write_str("0.")?;
        write_zeros(lead_zeros, out)?;
        return write_ascii_slice(digits, out);
    }
    let int_digits = (exp10.unsigned_abs() as usize) + 1;
    if int_digits >= digits.len() {
        write_ascii_slice(digits, out)?;
        write_zeros(int_digits - digits.len(), out)?;
        out.write_str(".0")
    } else {
        write_ascii_slice(digits.get(..int_digits).unwrap_or(&[]), out)?;
        out.write_char('.')?;
        write_ascii_slice(digits.get(int_digits..).unwrap_or(&[]), out)
    }
}

fn write_scientific(digits: &[u8], exp10: i32, out: &mut impl Write) -> fmt::Result {
    let Some((&first, rest)) = digits.split_first() else {
        return Ok(());
    };
    out.write_char(char::from(first))?;
    if !rest.is_empty() {
        out.write_char('.')?;
        write_ascii_slice(rest, out)?;
    }
    write!(out, "e{exp10}")
}

fn write_zeros(count: usize, out: &mut impl Write) -> fmt::Result {
    for _ in 0..count {
        out.write_char('0')?;
    }
    Ok(())
}

fn write_ascii_slice(bytes: &[u8], out: &mut impl Write) -> fmt::Result {
    for &byte in bytes {
        out.write_char(char::from(byte))?;
    }
    Ok(())
}

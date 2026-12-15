//! Exact integer-only Dragon4 shortest-round-trip decimal digit generator.
//!
//! Produces the shortest decimal digit string that rounds back to the given
//! finite nonzero binary64 value under IEEE 754 round-to-nearest ties-to-even,
//! with deterministic tie-breaking (closer to the exact value; exact ties go
//! to the even last digit).

use core::cmp::Ordering;

use super::bigint::BigUint;

/// Maximum digits Dragon4 can emit for a binary64 value (at most 17).
pub(super) const MAX_SHORTEST_DIGITS: usize = 20;

/// Shortest decimal representation of a positive finite binary64 value.
pub(super) struct ShortestDigits {
    /// ASCII digits (`b'0'..=b'9'`).
    pub digits: [u8; MAX_SHORTEST_DIGITS],
    /// Number of valid digits in `digits`.
    pub len: usize,
    /// Scientific base-10 exponent (`d0.d1... * 10^exp10`).
    pub exp10: i32,
}

/// Internal Dragon4 big-integer state.
struct State {
    r: BigUint,
    s: BigUint,
    m_plus: BigUint,
    m_minus: BigUint,
    is_even: bool,
    k: i32,
}

/// Computes the shortest round-trip decimal digits for a positive finite binary64.
///
/// Caller guarantees `bits` is finite and nonzero (sign bit is ignored).
pub(super) fn shortest_digits(bits: u64) -> ShortestDigits {
    let (mantissa, shift_p, asymmetric) = unpack_positive(bits);
    let mut state = init_state(mantissa, shift_p, asymmetric);
    fixup(&mut state);
    generate_digits(&mut state)
}

/// Unpacks a positive finite binary64 into `(mantissa, shift_p, asymmetric)`.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
pub(super) const fn unpack_positive(bits: u64) -> (u64, i32, bool) {
    let biased = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1_u64 << 52) - 1);
    if biased == 0 {
        (frac, -1074, false)
    } else {
        let mantissa = (1_u64 << 52) | frac;
        let shift_p = biased - 1075;
        let asymmetric = frac == 0 && biased > 1;
        (mantissa, shift_p, asymmetric)
    }
}

fn init_state(mantissa: u64, shift_p: i32, asymmetric: bool) -> State {
    let (r, s, m_plus, m_minus) = init_unscaled(mantissa, shift_p, asymmetric);
    let log2_val = floor_log2_binary(mantissa, shift_p);
    let dec_k = estimate_k(log2_val);
    let mut state = State { r, s, m_plus, m_minus, is_even: (mantissa & 1) == 0, k: dec_k };
    scale_by_pow10(&mut state);
    state
}

fn init_unscaled(m: u64, p: i32, asymmetric: bool) -> (BigUint, BigUint, BigUint, BigUint) {
    if p >= 0 {
        init_unscaled_nonneg(m, p.unsigned_abs(), asymmetric)
    } else {
        init_unscaled_neg(m, p.unsigned_abs(), asymmetric)
    }
}

fn init_unscaled_nonneg(m: u64, pu: u32, asymmetric: bool) -> (BigUint, BigUint, BigUint, BigUint) {
    let extra = u32::from(asymmetric);
    let mut r = BigUint::from_u64(m);
    r.shl_bits(pu + 1 + extra);
    let s = BigUint::from_u64(2 << extra);
    let mut m_minus = BigUint::from_u64(1);
    m_minus.shl_bits(pu);
    let mut m_plus = m_minus.clone();
    if asymmetric {
        m_plus.shl1();
    }
    (r, s, m_plus, m_minus)
}

fn init_unscaled_neg(m: u64, neg_p: u32, asymmetric: bool) -> (BigUint, BigUint, BigUint, BigUint) {
    let extra = u32::from(asymmetric);
    let r = BigUint::from_u64(m << (1 + extra));
    let mut s = BigUint::from_u64(1);
    s.shl_bits(neg_p + 1 + extra);
    let m_plus = BigUint::from_u64(1 << extra);
    let m_minus = BigUint::from_u64(1);
    (r, s, m_plus, m_minus)
}

#[allow(clippy::cast_possible_wrap)]
const fn floor_log2_binary(mantissa: u64, shift_p: i32) -> i32 {
    (mantissa.ilog2() as i32) + shift_p
}

/// Estimates `ceil(log10(2^q))` using fixed integer scaling `78913 / 2^18 ≈ log10(2)`.
const fn estimate_k(log2_val: i32) -> i32 {
    ((log2_val * 78_913) >> 18) + 1
}

fn scale_by_pow10(state: &mut State) {
    if state.k >= 0 {
        state.s.mul_pow10(state.k.unsigned_abs());
    } else {
        let exp = state.k.unsigned_abs();
        state.r.mul_pow10(exp);
        state.m_plus.mul_pow10(exp);
        state.m_minus.mul_pow10(exp);
    }
}

fn fixup(state: &mut State) {
    while is_high_bound_reached(&state.r, &state.m_plus, &state.s, state.is_even) {
        state.s.mul_u32(10);
        state.k += 1;
    }
    loop {
        let mut r10 = state.r.clone();
        r10.mul_u32(10);
        let mut mp10 = state.m_plus.clone();
        mp10.mul_u32(10);
        if is_high_bound_reached(&r10, &mp10, &state.s, state.is_even) {
            break;
        }
        state.r = r10;
        state.m_plus = mp10;
        state.m_minus.mul_u32(10);
        state.k -= 1;
    }
}

fn is_high_bound_reached(r: &BigUint, m_plus: &BigUint, s: &BigUint, is_even: bool) -> bool {
    let mut sum = r.clone();
    sum.add_assign(m_plus);
    let cmp = sum.cmp_val(s);
    if is_even {
        cmp != Ordering::Less
    } else {
        cmp == Ordering::Greater
    }
}

fn generate_digits(state: &mut State) -> ShortestDigits {
    let mut digits = [b'0'; MAX_SHORTEST_DIGITS];
    let mut len = 0_usize;
    let exp10 = state.k - 1;
    loop {
        let (digit, stop) = next_digit(state);
        if let Some(slot) = digits.get_mut(len) {
            *slot = b'0' + digit;
            len += 1;
        }
        if stop || len >= MAX_SHORTEST_DIGITS {
            break;
        }
    }
    ShortestDigits { digits, len, exp10 }
}

fn next_digit(state: &mut State) -> (u8, bool) {
    state.r.mul_u32(10);
    state.m_plus.mul_u32(10);
    state.m_minus.mul_u32(10);
    let digit = div_digit(&mut state.r, &state.s);
    let low = is_low_reached(&state.r, &state.m_minus, state.is_even);
    let high = is_high_bound_reached(&state.r, &state.m_plus, &state.s, state.is_even);
    decide_digit(digit, low, high, state)
}

fn div_digit(r: &mut BigUint, s: &BigUint) -> u8 {
    let mut digit = 0_u8;
    while r.cmp_val(s) != Ordering::Less {
        r.sub_assign(s);
        digit += 1;
    }
    digit
}

fn is_low_reached(r: &BigUint, m_minus: &BigUint, is_even: bool) -> bool {
    let cmp = r.cmp_val(m_minus);
    if is_even {
        cmp != Ordering::Greater
    } else {
        cmp == Ordering::Less
    }
}

fn decide_digit(digit: u8, low: bool, high: bool, state: &State) -> (u8, bool) {
    match (low, high) {
        (false, false) => (digit, false),
        (true, false) => (digit, true),
        (false, true) => (digit + 1, true),
        (true, true) => (tie_break_digit(digit, &state.r, &state.s), true),
    }
}

fn tie_break_digit(digit: u8, r: &BigUint, s: &BigUint) -> u8 {
    let mut twice = r.clone();
    twice.shl1();
    match twice.cmp_val(s) {
        Ordering::Less => digit,
        Ordering::Equal if (digit & 1) == 0 => digit,
        Ordering::Greater | Ordering::Equal => digit + 1,
    }
}

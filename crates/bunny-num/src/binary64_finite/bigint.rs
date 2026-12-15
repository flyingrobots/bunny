//! Fixed-capacity unsigned big integer for exact decimal/binary64 conversions.
//!
//! Capacity is 96 `u32` limbs (3,072 bits = 384 bytes), which exceeds the proven
//! 2,641-bit ceiling for binary64 conversion and 1,132-bit ceiling for Dragon4.

use core::cmp::Ordering;

/// Number of 32-bit limbs in [`BigUint`].
const LIMBS: usize = 96;

/// `5^13`, the largest power of 5 that fits in `u32`.
const POW5_13: u32 = 1_220_703_125;

/// Small powers of 5 (`5^0` through `5^12`).
const SMALL_POW5: [u32; 13] = [
    1,
    5,
    25,
    125,
    625,
    3_125,
    15_625,
    78_125,
    390_625,
    1_953_125,
    9_765_625,
    48_828_125,
    244_140_625,
];

/// `10^9`, the largest power of 10 that fits in `u32`.
pub(super) const POW10_9: u32 = 1_000_000_000;

/// Small powers of 10 (`10^0` through `10^8`).
pub(super) const SMALL_POW10: [u32; 9] =
    [1, 10, 100, 1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000];

/// Stack-allocated unsigned integer with little-endian `u32` limbs.
#[derive(Clone, Debug)]
pub(super) struct BigUint {
    limbs: [u32; LIMBS],
    len: usize,
}

impl BigUint {
    /// Creates zero.
    pub(super) const fn zero() -> Self {
        Self { limbs: [0; LIMBS], len: 0 }
    }

    /// Creates a `BigUint` from a `u64`.
    #[allow(clippy::cast_possible_truncation)]
    pub(super) const fn from_u64(value: u64) -> Self {
        let mut out = Self::zero();
        let lo = value as u32;
        let hi = (value >> 32) as u32;
        if hi != 0 {
            // dojo: allow indexing -- LIMBS is 96, so indices 0 and 1 are in bounds
            out.limbs[0] = lo;
            // dojo: allow indexing -- LIMBS is 96, so indices 0 and 1 are in bounds
            out.limbs[1] = hi;
            out.len = 2;
        } else if lo != 0 {
            // dojo: allow indexing -- LIMBS is 96, so index 0 is in bounds
            out.limbs[0] = lo;
            out.len = 1;
        }
        out
    }

    /// Returns true when the value is zero.
    pub(super) const fn is_zero(&self) -> bool {
        self.len == 0
    }

    /// Returns the number of bits needed to represent the value (`0` for zero).
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn bit_len(&self) -> u32 {
        let Some(top) = self.len.checked_sub(1).and_then(|idx| self.limbs.get(idx)) else {
            return 0;
        };
        let lower_bits = ((self.len - 1) as u32).saturating_mul(32);
        lower_bits.saturating_add(32 - top.leading_zeros())
    }

    /// Compares two `BigUint` values numerically.
    pub(super) fn cmp_val(&self, other: &Self) -> Ordering {
        if self.len != other.len {
            return self.len.cmp(&other.len);
        }
        let mut idx = self.len;
        while idx > 0 {
            idx -= 1;
            let a = self.limbs.get(idx).copied().unwrap_or(0);
            let b = other.limbs.get(idx).copied().unwrap_or(0);
            if a != b {
                return a.cmp(&b);
            }
        }
        Ordering::Equal
    }

    /// Adds a `u32` in place.
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn add_u32(&mut self, rhs: u32) {
        if rhs == 0 {
            return;
        }
        let mut carry = u64::from(rhs);
        for slot in self.limbs.iter_mut().take(self.len) {
            let sum = u64::from(*slot) + carry;
            *slot = sum as u32;
            carry = sum >> 32;
            if carry == 0 {
                return;
            }
        }
        self.push_limb(carry as u32);
    }

    /// Multiplies in place by a `u32`.
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn mul_u32(&mut self, rhs: u32) {
        if self.len == 0 || rhs == 1 {
            return;
        }
        if rhs == 0 {
            self.len = 0;
            return;
        }
        let factor = u64::from(rhs);
        let mut carry = 0_u64;
        for slot in self.limbs.iter_mut().take(self.len) {
            let prod = u64::from(*slot) * factor + carry;
            *slot = prod as u32;
            carry = prod >> 32;
        }
        if carry != 0 {
            self.push_limb(carry as u32);
        }
    }

    /// Multiplies in place by `5^exp`.
    pub(super) fn mul_pow5(&mut self, mut exp: u32) {
        while exp >= 13 {
            self.mul_u32(POW5_13);
            exp -= 13;
        }
        if let Some(&factor) = SMALL_POW5.get(exp as usize) {
            self.mul_u32(factor);
        }
    }

    /// Multiplies in place by `10^exp`.
    pub(super) fn mul_pow10(&mut self, mut exp: u32) {
        while exp >= 9 {
            self.mul_u32(POW10_9);
            exp -= 9;
        }
        if let Some(&factor) = SMALL_POW10.get(exp as usize) {
            self.mul_u32(factor);
        }
    }

    /// Shifts left by `bits` bits in place.
    pub(super) fn shl_bits(&mut self, bits: u32) {
        if self.len == 0 || bits == 0 {
            return;
        }
        let word_shift = (bits / 32) as usize;
        let bit_shift = bits % 32;
        if word_shift > 0 {
            self.shl_words(word_shift);
        }
        if bit_shift > 0 {
            self.shl_small(bit_shift);
        }
    }

    /// Multiplies in place by 2.
    pub(super) fn shl1(&mut self) {
        self.shl_small(1);
    }

    /// Divides in place by 2 (floor).
    pub(super) fn shr1(&mut self) {
        let mut carry = 0_u32;
        let mut idx = self.len;
        while idx > 0 {
            idx -= 1;
            if let Some(slot) = self.limbs.get_mut(idx) {
                let next_carry = *slot & 1;
                *slot = (*slot >> 1) | (carry << 31);
                carry = next_carry;
            }
        }
        self.trim();
    }

    /// Adds `rhs` in place.
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn add_assign(&mut self, rhs: &Self) {
        let max_len = self.len.max(rhs.len);
        let mut carry = 0_u64;
        for idx in 0..max_len {
            let sum = u64::from(self.limb_at(idx)) + u64::from(rhs.limb_at(idx)) + carry;
            if let Some(slot) = self.limbs.get_mut(idx) {
                *slot = sum as u32;
            }
            carry = sum >> 32;
        }
        self.len = max_len;
        if carry != 0 {
            self.push_limb(carry as u32);
        }
    }

    fn limb_at(&self, idx: usize) -> u32 {
        if idx < self.len {
            self.limbs.get(idx).copied().unwrap_or(0)
        } else {
            0
        }
    }

    /// Subtracts `rhs` in place (caller guarantees `self >= rhs`).
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn sub_assign(&mut self, rhs: &Self) {
        let mut borrow = 0_u64;
        for idx in 0..self.len {
            let a = u64::from(self.limbs.get(idx).copied().unwrap_or(0));
            let b =
                if idx < rhs.len { u64::from(rhs.limbs.get(idx).copied().unwrap_or(0)) } else { 0 };
            let need = b + borrow;
            let diff = a.wrapping_sub(need);
            borrow = u64::from(a < need);
            if let Some(slot) = self.limbs.get_mut(idx) {
                *slot = diff as u32;
            }
        }
        self.trim();
    }

    /// Divides in place by `rhs` (`rhs > 0`) and returns the remainder.
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn div_rem_u32(&mut self, rhs: u32) -> u32 {
        if self.len == 0 || rhs == 0 {
            return 0;
        }
        let divisor = u64::from(rhs);
        let mut rem = 0_u64;
        let mut idx = self.len;
        while idx > 0 {
            idx -= 1;
            if let Some(slot) = self.limbs.get_mut(idx) {
                let cur = (rem << 32) | u64::from(*slot);
                *slot = (cur / divisor) as u32;
                rem = cur % divisor;
            }
        }
        self.trim();
        rem as u32
    }

    fn shl_words(&mut self, words: usize) {
        let new_len = self.len.saturating_add(words).min(LIMBS);
        let mut idx = new_len;
        while idx > words {
            idx -= 1;
            let src = self.limbs.get(idx - words).copied().unwrap_or(0);
            if let Some(dst) = self.limbs.get_mut(idx) {
                *dst = src;
            }
        }
        for slot in self.limbs.iter_mut().take(words.min(LIMBS)) {
            *slot = 0;
        }
        self.len = new_len;
        self.trim();
    }

    fn shl_small(&mut self, bits: u32) {
        let mut carry = 0_u32;
        for slot in self.limbs.iter_mut().take(self.len) {
            let next_carry = *slot >> (32 - bits);
            *slot = (*slot << bits) | carry;
            carry = next_carry;
        }
        if carry != 0 {
            self.push_limb(carry);
        }
    }

    fn push_limb(&mut self, value: u32) {
        if let Some(slot) = self.limbs.get_mut(self.len) {
            *slot = value;
            self.len += 1;
        }
    }

    fn trim(&mut self) {
        while self.len > 0 {
            let top = self.limbs.get(self.len - 1).copied().unwrap_or(0);
            if top != 0 {
                break;
            }
            self.len -= 1;
        }
    }
}

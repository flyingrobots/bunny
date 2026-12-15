//! Independent quarter-wave sine oracle used by the angle and ease contract tests.

const FRAC: u32 = 124;
pub(crate) const ONE: u128 = 1 << FRAC;
const LOW: u128 = (1 << 64) - 1;

/// `floor(a b / 2^124)` for `a, b < 2^126`.
pub(crate) fn fx_mul(a: u128, b: u128) -> u128 {
    let (a1, a0, b1, b0) = (a >> 64, a & LOW, b >> 64, b & LOW);
    let low = a0 * b0;
    let middle = a1 * b0 + a0 * b1 + (low >> 64);
    ((a1 * b1) << (128 - FRAC)) + (middle >> (FRAC - 64))
}

/// `pi` by Machin's formula, `16 atan(1/5) - 4 atan(1/239)`, each by its series in `1/m`.
pub(crate) fn machin_pi() -> u128 {
    let atan_inverse = |m: u128| {
        let (mut power, mut sum, mut k) = (ONE / m, 0_i128, 0_u128);
        while power != 0 {
            let term = i128::try_from(power / (2 * k + 1)).expect("atan term fits signed Q124");
            sum += if k % 2 == 0 { term } else { -term };
            power /= m * m;
            k += 1;
        }
        u128::try_from(sum).expect("atan of positive argument")
    };
    16 * atan_inverse(5) - 4 * atan_inverse(239)
}

/// `sin(pi r / 2^33)` for `r` in `[0, 2^32]`, by the Taylor series at `x <= pi / 2`.
pub(crate) fn oracle_sin(pi: u128, r: i64) -> u128 {
    let x = (pi >> 33) * u128::try_from(r).expect("nonnegative quarter position");
    let x2 = fx_mul(x, x);
    let (mut term, mut positive, mut negative, mut n) = (x, 0_u128, 0_u128, 1_u128);
    while term != 0 {
        if n % 4 == 1 {
            positive += term;
        } else {
            negative += term;
        }
        term = fx_mul(term, x2) / ((n + 1) * (n + 2));
        n += 2;
    }
    positive - negative
}

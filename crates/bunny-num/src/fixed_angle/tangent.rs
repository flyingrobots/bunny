//! Checked tangent in Q32.32. Evaluate the cotangent of the distance from the nearer pole.
//! The domain certificate and all-input error proof are in the angle-trigonometry chapter.

use super::{mul_q62, taylor_sin_q62, FixedAngle, HALF_PI_Q62, TURN_UNITS_PER_RADIAN_Q64};
use crate::fixed_q32_32::{round_shift_right_u128, rounded_abs_quotient};
use crate::FixedQ32_32;

const QUARTER: u64 = 1 << 62;
/// At the preceding tick the exact magnitude exceeds even the negative output limit.
const FIRST_FINITE: u64 = 1_367_130_552;
/// The pole expansion ends at pi/128 radians.
const EXPANSION_END: u64 = 1 << 56;

impl FixedAngle {
    /// Returns the tangent within one Q32.32 raw unit of the mathematical value.
    ///
    /// Returns `None` at either pole or when the exact result lies outside the signed
    /// Q32.32 range. Every other input returns a value, identical across targets.
    #[must_use]
    pub fn tan(self) -> Option<FixedQ32_32> {
        let phase = self.raw() % (2 * QUARTER);
        let distance = phase.abs_diff(QUARTER);
        if distance < FIRST_FINITE {
            return None;
        }
        let magnitude = if distance <= EXPANSION_END {
            pole_magnitude(distance)
        } else {
            ordinary_magnitude(distance)
        };
        let signed = if phase > QUARTER { -magnitude } else { magnitude };
        i64::try_from(signed).ok().map(FixedQ32_32::from_raw)
    }
}

/// The angle in radians with 62 fractional bits for a distance of at most a quarter turn.
const fn radians_q62(distance: u64) -> i128 {
    (distance as i128 * HALF_PI_Q62) >> 62
}

/// Near a pole evaluate 1/x - x/3 - x^3/45, with 16 guard bits below a Q32.32 raw unit.
#[allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
const fn pole_magnitude(distance: u64) -> i128 {
    let inverse = (TURN_UNITS_PER_RADIAN_Q64 << 16) / distance as u128;
    let x = radians_q62(distance);
    let cube = mul_q62(mul_q62(x, x), x);
    let correction = ((x / 3 + cube / 45) >> 14) as u128;
    // The distance cutoff puts the positive result below 2^63, even before applying its sign.
    round_shift_right_u128(inverse - correction, 16) as i128
}

/// Away from poles divide two Q62 sine values, rounding only the quotient to Q32.32.
const fn ordinary_magnitude(distance: u64) -> i128 {
    let numerator = taylor_sin_q62(radians_q62(QUARTER - distance));
    let denominator = taylor_sin_q62(radians_q62(distance));
    rounded_abs_quotient(numerator << 32, denominator)
}

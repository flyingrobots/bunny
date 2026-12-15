//! Checked tangent domain, golden bits and Q32.32 error (AT-TP-041 to AT-TP-043).
//! The independent oracle brackets the original angle with inverse tangents in Q124 radians.

#[allow(dead_code, reason = "the shared oracle also serves conversion and atan2 tests")]
mod angle_oracle;

use angle_oracle::Oracle;
use bunny_num::{FixedAngle, FixedQ32_32};
use wasm_bindgen_test::wasm_bindgen_test;

const QUARTER: u64 = 1 << 62;
const HALF: u64 = 1 << 63;
const ONE: u64 = 1 << 32;
const FIRST: u64 = 1_367_130_552;
const SEAM: u64 = 1 << 56;
// Each Machin/atan oracle value is within 2^-110 radians. Reserve 2^-106 at each comparison.
const MARGIN: u128 = 1 << 18;

fn tan(raw: u64) -> Option<i64> {
    FixedAngle::from_raw(raw).tan().map(FixedQ32_32::raw)
}

/// The radian distance from a pole at which |tan| equals raw / 2^32.
fn inverse_distance(oracle: &Oracle, raw: u64, half_pi: u128) -> u128 {
    if raw < ONE {
        half_pi - oracle.atan(u128::from(raw), u128::from(ONE))
    } else {
        oracle.atan(u128::from(ONE), u128::from(raw))
    }
}

/// Floor of d * (pi/2) / 2^62, keeping all 124 fractional bits without a wide product.
fn radians(d: u64, half_pi: u128) -> u128 {
    let d = u128::from(d);
    d * (half_pi >> 62) + ((d * (half_pi & (u128::from(QUARTER) - 1))) >> 62)
}

#[wasm_bindgen_test(unsupported = test)]
fn at_tp_041_exact_poles_and_signed_overflow_boundaries() {
    let oracle = Oracle::new();
    let half_pi = 2 * oracle.atan(1, 1);
    for pole in [QUARTER, HALF + QUARTER] {
        for distance in [0, 1, FIRST - 2, FIRST - 1, FIRST, FIRST + 1] {
            let x = radians(distance, half_pi);
            for (angle, limit) in [(pole - distance, HALF - 1), (pole + distance, HALF)] {
                let edge = inverse_distance(&oracle, limit, half_pi);
                assert!(x.abs_diff(edge) > MARGIN);
                assert_eq!(tan(angle).is_some(), x > edge, "angle={angle}");
            }
        }
    }
}

#[wasm_bindgen_test(unsupported = test)]
fn at_tp_042_signed_golden_bits_symmetry_and_periodicity() {
    for (distance, magnitude) in [
        (FIRST, 9_223_372_031_139_551_281),
        (FIRST + 1, 9_223_372_024_393_032_442),
        (1 << 36, 183_493_156_455_125_043),
        (SEAM - 1, 174_957_571_017),
        (SEAM, 174_957_571_017),
        (SEAM + 1, 174_957_571_017),
        (1 << 60, 10_368_968_296),
        (3 << 59, 6_427_872_806),
        (QUARTER / 2, 4_294_967_296),
        (QUARTER - 1, 0),
        (QUARTER, 0),
    ] {
        for pole in [QUARTER, HALF + QUARTER] {
            assert_eq!(tan(pole - distance), Some(magnitude));
            assert_eq!(tan(pole.wrapping_add(distance)), Some(-magnitude));
        }
    }
}

fn verify_angle(oracle: &Oracle, half_pi: u128, raw: u64) {
    let phase = raw % HALF;
    let x = radians(phase.abs_diff(QUARTER), half_pi);
    let limit = if phase > QUARTER { HALF } else { HALF - 1 };
    let edge = inverse_distance(oracle, limit, half_pi);
    assert!(x.abs_diff(edge) > MARGIN);
    let result = tan(raw);
    assert_eq!(result.is_some(), x > edge, "domain at {raw}");
    assert_eq!(tan(raw.wrapping_add(HALF)), result);
    assert_eq!(tan(raw.wrapping_neg()), result.map(|v| -v));
    if let Some(value) = result {
        assert!(value == 0 || (value < 0) == (phase > QUARTER));
        let m = value.unsigned_abs();
        assert!(x > inverse_distance(oracle, m + 1, half_pi) + MARGIN, "upper at {raw}");
        if m > 1 {
            assert!(x + MARGIN < inverse_distance(oracle, m - 1, half_pi), "lower at {raw}");
        }
    }
}

#[wasm_bindgen_test(unsupported = test)]
fn at_tp_043_stratified_angles_stay_inside_the_inverse_oracle_bracket() {
    let oracle = Oracle::new();
    let half_pi = 2 * oracle.atan(1, 1);
    for center in [FIRST, SEAM, QUARTER / 2] {
        for distance in center - 64..=center + 64 {
            verify_angle(&oracle, half_pi, QUARTER - distance);
        }
    }
    let mut seed = 0xB002_A461_0244_0043_u64;
    for shift in 0..62 {
        for _ in 0..32 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            verify_angle(&oracle, half_pi, seed);
            verify_angle(&oracle, half_pi, QUARTER - ((seed % QUARTER) >> shift));
        }
    }
}

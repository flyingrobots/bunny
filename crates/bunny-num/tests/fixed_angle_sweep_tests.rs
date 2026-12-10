//! Full-turn sampled maximum error of the public sine and cosine kernel (AT-TP-040).

mod sine_oracle;

use bunny_num::FixedAngle;
use sine_oracle::{machin_pi, oracle_sin};
use wasm_bindgen_test::wasm_bindgen_test;

const QUARTER_POINTS: u64 = 1 << 20;
const RAW_UNIT: i128 = 1 << 92;

#[derive(Default)]
struct Maximum {
    error: u128,
    angle: u64,
}

impl Maximum {
    fn observe(&mut self, angle: u64, value: i64, exact: i128) {
        let scaled = i128::from(value).checked_mul(RAW_UNIT).expect("kernel output in range");
        let error = scaled.abs_diff(exact);
        assert!(error <= RAW_UNIT.unsigned_abs(), "angle={angle:#018x} value={value}");
        if error > self.error || (error == self.error && angle < self.angle) {
            self.error = error;
            self.angle = angle;
        }
    }

    fn nano_raw(&self) -> u128 {
        (self.error * 1_000_000_000) >> 92
    }
}

fn quarter_sine(pi: u128, index: u64) -> i128 {
    let position = i64::try_from(index << 12).expect("quarter grid fits in 32 bits plus one");
    i128::try_from(oracle_sin(pi, position)).expect("quarter sine fits signed Q124")
}

fn sweep() -> (u64, [Maximum; 2]) {
    let pi = machin_pi();
    let mut maxima = [Maximum::default(), Maximum::default()];
    let mut count = 0;
    for index in 0..QUARTER_POINTS {
        let s = quarter_sine(pi, index);
        let c = quarter_sine(pi, QUARTER_POINTS - index);
        for (quadrant, sin, cos) in [(0, s, c), (1, c, -s), (2, -s, -c), (3, -c, s)] {
            let raw = (quadrant * QUARTER_POINTS + index) << 42;
            let (actual_sin, actual_cos) = FixedAngle::from_raw(raw).sin_cos();
            maxima[0].observe(raw, actual_sin.raw(), sin);
            maxima[1].observe(raw, actual_cos.raw(), cos);
            count += 1;
        }
    }
    (count, maxima)
}

#[wasm_bindgen_test(unsupported = test)]
fn at_tp_040_full_turn_error_sweep_reproduces_both_witnesses() {
    let (points, maxima) = sweep();
    assert_eq!(points, 1 << 22);
    let witnesses = [0x3ee7_0c00_0000_0000, 0x0118_f400_0000_0000];
    for ((name, maximum), expected_angle) in ["sin", "cos"].into_iter().zip(maxima).zip(witnesses) {
        let error = maximum.nano_raw();
        println!(
            "{name} points={points} max_error_nano_raw={error} at_angle={:#018x}",
            maximum.angle
        );
        assert_eq!((error, maximum.angle), (500_046_572, expected_angle));
    }
}

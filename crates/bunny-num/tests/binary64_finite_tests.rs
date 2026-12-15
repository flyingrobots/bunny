//! Conformance corpus, edge-case, bound, differential, and property tests for
//! `bunny.binary64.finite/v1` (`docs/topics/finite-binary64/test-plan.md`).

use std::fmt::Write as _;

use bunny_num::binary64_finite::{MAX_EXPONENT_ABS, MAX_LITERAL_BYTES, MAX_SIGNIFICANT_DIGITS};
use bunny_num::{
    Binary64Class, Binary64Finite, ConversionError, ConversionOutcome, ConversionPolicy,
    DecimalLiteral, BINARY64_FINITE_PROFILE_ID,
};
use wasm_bindgen_test::wasm_bindgen_test;

const CORPUS_JSONL: &str = include_str!("../corpus/binary64_finite_v1.jsonl");

#[derive(Debug)]
struct CorpusRow<'a> {
    profile: &'a str,
    literal: &'a str,
    policy: &'a str,
    outcome: &'a str,
    bits: Option<&'a str>,
    canonical: Option<&'a str>,
    error: Option<&'a str>,
}

fn parse_corpus_row(line: &str) -> CorpusRow<'_> {
    let inner = line.trim().strip_prefix('{').and_then(|s| s.strip_suffix('}')).unwrap();
    let mut profile = None;
    let mut literal = None;
    let mut policy = None;
    let mut outcome = None;
    let mut bits = None;
    let mut canonical = None;
    let mut error = None;
    for pair in inner.split(',') {
        let (raw_k, raw_v) = pair.split_once(':').unwrap();
        let k = raw_k.trim().strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap();
        let v = raw_v.trim().strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap();
        match k {
            "profile" => profile = Some(v),
            "literal" => literal = Some(v),
            "policy" => policy = Some(v),
            "outcome" => outcome = Some(v),
            "bits" => bits = Some(v),
            "canonical" => canonical = Some(v),
            "error" => error = Some(v),
            other => panic!("unexpected corpus field: {other}"),
        }
    }
    CorpusRow {
        profile: profile.unwrap(),
        literal: literal.unwrap(),
        policy: policy.unwrap(),
        outcome: outcome.unwrap(),
        bits,
        canonical,
        error,
    }
}

fn error_id(err: ConversionError) -> &'static str {
    match err {
        ConversionError::Malformed => "malformed",
        ConversionError::ResourceExhausted => "resource-exhausted",
        ConversionError::Overflow => "overflow",
        ConversionError::Underflow => "underflow",
        ConversionError::PrecisionLoss => "precision-loss",
    }
}

fn run_corpus_for_policy(target_policy: ConversionPolicy) {
    let mut count = 0_usize;
    for (line_no, line) in CORPUS_JSONL.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row = parse_corpus_row(line);
        assert_eq!(row.profile, BINARY64_FINITE_PROFILE_ID, "line {}", line_no + 1);
        let policy = ConversionPolicy::from_id(row.policy).unwrap();
        assert_eq!(policy.id(), row.policy);
        if policy != target_policy {
            continue;
        }
        count += 1;
        let result = Binary64Finite::parse_str(row.literal, policy);
        match row.outcome {
            "exact" | "rounded" => {
                let outcome = result.unwrap_or_else(|err| {
                    panic!("line {} ({}): unexpected error {err:?}", line_no + 1, row.literal)
                });
                assert_eq!(
                    outcome.is_exact(),
                    row.outcome == "exact",
                    "line {} ({}): exactness mismatch",
                    line_no + 1,
                    row.literal
                );
                let val = outcome.value();
                let expected_bits = u64::from_str_radix(row.bits.unwrap(), 16).unwrap();
                assert_eq!(
                    val.to_bits(),
                    expected_bits,
                    "line {} ({}): bits mismatch (got {:016x}, want {:016x})",
                    line_no + 1,
                    row.literal,
                    val.to_bits(),
                    expected_bits
                );
                let canonical = val.canonical_text(policy).to_string();
                assert_eq!(
                    canonical,
                    row.canonical.unwrap(),
                    "line {} ({}): canonical mismatch",
                    line_no + 1,
                    row.literal
                );
                // Closure, round-trip, and idempotence on every accepted corpus row.
                let reparsed = Binary64Finite::parse_str(&canonical, policy)
                    .unwrap_or_else(|err| panic!("canonical text refused: {canonical}: {err:?}"))
                    .value();
                assert_eq!(reparsed.to_bits(), val.to_bits(), "round-trip failed for {canonical}");
                assert_eq!(
                    reparsed.canonical_text(policy).to_string(),
                    canonical,
                    "idempotence failed for {canonical}"
                );
            }
            "error" => {
                let err = result.unwrap_err();
                assert_eq!(
                    error_id(err),
                    row.error.unwrap(),
                    "line {} ({}): error kind mismatch",
                    line_no + 1,
                    row.literal
                );
            }
            other => panic!("unexpected outcome {other}"),
        }
    }
    assert!(count >= 40, "expected >= 40 corpus rows for {target_policy:?}, got {count}");
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_001_corpus_exact_integral_otherwise_round() {
    run_corpus_for_policy(ConversionPolicy::ExactIntegralOtherwiseRound);
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_002_corpus_round_nearest_ties_even() {
    run_corpus_for_policy(ConversionPolicy::RoundNearestTiesEven);
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_003_corpus_exact_policy() {
    run_corpus_for_policy(ConversionPolicy::Exact);
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_004_signed_zero_and_negative_underflow() {
    for policy in [
        ConversionPolicy::Exact,
        ConversionPolicy::RoundNearestTiesEven,
        ConversionPolicy::ExactIntegralOtherwiseRound,
    ] {
        for neg_zero in ["-0", "-0.0", "-0e5", "-0.000e-10"] {
            let out = Binary64Finite::parse_str(neg_zero, policy).unwrap();
            assert_eq!(out, ConversionOutcome::Exact(Binary64Finite::NEGATIVE_ZERO));
            assert_eq!(out.value().to_bits(), 0x8000_0000_0000_0000);
            assert_eq!(out.value().canonical_text(policy).to_string(), "-0.0");
        }
        for pos_zero in ["0", "0.0", "0e5", "0.000e-10"] {
            let out = Binary64Finite::parse_str(pos_zero, policy).unwrap();
            assert_eq!(out, ConversionOutcome::Exact(Binary64Finite::POSITIVE_ZERO));
            assert_eq!(out.value().to_bits(), 0x0000_0000_0000_0000);
            assert_eq!(out.value().canonical_text(policy).to_string(), "0.0");
        }
    }
    for neg_underflow in ["-2e-324", "-1e-400", "-1e-1000"] {
        let rne = Binary64Finite::parse_str(neg_underflow, ConversionPolicy::RoundNearestTiesEven)
            .unwrap();
        assert_eq!(rne, ConversionOutcome::Rounded(Binary64Finite::NEGATIVE_ZERO));
        assert_eq!(
            Binary64Finite::parse_str(neg_underflow, ConversionPolicy::Exact),
            Err(ConversionError::Underflow)
        );
        assert_eq!(
            Binary64Finite::parse_str(neg_underflow, ConversionPolicy::ExactIntegralOtherwiseRound),
            Err(ConversionError::Underflow)
        );
    }
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_005_exact_classification_independent_of_spelling() {
    let cases = [
        ("0", Binary64Class::Zero { negative: false }),
        ("-0e5", Binary64Class::Zero { negative: true }),
        ("1", Binary64Class::Exact { integral: true }),
        ("1.0", Binary64Class::Exact { integral: true }),
        ("1e0", Binary64Class::Exact { integral: true }),
        ("1e22", Binary64Class::Exact { integral: true }),
        ("99999999999999991611392", Binary64Class::Exact { integral: true }),
        ("0.5", Binary64Class::Exact { integral: false }),
        ("9007199254740993", Binary64Class::Rounds { integral: true }),
        ("9007199254740993.0", Binary64Class::Rounds { integral: true }),
        ("9007199254740993e0", Binary64Class::Rounds { integral: true }),
        ("1e23", Binary64Class::Rounds { integral: true }),
        ("1e300", Binary64Class::Rounds { integral: true }),
        ("0.1", Binary64Class::Rounds { integral: false }),
        ("3e-324", Binary64Class::Rounds { integral: false }),
        ("2e-324", Binary64Class::Underflows),
        ("1e-400", Binary64Class::Underflows),
        ("1e400", Binary64Class::Overflows),
    ];
    for (lit_str, expected) in cases {
        let lit = DecimalLiteral::parse(lit_str).unwrap();
        assert_eq!(lit.classify_binary64(), expected, "literal {lit_str}");
    }
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_006_domain_equality_ordering_and_f64_boundary() {
    assert_ne!(Binary64Finite::NEGATIVE_ZERO, Binary64Finite::POSITIVE_ZERO);
    assert!(Binary64Finite::NEGATIVE_ZERO < Binary64Finite::POSITIVE_ZERO);
    assert!(Binary64Finite::MIN < Binary64Finite::NEGATIVE_ZERO);
    assert!(Binary64Finite::POSITIVE_ZERO < Binary64Finite::MIN_POSITIVE_SUBNORMAL);
    assert!(Binary64Finite::MIN_POSITIVE_SUBNORMAL < Binary64Finite::MAX);

    // Non-finite bits are rejected.
    assert_eq!(Binary64Finite::from_bits(0x7FF0_0000_0000_0000), None);
    assert_eq!(Binary64Finite::from_bits(0xFFF0_0000_0000_0000), None);
    assert_eq!(Binary64Finite::from_bits(0x7FF8_0000_0000_0000), None);
    assert_eq!(Binary64Finite::from_bits(0x7FF0_0000_0000_0001), None);

    // Boundary f64 conversions.
    // dojo: allow float-boundary -- testing f64 boundary rejection of NaN and infinities
    assert_eq!(Binary64Finite::try_from_f64(f64::NAN), None);
    // dojo: allow float-boundary -- testing f64 boundary rejection of NaN and infinities
    assert_eq!(Binary64Finite::try_from_f64(f64::INFINITY), None);
    // dojo: allow float-boundary -- testing f64 boundary rejection of NaN and infinities
    assert_eq!(Binary64Finite::try_from_f64(f64::NEG_INFINITY), None);
    // dojo: allow float-boundary -- testing f64 boundary round-trip for -0.0
    let neg_z = Binary64Finite::try_from_f64(-0.0_f64).unwrap();
    assert_eq!(neg_z, Binary64Finite::NEGATIVE_ZERO);
    // dojo: allow float-boundary -- testing f64 boundary egress bit identity
    assert_eq!(neg_z.to_f64().to_bits(), 0x8000_0000_0000_0000);
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_007_ties_to_even_normal_and_subnormal() {
    // 2^53 + 1 ties between 2^53 (even) and 2^53 + 2 (odd) -> 2^53.
    let a = Binary64Finite::parse_str("9007199254740993", ConversionPolicy::RoundNearestTiesEven)
        .unwrap();
    assert_eq!(
        a,
        ConversionOutcome::Rounded(Binary64Finite::from_bits(0x4340_0000_0000_0000).unwrap())
    );

    // 2^53 + 3 ties between 2^53 + 2 (odd) and 2^53 + 4 (even) -> 2^53 + 4.
    let b = Binary64Finite::parse_str("9007199254740995", ConversionPolicy::RoundNearestTiesEven)
        .unwrap();
    assert_eq!(
        b,
        ConversionOutcome::Rounded(Binary64Finite::from_bits(0x4340_0000_0000_0002).unwrap())
    );

    // Exact midpoint 2^-1075 ties between 0 (even) and 2^-1074 (odd) -> signed zero under RNE,
    // Underflow under Exact and ExactIntegralOtherwiseRound.
    let min_sub_exact = Binary64Finite::from_bits(0x0000_0000_0000_0001)
        .unwrap()
        .canonical_text(ConversionPolicy::Exact)
        .to_string();
    assert_eq!(min_sub_exact.len(), 1076);
    // Divide the exact decimal expansion of 2^-1074 by 2 in decimal to get exact 2^-1075.
    let mut half_min_sub = String::from("0.");
    let mut carry = 0u8;
    for byte in min_sub_exact.strip_prefix("0.").unwrap().bytes() {
        let cur = carry * 10 + (byte - b'0');
        half_min_sub.push(char::from(b'0' + (cur / 2)));
        carry = cur % 2;
    }
    assert_eq!(carry, 1);
    half_min_sub.push('5');
    assert_eq!(half_min_sub.len(), 1077);
    let neg_half_min_sub = format!("-{half_min_sub}");

    assert_eq!(
        Binary64Finite::parse_str(&half_min_sub, ConversionPolicy::RoundNearestTiesEven).unwrap(),
        ConversionOutcome::Rounded(Binary64Finite::POSITIVE_ZERO)
    );
    assert_eq!(
        Binary64Finite::parse_str(&neg_half_min_sub, ConversionPolicy::RoundNearestTiesEven)
            .unwrap(),
        ConversionOutcome::Rounded(Binary64Finite::NEGATIVE_ZERO)
    );
    for input in [half_min_sub.as_str(), neg_half_min_sub.as_str()] {
        for policy in [ConversionPolicy::Exact, ConversionPolicy::ExactIntegralOtherwiseRound] {
            assert_eq!(Binary64Finite::parse_str(input, policy), Err(ConversionError::Underflow));
        }
    }

    // Neighbors strictly below and above 2^-1075:
    // 2.4703282292062327e-324 < 2^-1075 < 2.4703282292062328e-324.
    let below = Binary64Finite::parse_str(
        "2.4703282292062327e-324",
        ConversionPolicy::RoundNearestTiesEven,
    )
    .unwrap();
    assert_eq!(below, ConversionOutcome::Rounded(Binary64Finite::POSITIVE_ZERO));
    let above = Binary64Finite::parse_str(
        "2.4703282292062328e-324",
        ConversionPolicy::RoundNearestTiesEven,
    )
    .unwrap();
    assert_eq!(above, ConversionOutcome::Rounded(Binary64Finite::MIN_POSITIVE_SUBNORMAL));

    // Promotion from subnormal to smallest normal: (2^52 - 0.5) * 2^-1074 -> 2^-1022.
    let promote = Binary64Finite::parse_str(
        "2.2250738585072012e-308",
        ConversionPolicy::RoundNearestTiesEven,
    )
    .unwrap();
    assert_eq!(promote.value().to_bits(), 0x0010_0000_0000_0000);

    // Sticky digit beyond 768 significant digits breaks an exact midpoint tie upward.
    let sticky_tie = format!("9007199254740993.{}1", "0".repeat(760));
    let sticky_res =
        Binary64Finite::parse_str(&sticky_tie, ConversionPolicy::RoundNearestTiesEven).unwrap();
    assert_eq!(
        sticky_res,
        ConversionOutcome::Rounded(Binary64Finite::from_bits(0x4340_0000_0000_0001).unwrap())
    );
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_008_resource_bounds_at_and_one_past_each_limit() {
    // 1. Total input byte length: MAX_LITERAL_BYTES accepted, MAX_LITERAL_BYTES + 1 refused.
    let at_bytes = format!("0.{}", "0".repeat(MAX_LITERAL_BYTES - 2));
    assert_eq!(at_bytes.len(), MAX_LITERAL_BYTES);
    assert!(DecimalLiteral::parse(&at_bytes).is_ok());

    let past_bytes = format!("0.{}", "0".repeat(MAX_LITERAL_BYTES - 1));
    assert_eq!(past_bytes.len(), MAX_LITERAL_BYTES + 1);
    assert_eq!(DecimalLiteral::parse(&past_bytes), Err(ConversionError::ResourceExhausted));

    // 2. Significant digits: MAX_SIGNIFICANT_DIGITS accepted, MAX_SIGNIFICANT_DIGITS + 1 refused.
    let at_sig = "1".repeat(MAX_SIGNIFICANT_DIGITS);
    assert!(DecimalLiteral::parse(&at_sig).is_ok());
    let past_sig = "1".repeat(MAX_SIGNIFICANT_DIGITS + 1);
    assert_eq!(DecimalLiteral::parse(&past_sig), Err(ConversionError::ResourceExhausted));

    // 3. Exponent magnitude: ±MAX_EXPONENT_ABS accepted, ±(MAX_EXPONENT_ABS + 1) refused.
    let at_pos_exp = format!("1e{MAX_EXPONENT_ABS}");
    let at_neg_exp = format!("1e-{MAX_EXPONENT_ABS}");
    assert!(DecimalLiteral::parse(&at_pos_exp).is_ok());
    assert!(DecimalLiteral::parse(&at_neg_exp).is_ok());

    let past_pos_exp = format!("1e{}", MAX_EXPONENT_ABS + 1);
    let past_neg_exp = format!("1e-{}", MAX_EXPONENT_ABS + 1);
    assert_eq!(DecimalLiteral::parse(&past_pos_exp), Err(ConversionError::ResourceExhausted));
    assert_eq!(DecimalLiteral::parse(&past_neg_exp), Err(ConversionError::ResourceExhausted));

    // 4. Amendment A3: worst-case canonical outputs fit well inside bounds.
    let worst_exact = Binary64Finite::from_bits(0x8000_0000_0000_0001)
        .unwrap()
        .canonical_text(ConversionPolicy::Exact)
        .to_string();
    assert_eq!(worst_exact.len(), 1077);
    assert!(worst_exact.len() <= MAX_LITERAL_BYTES);
    let reparsed = Binary64Finite::parse_str(&worst_exact, ConversionPolicy::Exact).unwrap();
    assert_eq!(
        reparsed,
        ConversionOutcome::Exact(Binary64Finite::from_bits(0x8000_0000_0000_0001).unwrap())
    );
}

fn next_prng(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    *state
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_009_differential_against_core_f64_parse() {
    let mut rng = 0xB044_0520_0000_0001_u64;
    let mut buf = String::with_capacity(64);
    for case in 0..4_000 {
        buf.clear();
        let neg = (next_prng(&mut rng) & 1) != 0;
        if neg {
            buf.push('-');
        }
        let digit_count = 1 + (next_prng(&mut rng) % 25) as usize;
        for d in 0..digit_count {
            let ch = (b'0' + (next_prng(&mut rng) % 10) as u8) as char;
            buf.push(ch);
            if d == 0 && (next_prng(&mut rng) & 1) != 0 && digit_count > 1 {
                buf.push('.');
            }
        }
        #[allow(clippy::cast_possible_wrap)]
        let exp = (next_prng(&mut rng) % 700) as i32 - 350;
        let _ = write!(&mut buf, "e{exp}");

        // dojo: allow float-boundary -- differential oracle against Rust core str::parse::<f64>
        let oracle: f64 = buf.parse().unwrap();
        let actual = Binary64Finite::parse_str(&buf, ConversionPolicy::RoundNearestTiesEven);
        // dojo: allow float-boundary -- inspecting oracle finiteness
        if oracle.is_finite() {
            let got = actual.unwrap_or_else(|e| panic!("case {case} ({buf}): err {e:?}")).value();
            // dojo: allow float-boundary -- comparing bit pattern against differential oracle
            assert_eq!(
                got.to_bits(),
                oracle.to_bits(),
                "case {case} ({buf}): got {:016x}, oracle {:016x}",
                got.to_bits(),
                oracle.to_bits()
            );
        } else {
            assert_eq!(actual, Err(ConversionError::Overflow), "case {case} ({buf})");
        }
    }
}

#[wasm_bindgen_test(unsupported = test)]
fn f64_tp_010_canonical_round_trip_closure_idempotence_property() {
    let mut rng = 0xB044_0520_0000_0002_u64;
    let policies = [
        ConversionPolicy::Exact,
        ConversionPolicy::RoundNearestTiesEven,
        ConversionPolicy::ExactIntegralOtherwiseRound,
    ];
    let mut samples = vec![
        0x0000_0000_0000_0000_u64,
        0x8000_0000_0000_0000,
        0x0000_0000_0000_0001,
        0x8000_0000_0000_0001,
        0x000F_FFFF_FFFF_FFFF,
        0x0010_0000_0000_0000,
        0x3FF0_0000_0000_0000,
        0xBFF0_0000_0000_0000,
        0x4340_0000_0000_0000,
        0x4480_F0CF_064D_D592,
        0x44B5_2D02_C7E1_4AF6,
        0x7FEF_FFFF_FFFF_FFFF,
        0xFFEF_FFFF_FFFF_FFFF,
    ];
    for _ in 0..500 {
        let bits = next_prng(&mut rng);
        if Binary64Finite::from_bits(bits).is_some() {
            samples.push(bits);
        }
    }
    for bits in samples {
        let val = Binary64Finite::from_bits(bits).unwrap();
        for policy in policies {
            let text = val.canonical_text(policy).to_string();
            let parsed = Binary64Finite::parse_str(&text, policy).unwrap_or_else(|e| {
                panic!("closure failed: bits={bits:016x} policy={policy:?} text={text}: {e:?}")
            });
            assert_eq!(
                parsed.value().to_bits(),
                bits,
                "round-trip failed: bits={bits:016x} policy={policy:?} text={text}"
            );
            if policy == ConversionPolicy::Exact {
                assert!(parsed.is_exact(), "Exact canonical text must parse as Exact: {text}");
            }
            let reformatted = parsed.value().canonical_text(policy).to_string();
            assert_eq!(reformatted, text, "idempotence failed: bits={bits:016x} policy={policy:?}");
        }
    }
}

use alloy::primitives::U256;
use minimal_evm_wallet::util::amount::{AmountError, format_units_trimmed, parse_units_exact};

#[test]
fn parses_zero_and_leading_zeroes() {
    assert_eq!(parse_units_exact("0", 18), Ok(U256::ZERO));
    assert_eq!(parse_units_exact("0001.20", 2), Ok(U256::from(120_u64)));
}

#[test]
fn parses_small_and_eighteen_decimal_amounts() {
    assert_eq!(parse_units_exact("0.000001", 6), Ok(U256::from(1_u64)));
    assert_eq!(
        parse_units_exact("1.000000000000000001", 18),
        Ok(U256::from(1_000_000_000_000_000_001_u64))
    );
}

#[test]
fn rejects_excess_precision_and_invalid_characters() {
    assert!(matches!(
        parse_units_exact("0.001", 2),
        Err(AmountError::TooManyDecimalPlaces { .. })
    ));
    for invalid in ["", " 1", "1 ", ".1", "1.", "1.2.3", "-1", "1e3", "abc"] {
        assert!(
            parse_units_exact(invalid, 18).is_err(),
            "accepted {invalid:?}"
        );
    }
}

#[test]
fn detects_values_larger_than_u256() {
    let too_large = format!("1{}", "0".repeat(78));
    assert_eq!(parse_units_exact(&too_large, 0), Err(AmountError::Overflow));
}

#[test]
fn formats_and_trims_without_floating_point() {
    assert_eq!(format_units_trimmed(U256::ZERO, 18, 6), "0");
    assert_eq!(format_units_trimmed(U256::from(1_u64), 6, 6), "0.000001");
    assert_eq!(
        format_units_trimmed(U256::from(1_234_567_u64), 6, 4),
        "1.2345"
    );
    assert_eq!(format_units_trimmed(U256::from(123_u64), 0, 4), "123");
}

#[test]
fn formats_the_largest_u256() {
    assert_eq!(format_units_trimmed(U256::MAX, 0, 0), U256::MAX.to_string());
}

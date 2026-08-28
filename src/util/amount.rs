use alloy::primitives::U256;
use thiserror::Error;

pub fn parse_units_exact(input: &str, decimals: u8) -> Result<U256, AmountError> {
    if input.is_empty() {
        return Err(AmountError::Empty);
    }
    if input.trim() != input {
        return Err(AmountError::InvalidCharacter);
    }
    let (whole, fraction) = match input.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (input, ""),
    };
    if whole.is_empty()
        || (input.contains('.') && fraction.is_empty())
        || input.matches('.').count() > 1
    {
        return Err(AmountError::InvalidCharacter);
    }
    if !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(AmountError::InvalidCharacter);
    }
    if fraction.len() > usize::from(decimals) {
        return Err(AmountError::TooManyDecimalPlaces {
            allowed: decimals,
            actual: fraction.len(),
        });
    }

    let digits = format!("{whole}{fraction:0<width$}", width = usize::from(decimals));
    U256::from_str_radix(&digits, 10).map_err(|_| AmountError::Overflow)
}

pub fn format_units_trimmed(value: U256, decimals: u8, max_display_decimals: usize) -> String {
    let digits = value.to_string();
    if decimals == 0 {
        return digits;
    }
    let decimals = usize::from(decimals);
    let padded = if digits.len() <= decimals {
        format!("{:0>width$}", digits, width = decimals + 1)
    } else {
        digits
    };
    let split = padded.len() - decimals;
    let whole = &padded[..split];
    let shown = decimals.min(max_display_decimals);
    let fraction = padded[split..split + shown].trim_end_matches('0');
    if fraction.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{fraction}")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum AmountError {
    #[error("amount is empty")]
    Empty,
    #[error("amount contains an invalid character")]
    InvalidCharacter,
    #[error("amount has {actual} decimal places; at most {allowed} are allowed")]
    TooManyDecimalPlaces { allowed: u8, actual: usize },
    #[error("amount exceeds U256")]
    Overflow,
}

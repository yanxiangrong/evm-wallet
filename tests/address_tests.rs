use alloy::primitives::Address;
use minimal_evm_wallet::model::account::{AddressError, parse_public_address};

#[test]
fn parses_a_valid_evm_address() {
    let input = "0x1234567890abcdef1234567890abcdef12345678";
    assert_eq!(
        parse_public_address(input).expect("valid address"),
        input.parse::<Address>().expect("fixture address")
    );
}

#[test]
fn rejects_invalid_and_zero_addresses() {
    for invalid in [
        "",
        "1234567890abcdef1234567890abcdef12345678",
        "0x1234",
        "0x1234567890abcdef1234567890abcdef1234567g",
    ] {
        assert_eq!(
            parse_public_address(invalid),
            Err(AddressError::InvalidFormat)
        );
    }
    assert_eq!(
        parse_public_address("0x0000000000000000000000000000000000000000"),
        Err(AddressError::ZeroAddress)
    );
}

use std::str::FromStr;

use alloy::primitives::Address;
use thiserror::Error;

pub fn parse_public_address(input: &str) -> Result<Address, AddressError> {
    if input.len() != 42 || !input.starts_with("0x") {
        return Err(AddressError::InvalidFormat);
    }
    let address = Address::from_str(input).map_err(|_| AddressError::InvalidFormat)?;
    if address == Address::ZERO {
        return Err(AddressError::ZeroAddress);
    }
    Ok(address)
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum AddressError {
    #[error("address must be 0x followed by 40 hexadecimal characters")]
    InvalidFormat,
    #[error("zero address is not allowed")]
    ZeroAddress,
}

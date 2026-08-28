use alloy::primitives::{Address, B256};
use thiserror::Error;
use url::Url;

use crate::model::chain::ChainConfig;

pub fn explorer_tx_url(chain: &ChainConfig, hash: B256) -> Result<Url, ExplorerUrlError> {
    explorer_resource_url(chain, "tx", &format!("{hash:#x}"))
}

pub fn explorer_address_url(
    chain: &ChainConfig,
    address: Address,
) -> Result<Url, ExplorerUrlError> {
    explorer_resource_url(chain, "address", &format!("{address:#x}"))
}

pub fn validate_explorer_base_url(value: &str) -> Result<(), ExplorerUrlError> {
    let url = Url::parse(value).map_err(ExplorerUrlError::InvalidBaseUrl)?;
    if !matches!(url.scheme(), "http" | "https") || url.cannot_be_a_base() {
        return Err(ExplorerUrlError::UnsupportedBaseUrl);
    }
    Ok(())
}

fn explorer_resource_url(
    chain: &ChainConfig,
    resource: &str,
    identifier: &str,
) -> Result<Url, ExplorerUrlError> {
    validate_explorer_base_url(&chain.explorer_url)?;
    let base = format!("{}/", chain.explorer_url.trim_end_matches('/'));
    let mut url = Url::parse(&base).map_err(ExplorerUrlError::InvalidBaseUrl)?;
    url.path_segments_mut()
        .map_err(|()| ExplorerUrlError::UnsupportedBaseUrl)?
        .extend([resource, identifier]);
    Ok(url)
}

#[derive(Debug, Error)]
pub enum ExplorerUrlError {
    #[error("invalid explorer URL: {0}")]
    InvalidBaseUrl(url::ParseError),
    #[error("explorer URL must be an HTTP(S) base URL")]
    UnsupportedBaseUrl,
}

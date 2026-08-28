use alloy::primitives::{Address, B256};
use minimal_evm_wallet::{
    model::chain::ChainConfig,
    util::explorer::{explorer_address_url, explorer_tx_url},
};

#[test]
fn constructs_transaction_url_without_double_slashes() {
    let mut chain = ChainConfig::ethereum();
    chain.explorer_url.push('/');
    let hash = B256::repeat_byte(0xab);
    assert_eq!(
        explorer_tx_url(&chain, hash).expect("valid URL").as_str(),
        format!("https://etherscan.io/tx/{hash:#x}")
    );
}

#[test]
fn constructs_address_url() {
    let chain = ChainConfig::bnb_smart_chain();
    let address = Address::repeat_byte(0x12);
    assert_eq!(
        explorer_address_url(&chain, address)
            .expect("valid URL")
            .as_str(),
        format!("https://bscscan.com/address/{address:#x}")
    );
}

#[test]
fn rejects_non_http_explorer_urls() {
    let mut chain = ChainConfig::ethereum();
    chain.explorer_url = "file:///tmp/explorer".into();
    assert!(explorer_tx_url(&chain, B256::ZERO).is_err());
}

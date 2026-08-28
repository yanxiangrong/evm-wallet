use alloy::primitives::Address;
use minimal_evm_wallet::{
    model::{chain::ChainConfig, network::RpcStatus},
    worker::fetch_network_snapshot,
};

#[test]
#[ignore = "requires EVM_WALLET_TEST_RPC_URL and live network access"]
fn reads_chain_id_and_balance_from_live_ethereum_rpc() {
    let rpc_url = std::env::var("EVM_WALLET_TEST_RPC_URL")
        .expect("set EVM_WALLET_TEST_RPC_URL to an Ethereum chain 1 endpoint");
    let mut chain = ChainConfig::ethereum();
    chain.rpc_url = rpc_url;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime");
    let snapshot = runtime.block_on(fetch_network_snapshot(&chain, Address::repeat_byte(0x12)));

    assert_eq!(snapshot.status, RpcStatus::Connected);
    assert_eq!(snapshot.actual_chain_id, Some(1));
    assert!(snapshot.native_balance.is_some());
    assert!(snapshot.latency_ms.is_some());
}

#[test]
#[ignore = "requires EVM_WALLET_TEST_MISMATCH_RPC_URL and live network access"]
fn rejects_a_live_rpc_with_the_wrong_chain_id() {
    let rpc_url = std::env::var("EVM_WALLET_TEST_MISMATCH_RPC_URL")
        .expect("set EVM_WALLET_TEST_MISMATCH_RPC_URL to a non-Ethereum endpoint");
    let mut chain = ChainConfig::ethereum();
    chain.rpc_url = rpc_url;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime");
    let snapshot = runtime.block_on(fetch_network_snapshot(&chain, Address::repeat_byte(0x12)));

    assert_eq!(
        snapshot.status,
        RpcStatus::ChainIdMismatch {
            expected: 1,
            actual: 56,
        }
    );
    assert_eq!(snapshot.native_balance, None);
}

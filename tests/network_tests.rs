use minimal_evm_wallet::model::network::{ChainMismatch, chain_ids_match};

#[test]
fn matching_chain_ids_are_accepted() {
    assert_eq!(chain_ids_match(1, 1), Ok(()));
    assert_eq!(chain_ids_match(56, 56), Ok(()));
}

#[test]
fn mismatched_chain_ids_are_rejected_with_both_values() {
    assert_eq!(
        chain_ids_match(1, 56),
        Err(ChainMismatch {
            expected: 1,
            actual: 56,
        })
    );
}

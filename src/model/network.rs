use alloy::primitives::U256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RpcStatus {
    Idle,
    Loading,
    Connected,
    NotConfigured,
    ChainIdMismatch { expected: u64, actual: u64 },
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkSnapshot {
    pub status: RpcStatus,
    pub actual_chain_id: Option<u64>,
    pub latency_ms: Option<u128>,
    pub native_balance: Option<U256>,
    pub message: Option<String>,
}

impl Default for NetworkSnapshot {
    fn default() -> Self {
        Self {
            status: RpcStatus::Idle,
            actual_chain_id: None,
            latency_ms: None,
            native_balance: None,
            message: None,
        }
    }
}

pub fn chain_ids_match(expected: u64, actual: u64) -> Result<(), ChainMismatch> {
    if expected == actual {
        Ok(())
    } else {
        Err(ChainMismatch { expected, actual })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainMismatch {
    pub expected: u64,
    pub actual: u64,
}

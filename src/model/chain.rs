use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChainConfig {
    pub chain_id: u64,
    pub name: String,
    pub short_name: String,
    pub native_currency: NativeCurrency,
    pub rpc_url: String,
    pub explorer_url: String,
    #[serde(default)]
    pub history: HistoryConfig,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeCurrency {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case")]
pub enum HistoryConfig {
    #[default]
    None,
    EtherscanV2 {
        api_url: String,
    },
}

impl ChainConfig {
    pub fn ethereum() -> Self {
        Self {
            chain_id: 1,
            name: "Ethereum".into(),
            short_name: "ETH".into(),
            native_currency: NativeCurrency {
                name: "Ether".into(),
                symbol: "ETH".into(),
                decimals: 18,
            },
            rpc_url: String::new(),
            explorer_url: "https://etherscan.io".into(),
            history: HistoryConfig::None,
            enabled: true,
        }
    }

    pub fn bnb_smart_chain() -> Self {
        Self {
            chain_id: 56,
            name: "BNB Smart Chain".into(),
            short_name: "BSC".into(),
            native_currency: NativeCurrency {
                name: "BNB".into(),
                symbol: "BNB".into(),
                decimals: 18,
            },
            rpc_url: String::new(),
            explorer_url: "https://bscscan.com".into(),
            history: HistoryConfig::None,
            enabled: true,
        }
    }
}

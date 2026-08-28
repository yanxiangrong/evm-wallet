use std::{fs, io::Write, path::Path};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::model::chain::ChainConfig;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub current_chain_id: u64,
    pub chains: Vec<ChainConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            current_chain_id: 1,
            chains: vec![ChainConfig::ethereum(), ChainConfig::bnb_smart_chain()],
        }
    }
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let contents = fs::read_to_string(path).map_err(ConfigError::Read)?;
        let config: Self = toml::from_str(&contents).map_err(ConfigError::Parse)?;
        config.validate()?;
        Ok(config)
    }

    pub fn load_or_default(path: &Path) -> Result<Self, ConfigError> {
        match Self::load(path) {
            Ok(config) => Ok(config),
            Err(ConfigError::Read(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(Self::default())
            }
            Err(error) => Err(error),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        self.validate()?;
        let contents = toml::to_string_pretty(self).map_err(ConfigError::Serialize)?;
        let parent = path.parent().ok_or(ConfigError::InvalidPath)?;
        fs::create_dir_all(parent).map_err(ConfigError::Write)?;
        let mut temporary = tempfile_path(path);
        let mut suffix = 0_u32;
        while temporary.exists() {
            suffix += 1;
            temporary = path.with_extension(format!("toml.tmp.{suffix}"));
        }

        let result = (|| {
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary).map_err(ConfigError::Write)?;
            file.write_all(contents.as_bytes())
                .map_err(ConfigError::Write)?;
            file.sync_all().map_err(ConfigError::Write)?;
            drop(file);
            fs::rename(&temporary, path).map_err(ConfigError::Write)
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.chains.is_empty() {
            return Err(ConfigError::NoChains);
        }
        if !self
            .chains
            .iter()
            .any(|chain| chain.chain_id == self.current_chain_id && chain.enabled)
        {
            return Err(ConfigError::CurrentChainUnavailable(self.current_chain_id));
        }
        for (index, chain) in self.chains.iter().enumerate() {
            if self.chains[..index]
                .iter()
                .any(|other| other.chain_id == chain.chain_id)
            {
                return Err(ConfigError::DuplicateChainId(chain.chain_id));
            }
            if chain.native_currency.decimals > 77 {
                return Err(ConfigError::InvalidDecimals {
                    chain_id: chain.chain_id,
                    decimals: chain.native_currency.decimals,
                });
            }
            crate::util::explorer::validate_explorer_base_url(&chain.explorer_url)?;
        }
        Ok(())
    }
}

fn tempfile_path(path: &Path) -> std::path::PathBuf {
    path.with_extension("toml.tmp")
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("application data directory is unavailable")]
    DataDirectoryUnavailable,
    #[error("configuration path has no parent directory")]
    InvalidPath,
    #[error("could not read configuration: {0}")]
    Read(std::io::Error),
    #[error("could not write configuration: {0}")]
    Write(std::io::Error),
    #[error("could not parse configuration: {0}")]
    Parse(toml::de::Error),
    #[error("could not serialize configuration: {0}")]
    Serialize(toml::ser::Error),
    #[error("configuration must contain at least one chain")]
    NoChains,
    #[error("current chain {0} is missing or disabled")]
    CurrentChainUnavailable(u64),
    #[error("chain ID {0} occurs more than once")]
    DuplicateChainId(u64),
    #[error("chain {chain_id} has unsupported native currency decimals: {decimals}")]
    InvalidDecimals { chain_id: u64, decimals: u8 },
    #[error(transparent)]
    Explorer(#[from] crate::util::explorer::ExplorerUrlError),
}

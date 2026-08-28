use std::path::PathBuf;

use directories::ProjectDirs;

use super::config::ConfigError;

pub fn app_data_dir() -> Result<PathBuf, ConfigError> {
    ProjectDirs::from("io", "minimal-evm-wallet", "Minimal EVM Wallet")
        .map(|dirs| dirs.data_local_dir().to_path_buf())
        .ok_or(ConfigError::DataDirectoryUnavailable)
}

pub fn default_config_path() -> Result<PathBuf, ConfigError> {
    Ok(app_data_dir()?.join("config.toml"))
}

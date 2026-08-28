use minimal_evm_wallet::{
    infrastructure::config::{AppConfig, ConfigError},
    model::chain::ChainConfig,
};

#[test]
fn defaults_contain_ethereum_and_bsc_metadata() {
    let config = AppConfig::default();
    assert_eq!(config.current_chain_id, 1);
    assert_eq!(
        config.chains,
        vec![ChainConfig::ethereum(), ChainConfig::bnb_smart_chain()]
    );
    assert_eq!(config.chains[0].native_currency.symbol, "ETH");
    assert_eq!(config.chains[1].native_currency.symbol, "BNB");
    assert!(config.chains.iter().all(|chain| chain.rpc_url.is_empty()));
}

#[test]
fn config_round_trips_through_disk() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("nested/config.toml");
    let expected = AppConfig::default();
    expected.save(&path).expect("save valid config");
    assert_eq!(AppConfig::load(&path).expect("load saved config"), expected);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("config metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
}

#[test]
fn missing_config_uses_defaults_but_invalid_config_does_not() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let missing = directory.path().join("missing.toml");
    assert_eq!(
        AppConfig::load_or_default(&missing).expect("defaults"),
        AppConfig::default()
    );

    let invalid = directory.path().join("invalid.toml");
    std::fs::write(&invalid, "not valid = [").expect("write invalid fixture");
    assert!(matches!(
        AppConfig::load_or_default(&invalid),
        Err(ConfigError::Parse(_))
    ));
}

#[test]
fn duplicate_chain_ids_are_rejected() {
    let mut config = AppConfig::default();
    config.chains.push(ChainConfig::ethereum());
    assert!(matches!(
        config.validate(),
        Err(ConfigError::DuplicateChainId(1))
    ));
}

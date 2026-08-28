use minimal_evm_wallet::util::redact::redact_url;

#[test]
fn redacts_credentials_path_tokens_and_query_values() {
    let redacted = redact_url("https://user:pass@provider.example/v3/SECRETKEY?api_key=ALSOSECRET");
    assert!(!redacted.contains("user"));
    assert!(!redacted.contains("pass"));
    assert!(!redacted.contains("SECRETKEY"));
    assert!(!redacted.contains("ALSOSECRET"));
    assert!(redacted.contains("provider.example"));
    assert!(redacted.contains("REDACTED"));
}

#[test]
fn invalid_urls_are_not_echoed() {
    assert_eq!(redact_url("my-secret-is-not-a-url"), "[INVALID URL]");
}

#[test]
fn redacts_a_single_sensitive_path_segment() {
    let redacted = redact_url("https://provider.example/SECRETKEY");
    assert!(!redacted.contains("SECRETKEY"));
    assert!(redacted.contains("REDACTED"));
}

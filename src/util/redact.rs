use url::Url;

pub fn redact_url(input: &str) -> String {
    let Ok(mut url) = Url::parse(input) else {
        return "[INVALID URL]".into();
    };
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_query(url.query().map(|_| "[REDACTED]"));

    if url.path() != "/" && !url.path().is_empty() {
        url.set_path("/[REDACTED]");
    }
    url.to_string()
}

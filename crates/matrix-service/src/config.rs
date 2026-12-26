use anyhow::{Result, ensure};
use matrix_sdk::ruma::ServerName;
use url::Url;

pub(crate) fn explicit(input: &str) -> Result<Url> {
    ensure!(
        input.starts_with("https://")
            && !input.contains(['@', '\\', '?', '#'])
            && !input.chars().any(char::is_whitespace),
        "Use an HTTPS base URL without credentials, query or fragment."
    );
    let url = Url::parse(input)?;
    ensure!(
        url.host_str().is_some() && !input.starts_with("https:///"),
        "Missing server host."
    );
    Ok(url)
}

pub(crate) fn validate(input: &str) -> Result<()> {
    if input.contains("://") {
        explicit(input)?;
    } else {
        ServerName::parse(input)
            .map_err(|_| anyhow::anyhow!("Enter a Matrix server name or HTTPS base URL."))?;
    }
    Ok(())
}

#[test]
fn server_inputs() {
    for good in [
        "matrix.org",
        "host.test:8448",
        "https://example.org/matrix/",
    ] {
        validate(good).unwrap();
    }
    for bad in [
        "",
        "http://host",
        "https://",
        "https://user@host",
        "https://host?q",
        "https://host#x",
        "host/path",
        "@me:host",
        "https:///host",
        "a b",
    ] {
        assert!(validate(bad).is_err(), "{bad}");
    }
}

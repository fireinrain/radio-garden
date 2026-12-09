//! Proxy resolution shared by the API client and the audio stream downloader.
//!
//! The effective proxy is resolved from, in order of precedence:
//!
//! 1. an explicit `--proxy` URL,
//! 2. the `--no-proxy` flag (connect directly),
//! 3. a proxy URL stored in the user config,
//! 4. the standard `https_proxy` / `http_proxy` / `all_proxy` env vars,
//! 5. the system proxy (auto-detected by reqwest on macOS/Windows/Linux).

use anyhow::Result;
use radio_garden_api::Proxy;

/// Resolve the effective proxy from CLI flags, config and environment.
pub fn resolve(
    cli_proxy: Option<&str>,
    cli_no_proxy: bool,
    config_proxy: Option<&str>,
) -> Proxy {
    if cli_no_proxy {
        return Proxy::Direct;
    }
    if let Some(url) = cli_proxy {
        return Proxy::Url(url.to_string());
    }
    if let Some(url) = config_proxy {
        return Proxy::Url(url.to_string());
    }
    if let Some(url) = env_proxy() {
        return Proxy::Url(url);
    }
    Proxy::System
}

/// Look for a proxy in the standard environment variables.
fn env_proxy() -> Option<String> {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        if let Ok(v) = std::env::var(key)
            && !v.trim().is_empty()
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// Build a reqwest client that honours the given proxy configuration.
///
/// This is used for downloading audio streams. Radio streams routinely answer
/// with a `302` whose `Location` points at the actual CDN node, so redirects
/// must be followed here (unlike the API's stream-URL resolver, which captures
/// the `Location` header on purpose).
pub fn build_stream_client(proxy: &Proxy) -> Result<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::limited(10));

    match proxy {
        Proxy::System => {}
        Proxy::Direct => builder = builder.no_proxy(),
        Proxy::Url(url) => {
            builder = builder.proxy(reqwest::Proxy::all(url)?);
        }
    }

    Ok(builder.build()?)
}

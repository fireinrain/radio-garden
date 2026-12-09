//! Typed HTTP client for the radio.garden API.
//!
//! Covers every endpoint described by the OpenAPI specification:
//!
//! * `GET /api/ara/content/places`
//! * `GET /api/ara/content/page/{placeId}`
//! * `GET /api/ara/content/page/{placeId}/channels`
//! * `GET /api/ara/content/channel/{channelId}`
//! * `GET /api/ara/content/listen/{channelId}/channel.mp3`
//! * `GET /api/search`
//! * `GET /api/geo`

use std::time::Duration;

use reqwest::Client as ReqwestClient;
use reqwest::ClientBuilder as ReqwestClientBuilder;
use reqwest::Proxy as ReqwestProxy;
use reqwest::header::{ACCEPT, HeaderValue, ORIGIN, REFERER, USER_AGENT};
use reqwest::redirect::Policy;
use serde::de::DeserializeOwned;
use url::Url;

use crate::error::{Error, Result};
use crate::models::{Channel, Envelope, Geolocation, PlaceList, PlacePage, SearchResults};

/// Base URL for every radio.garden endpoint.
pub const BASE_URL: &str = "https://radio.garden";

/// A realistic browser User-Agent helps keep Cloudflare from blocking us.
const USER_AGENT_VALUE: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
     AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";

/// How outgoing requests should be proxied.
#[derive(Clone, Debug, Default)]
pub enum Proxy {
    /// Auto-detect and use the system proxy.
    #[default]
    System,
    /// Connect directly, bypassing any proxy.
    Direct,
    /// Use an explicit proxy URL (`http://`, `https://` or `socks5://`).
    Url(String),
}

/// A handle to the radio.garden API.
#[derive(Clone)]
pub struct Client {
    base: Url,
    http: ReqwestClient,
    /// Used only to resolve the stream URL without following the (infinite)
    /// media redirect and downloading audio bytes.
    stream_http: ReqwestClient,
}

impl Client {
    /// Build a client pointing at the public radio.garden API.
    pub fn new() -> Result<Self> {
        Self::with_base_url(BASE_URL)
    }

    /// Build a client against a custom base URL (useful for tests).
    pub fn with_base_url(base_url: &str) -> Result<Self> {
        Self::with_proxy(base_url, Proxy::default())
    }

    /// Build a client pointing at the public API, routing through `proxy`.
    pub fn new_with_proxy(proxy: Proxy) -> Result<Self> {
        Self::with_proxy(BASE_URL, proxy)
    }

    /// Build a client against `base_url`, routing requests through `proxy`.
    pub fn with_proxy(base_url: &str, proxy: Proxy) -> Result<Self> {
        let base = Url::parse(base_url).map_err(Error::Url)?;

        let http = build_client(&proxy, Duration::from_secs(30), true)?;
        let stream_http = build_client(&proxy, Duration::from_secs(20), false)?;

        Ok(Self {
            base,
            http,
            stream_http,
        })
    }

    fn headers() -> [(&'static str, &'static str); 4] {
        [
            (USER_AGENT.as_str(), USER_AGENT_VALUE),
            (ACCEPT.as_str(), "application/json, text/plain, */*"),
            (REFERER.as_str(), "https://radio.garden/"),
            (ORIGIN.as_str(), "https://radio.garden"),
        ]
    }

    fn build(&self, path: &str) -> Result<Url> {
        self.base.join(path).map_err(Error::Url)
    }

    /// Perform a GET request and decode the JSON body, translating a
    /// radio.garden `{"error": "..."}` payload into a friendly error.
    async fn get_json<T: DeserializeOwned>(&self, url: Url) -> Result<T> {
        let mut req = self.http.get(url.clone());
        for (name, value) in Self::headers() {
            req = req.header(name, HeaderValue::from_static(value));
        }

        let resp = req.send().await?;
        let status = resp.status();
        let url_str = url.to_string();

        if !status.is_success() {
            return Err(Error::Http {
                status,
                url: url_str,
            });
        }

        let text = resp.text().await?;
        let value: serde_json::Value = serde_json::from_str(&text)?;
        if let Some(err) = value.get("error").and_then(|e| e.as_str()) {
            return Err(Error::Api(err.to_string()));
        }

        serde_json::from_value(value).map_err(Error::from)
    }

    /// `GET /api/search` — search for places and stations.
    pub async fn search(&self, query: &str) -> Result<SearchResults> {
        let mut url = self.build("/api/search")?;
        url.query_pairs_mut().append_pair("q", query);
        self.get_json(url).await
    }

    /// `GET /api/ara/content/places` — places with registered stations.
    pub async fn places(&self) -> Result<PlaceList> {
        let url = self.build("/api/ara/content/places")?;
        let envelope: Envelope<PlaceList> = self.get_json(url).await?;
        Ok(envelope.data)
    }

    /// `GET /api/ara/content/channel/{id}` — station details.
    pub async fn channel(&self, id: &str) -> Result<Channel> {
        let url = self.build(&format!("/api/ara/content/channel/{id}"))?;
        let envelope: Envelope<Channel> = self.get_json(url).await?;
        Ok(envelope.data)
    }

    /// `GET /api/ara/content/page/{id}` — place details (grouped lists).
    pub async fn place(&self, id: &str) -> Result<PlacePage> {
        let url = self.build(&format!("/api/ara/content/page/{id}"))?;
        let envelope: Envelope<PlacePage> = self.get_json(url).await?;
        Ok(envelope.data)
    }

    /// `GET /api/ara/content/page/{id}/channels` — every station in a place.
    pub async fn place_channels(&self, id: &str) -> Result<PlacePage> {
        let url = self.build(&format!("/api/ara/content/page/{id}/channels"))?;
        let envelope: Envelope<PlacePage> = self.get_json(url).await?;
        Ok(envelope.data)
    }

    /// `GET /api/ara/content/listen/{id}/channel.mp3` — resolve the real audio
    /// stream URL.
    ///
    /// The endpoint answers with a `302` whose `Location` header points at the
    /// actual stream; we capture that header without following it (following
    /// would download audio forever).
    pub async fn stream_url(&self, id: &str) -> Result<String> {
        let url = self.build(&format!("/api/ara/content/listen/{id}/channel.mp3"))?;

        let mut req = self.stream_http.get(url.clone());
        for (name, value) in Self::headers() {
            req = req.header(name, HeaderValue::from_static(value));
        }

        let resp = req.send().await?;
        if !resp.status().is_success() && !resp.status().is_redirection() {
            return Err(Error::Http {
                status: resp.status(),
                url: url.to_string(),
            });
        }

        let location = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .ok_or(Error::NoStreamLocation)?
            .to_str()
            .map_err(|_| Error::InvalidLocation)?;

        let resolved = self.base.join(location).map_err(Error::Url)?;
        Ok(resolved.to_string())
    }

    /// `GET /api/geo` — geolocate the client by IP.
    pub async fn geo(&self) -> Result<Geolocation> {
        let url = self.build("/api/geo")?;
        self.get_json(url).await
    }
}

/// Build a reqwest client applying the given proxy configuration.
fn build_client(proxy: &Proxy, timeout: Duration, follow_redirects: bool) -> Result<ReqwestClient> {
    let mut builder = ReqwestClientBuilder::new()
        .connect_timeout(Duration::from_secs(15))
        .timeout(timeout)
        .gzip(true)
        .brotli(true)
        .deflate(true);

    if !follow_redirects {
        builder = builder.redirect(Policy::none());
    }

    match proxy {
        Proxy::System => {}
        Proxy::Direct => builder = builder.no_proxy(),
        Proxy::Url(url) => {
            builder = builder.proxy(ReqwestProxy::all(url)?);
        }
    }

    builder.build().map_err(Error::from)
}

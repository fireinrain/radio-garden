//! Error and result types for the radio.garden API client.

use reqwest::StatusCode;

/// Errors produced while talking to radio.garden.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("network request failed: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("could not parse response JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("could not build URL: {0}")]
    Url(#[from] url::ParseError),

    #[error("invalid redirect location header")]
    InvalidLocation,

    #[error("radio.garden returned HTTP {status} for {url}")]
    Http { status: StatusCode, url: String },

    #[error("the stream endpoint returned no redirect location")]
    NoStreamLocation,

    #[error("radio.garden error: {0}")]
    Api(String),
}

/// Convenience alias for results produced by this crate.
pub type Result<T> = std::result::Result<T, Error>;

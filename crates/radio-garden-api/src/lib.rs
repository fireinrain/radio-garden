//! # radio-garden-api
//!
//! A typed, asynchronous client for the (unofficial) [radio.garden](https://radio.garden/)
//! API, modelled after the OpenAPI 3.0.2 specification provided for this project.
//!
//! The client covers every endpoint described by the specification:
//!
//! * `GET /api/ara/content/places` — places with registered stations
//! * `GET /api/ara/content/page/{placeId}` — place details
//! * `GET /api/ara/content/page/{placeId}/channels` — all stations in a place
//! * `GET /api/ara/content/channel/{channelId}` — station details
//! * `GET /api/ara/content/listen/{channelId}/channel.mp3` — live stream URL
//! * `GET /api/search?q=...` — search for places and stations
//! * `GET /api/geo` — client geolocation
//!
//! # Example
//!
//! ```no_run
//! use radio_garden_api::Client;
//!
//! # async fn demo() -> radio_garden_api::Result<()> {
//! let client = Client::new()?;
//! let results = client.search("kutx").await?;
//! for hit in results.hits.hits {
//!     println!("{}", hit.title());
//! }
//! # Ok(())
//! # }
//! ```

pub mod client;
pub mod error;
pub mod models;

pub use client::{Client, Proxy};
pub use error::{Error, Result};

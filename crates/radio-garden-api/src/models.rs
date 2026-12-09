//! Serde data models for the radio.garden API.
//!
//! These types mirror the (unofficial) OpenAPI 3.0.2 specification while also
//! remaining compatible with the real, live API. Every field is optional so
//! that both the spec-shaped and the live-shaped payloads deserialize cleanly;
//! unknown fields are silently ignored.

use serde::Deserialize;

// ---------------------------------------------------------------------------
// Versioned envelope
// ---------------------------------------------------------------------------

/// The `Versioned` schema shared by most `/ara/content/*` responses.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Versioned {
    #[serde(rename = "apiVersion")]
    pub api_version: Option<i64>,
    pub version: Option<String>,
}

/// Generic envelope returned by `/api/ara/content/*` endpoints.
#[derive(Debug, Clone, Deserialize)]
pub struct Envelope<T> {
    #[serde(rename = "apiVersion")]
    pub api_version: Option<i64>,
    pub version: Option<String>,
    pub data: T,
}

// ---------------------------------------------------------------------------
// Places
// ---------------------------------------------------------------------------

/// The `Place` schema (a city/region with registered stations).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Place {
    pub id: Option<String>,
    /// `[longitude, latitude]`.
    #[serde(default)]
    pub geo: Vec<f64>,
    pub url: Option<String>,
    pub size: Option<i64>,
    pub boost: Option<bool>,
    pub title: Option<String>,
    pub country: Option<String>,
}

/// The `data` payload of `GET /api/ara/content/places`.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct PlaceList {
    #[serde(default)]
    pub list: Vec<Place>,
    pub version: Option<String>,
}

/// The `PlaceRef` schema: a lightweight reference to a place.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct PlaceRef {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub url: Option<String>,
    /// In the live API this is a place id, not a map image.
    pub map: Option<String>,
    pub count: Option<i64>,
    #[serde(rename = "utcOffset")]
    pub utc_offset: Option<i64>,
}

/// The `CountryRef` schema: a reference to a country.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct CountryRef {
    pub title: Option<String>,
    pub url: Option<String>,
    /// `[longitude, latitude]`.
    #[serde(default)]
    pub map: Vec<f64>,
}

// ---------------------------------------------------------------------------
// Content blocks (the `oneOf` list items inside a place page)
// ---------------------------------------------------------------------------

/// A single list block inside a place page.
///
/// The spec models these as several `oneOf` alternatives
/// (`SelectedStations`, `LocalPopularStations`, `LocalPickStations`,
/// `CountryPopularStations`, `NearbyPlaces`, `Cities`). They all share the same
/// general shape, so we collapse them into one flexible struct and keep the
/// distinguishing fields (title, items, accessories, action page) optional.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct ContentBlock {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(rename = "itemsType")]
    pub items_type: Option<String>,
    #[serde(default)]
    pub items: Vec<ContentItem>,
    #[serde(rename = "rightAccessory")]
    pub right_accessory: Option<String>,
    #[serde(rename = "actionPage")]
    pub action_page: Option<PlaceRef>,
    #[serde(rename = "actionText")]
    pub action_text: Option<String>,
    /// "picture" blocks carry an image instead of items.
    pub image: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    /// "more" blocks carry a single page reference.
    pub page: Option<Page>,
}

/// A single item inside a [`ContentBlock`].
///
/// The live API wraps each station in `{ "page": { ... } }`, while the spec
/// describes a flatter `ChannelRef`/`MoreRef`/`RightPageRef`/`LeftPageRef`
/// shape (`title` + `href`, plus optional accessories). We accept both.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct ContentItem {
    /// Live API: the full page (channel or place) referenced by this item.
    pub page: Option<Page>,
    // Spec-flavoured fields.
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub href: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub map: Option<String>,
    #[serde(rename = "rightAccessory")]
    pub right_accessory: Option<String>,
    #[serde(rename = "rightDetail")]
    pub right_detail: Option<String>,
    #[serde(rename = "leftAccessory")]
    pub left_accessory: Option<String>,
    #[serde(rename = "leftAccessoryCount")]
    pub left_accessory_count: Option<i64>,
}

impl ContentItem {
    /// Reconcile the two possible shapes into a single [`Page`].
    pub fn as_page(&self) -> Option<Page> {
        if let Some(page) = &self.page {
            return Some(page.clone());
        }
        // Spec shape: `{ title, href }` describing a channel.
        if self.title.is_some() || self.href.is_some() {
            return Some(Page {
                title: self.title.clone(),
                subtitle: self.subtitle.clone(),
                url: self.href.clone(),
                kind: Some("channel".to_string()),
                ..Page::default()
            });
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Pages (channels and places share this shape in the live API)
// ---------------------------------------------------------------------------

/// A page object. The same shape represents both places and channels, with
/// only the relevant fields populated.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Page {
    pub url: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub map: Option<String>,
    pub count: Option<i64>,
    pub place: Option<Link>,
    pub country: Option<Link>,
    pub secure: Option<bool>,
    #[serde(rename = "preroll")]
    pub preroll: Option<bool>,
    pub stream: Option<String>,
    pub website: Option<String>,
    #[serde(default)]
    pub social: Vec<Social>,
    pub id: Option<String>,
}

/// A `{ id, title }` reference (used by `Page.place`/`Page.country` and the
/// `Channel` schema).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Link {
    pub id: Option<String>,
    pub title: Option<String>,
}

/// A social media link.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Social {
    pub url: Option<String>,
    pub platform: Option<String>,
}

impl Page {
    /// Whether this page represents a channel (station).
    pub fn is_channel(&self) -> bool {
        self.kind.as_deref() == Some("channel")
    }

    /// Whether this page represents a place.
    pub fn is_place(&self) -> bool {
        self.kind.as_deref() == Some("page")
    }

    /// Extract the stable identifier from the trailing path segment of `url`.
    ///
    /// For a channel `/listen/name/ID` -> `ID`; for a place
    /// `/visit/name/ID` or `/visit/name/ID/channels` -> `ID`.
    pub fn id(&self) -> Option<String> {
        let url = self.url.as_deref()?;
        let trimmed = url.trim_end_matches('/');
        let last = trimmed.rsplit('/').next().unwrap_or_default();
        if last == "channels" {
            trimmed
                .rsplit('/')
                .nth(1)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        } else if last.is_empty() {
            None
        } else {
            Some(last.to_owned())
        }
    }
}

// ---------------------------------------------------------------------------
// Channel detail (`/api/ara/content/channel/{id}`)
// ---------------------------------------------------------------------------

/// The `Channel` schema (full station details).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Channel {
    pub id: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    pub website: Option<String>,
    pub secure: Option<bool>,
    pub place: Option<Link>,
    pub country: Option<Link>,
    // Live API additions not present in the spec.
    pub subtitle: Option<String>,
    #[serde(rename = "preroll")]
    pub preroll: Option<bool>,
    pub stream: Option<String>,
    #[serde(default)]
    pub social: Vec<Social>,
}

// ---------------------------------------------------------------------------
// Place page (`/api/ara/content/page/{id}` and `.../channels`)
// ---------------------------------------------------------------------------

/// A place page: the `allOf` of [`PlaceRef`] and [`PlaceContent`].
#[derive(Debug, Clone, Deserialize, Default)]
pub struct PlacePage {
    // PlaceRef fields.
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub url: Option<String>,
    pub map: Option<String>,
    pub count: Option<i64>,
    #[serde(rename = "utcOffset")]
    pub utc_offset: Option<i64>,
    // PlaceContent fields.
    #[serde(default)]
    pub content: Vec<ContentBlock>,
}

impl PlacePage {
    /// Collect every channel listed across all `list` blocks.
    pub fn channels(&self) -> Vec<Page> {
        let mut out = Vec::new();
        for block in &self.content {
            if block.kind.as_deref() != Some("list")
                || block.items_type.as_deref() != Some("channel")
            {
                continue;
            }
            for item in &block.items {
                if let Some(page) = item.as_page()
                    && page.is_channel()
                {
                    out.push(page);
                }
            }
        }
        out
    }

    /// Grouped channel lists, preserving section titles (for display).
    pub fn channel_sections(&self) -> Vec<(&str, Vec<Page>)> {
        let mut out = Vec::new();
        for block in &self.content {
            if block.kind.as_deref() != Some("list")
                || block.items_type.as_deref() != Some("channel")
            {
                continue;
            }
            let title = block.title.as_deref().unwrap_or("Stations");
            let channels: Vec<Page> = block
                .items
                .iter()
                .filter_map(|i| i.as_page())
                .filter(|p| p.is_channel())
                .collect();
            if !channels.is_empty() {
                out.push((title, channels));
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Search (`/api/search`)
// ---------------------------------------------------------------------------

/// The `SearchResults` schema.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct SearchResults {
    pub query: Option<String>,
    pub took: Option<i64>,
    pub hits: SearchHits,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SearchHits {
    #[serde(default)]
    pub hits: Vec<SearchResult>,
}

/// A single search result (Elasticsearch style).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct SearchResult {
    #[serde(rename = "_id")]
    pub id: Option<String>,
    #[serde(rename = "_score")]
    pub score: Option<f64>,
    #[serde(rename = "_source")]
    pub source: SearchSource,
}

/// The `_source` payload of a search result.
///
/// The spec flattens `code`/`title`/`url` here, while the live API nests a
/// full [`Page`] under `page`. We accept both and expose helpers that
/// reconcile them.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct SearchSource {
    pub code: Option<String>,
    pub subtitle: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    pub page: Option<Page>,
}

impl SearchSource {
    /// Whether this result is a channel (station) rather than a place.
    pub fn is_channel(&self) -> bool {
        if let Some(page) = &self.page {
            return page.is_channel();
        }
        self.kind.as_deref() == Some("channel")
    }

    /// Resolved title (nested page first, then the flat spec field).
    pub fn title(&self) -> Option<String> {
        self.page
            .as_ref()
            .and_then(|p| p.title.clone())
            .or_else(|| self.title.clone())
    }

    /// Resolved subtitle.
    pub fn subtitle(&self) -> Option<String> {
        self.page
            .as_ref()
            .and_then(|p| p.subtitle.clone())
            .or_else(|| self.subtitle.clone())
    }

    /// Resolved country name.
    pub fn country(&self) -> Option<String> {
        self.page
            .as_ref()
            .and_then(|p| p.country.as_ref()?.title.clone())
    }

    /// Resolved station/place id.
    pub fn id(&self) -> Option<String> {
        if let Some(page) = &self.page {
            return page.id();
        }
        // Spec shape: id is the trailing segment of `url`.
        let url = self.url.as_deref()?;
        Some(url.trim_end_matches('/').rsplit('/').next()?.to_owned())
    }
}

// ---------------------------------------------------------------------------
// Geolocation (`/api/geo`)
// ---------------------------------------------------------------------------

/// The `Geolocation` schema.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Geolocation {
    pub ip: Option<String>,
    pub country_code: Option<String>,
    pub country_name: Option<String>,
    pub region_code: Option<String>,
    pub region_name: Option<String>,
    pub city: Option<String>,
    pub zip_code: Option<String>,
    pub time_zone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub metro_code: Option<i64>,
}

//! Pretty terminal rendering for search results, stations and places.

use colored::Colorize;
use comfy_table::{Cell, Table, presets::UTF8_FULL};

use crate::favorites::Favorite;
use crate::i18n::Texts;
use radio_garden_api::models::{Channel, PlacePage, SearchResult, SearchSource};

fn base_table(headers: &[&str]) -> Table {
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(
        headers
            .iter()
            .map(|h| Cell::new(h.bold().cyan().to_string()))
            .collect::<Vec<_>>(),
    );
    table
}

/// Human-friendly label for a search hit kind.
pub fn kind_label(source: &SearchSource, t: &Texts) -> String {
    if source.is_channel() {
        t.station.green().to_string()
    } else {
        t.place.blue().to_string()
    }
}

pub fn render_search(hits: &[SearchResult], t: &Texts) {
    if hits.is_empty() {
        println!("{}", t.no_results.yellow());
        return;
    }

    let mut table = base_table(&[t.col_type, t.col_title, t.col_details, t.col_id]);
    for hit in hits {
        let src = &hit.source;
        let details = if src.is_channel() {
            src.country().unwrap_or_default()
        } else {
            let subtitle = src.subtitle().unwrap_or_default();
            let count = src
                .page
                .as_ref()
                .and_then(|p| p.count)
                .map(|c| crate::tf!(t.stations_suffix, c))
                .unwrap_or_default();
            format!("{subtitle} {count}").trim().to_string()
        };
        table.add_row(vec![
            Cell::new(kind_label(src, t)),
            Cell::new(
                src.title()
                    .unwrap_or_else(|| t.untitled.to_string())
                    .bold(),
            ),
            Cell::new(details),
            Cell::new(src.id().unwrap_or_default().dimmed()),
        ]);
    }
    println!("{table}");
}

pub fn render_channel(ch: &Channel, t: &Texts) {
    let title = ch
        .title
        .clone()
        .unwrap_or_else(|| t.untitled_station.to_string());
    println!("{}", title.bold().underline());
    if let Some(subtitle) = &ch.subtitle
        && !subtitle.is_empty()
    {
        println!("  {}", subtitle.dimmed());
    }

    if let Some(country) = &ch.country
        && let Some(name) = &country.title
    {
        println!("  {} {}", t.label_country.cyan(), name);
    }
    if let Some(place) = &ch.place
        && let Some(name) = &place.title
    {
        println!("  {} {}", t.label_place.cyan(), name);
    }
    if let Some(website) = &ch.website
        && !website.is_empty()
    {
        println!("  {} {}", t.label_website.cyan(), website);
    }
    if let Some(id) = &ch.id {
        println!("  {} {}", t.label_id.cyan(), id.dimmed());
    }
    for s in &ch.social {
        if let (Some(platform), Some(url)) = (&s.platform, &s.url) {
            println!("  {} {}: {}", t.label_link.cyan(), platform, url);
        }
    }
}

pub fn render_place(page: &PlacePage, t: &Texts) {
    let title = page.title.clone().unwrap_or_else(|| t.place.to_string());
    println!("{}", title.bold().underline());
    if let Some(subtitle) = &page.subtitle
        && !subtitle.is_empty()
    {
        println!("  {}", subtitle.dimmed());
    }
    if let Some(count) = page.count {
        println!("  {} {}", t.label_stations.cyan(), count);
    }
    println!();

    let sections = page.channel_sections();
    if sections.is_empty() {
        println!("{}", t.no_stations_place.yellow());
        return;
    }

    for (section_title, channels) in sections {
        println!("{}", section_title.bold().magenta());
        let mut table = base_table(&[t.col_title, t.col_details, t.col_id]);
        for ch in &channels {
            let details = ch
                .country
                .as_ref()
                .and_then(|c| c.title.clone())
                .unwrap_or_default();
            table.add_row(vec![
                Cell::new(
                    ch.title
                        .clone()
                        .unwrap_or_else(|| t.untitled.to_string()),
                ),
                Cell::new(details),
                Cell::new(ch.id().unwrap_or_default().dimmed()),
            ]);
        }
        println!("{table}");
    }
}

pub fn render_places(list: &[radio_garden_api::models::Place], limit: usize, t: &Texts) {
    if list.is_empty() {
        println!("{}", t.no_places.yellow());
        return;
    }

    let mut table = base_table(&[t.col_num, t.col_place, t.col_country, t.col_stations, t.col_id]);
    for (i, p) in list.iter().take(limit).enumerate() {
        table.add_row(vec![
            Cell::new((i + 1).to_string()),
            Cell::new(p.title.clone().unwrap_or_else(|| t.untitled.to_string()).bold()),
            Cell::new(p.country.clone().unwrap_or_default()),
            Cell::new(p.size.map(|s| s.to_string()).unwrap_or_default()),
            Cell::new(p.id.clone().unwrap_or_default().dimmed()),
        ]);
    }
    println!("{table}");
}

pub fn render_favorites(favorites: &[Favorite], t: &Texts) {
    if favorites.is_empty() {
        println!("{}", t.no_favorites.yellow());
        println!("{}", t.add_favorite_hint.dimmed());
        return;
    }

    let mut table = base_table(&[t.col_num, t.col_title, t.col_subtitle, t.col_country, t.col_id]);
    for (i, fav) in favorites.iter().enumerate() {
        table.add_row(vec![
            Cell::new((i + 1).to_string()),
            Cell::new(fav.title.clone().bold()),
            Cell::new(fav.subtitle.clone()),
            Cell::new(fav.country.clone()),
            Cell::new(fav.id.clone().dimmed()),
        ]);
    }
    println!("{table}");
}

pub fn print_info(msg: &str) {
    println!("{}", msg.dimmed());
}

pub fn print_success(msg: &str) {
    println!("{}", msg.green());
}

pub fn print_warning(msg: &str) {
    println!("{}", msg.yellow());
}

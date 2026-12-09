//! Implementations of each CLI subcommand.

use anyhow::Result;

use radio_garden_api::{Client, Proxy};

use crate::cli::{Command, FavCommand};
use crate::favorites::Favorites;
use crate::i18n::Texts;
use crate::output;
use crate::player;

/// Dispatch a parsed command against the API client.
pub async fn run(
    client: &Client,
    cmd: &Command,
    t: &'static Texts,
    proxy: &Proxy,
) -> Result<()> {
    match cmd {
        Command::Search { query, limit } => search(client, query, *limit, t).await,
        Command::Place { id, flat } => place(client, id, *flat, t).await,
        Command::Places { limit } => places(client, *limit, t).await,
        Command::Station { id } => station(client, id, t).await,
        Command::Stream { id } => stream(client, id).await,
        Command::Play {
            id,
            player,
            url_only,
        } => play(client, id, player.as_deref(), *url_only, t, proxy).await,
        Command::Geo => geo(client, t).await,
        Command::Fav(fav) => match fav {
            FavCommand::List => fav_list(t).await,
            FavCommand::Add { id } => fav_add(client, id, t).await,
            FavCommand::Remove { id } => fav_remove(id, t).await,
        },
    }
}

pub async fn search(client: &Client, query: &str, limit: usize, t: &Texts) -> Result<()> {
    let resp = client.search(query).await?;
    let hits = &resp.hits.hits;
    let count = hits.len();
    let shown = &hits[..count.min(limit)];
    output::render_search(shown, t);
    if count > limit {
        output::print_info(&crate::tf!(t.showing_results, limit, count));
    }
    Ok(())
}

pub async fn place(client: &Client, id: &str, flat: bool, t: &Texts) -> Result<()> {
    if flat {
        let page = client.place_channels(id).await?;
        for ch in page.channels() {
            println!(
                "{}\t{}",
                ch.id().unwrap_or_default(),
                ch.title.clone().unwrap_or_else(|| t.untitled.to_string())
            );
        }
    } else {
        let page = client.place(id).await?;
        output::render_place(&page, t);
    }
    Ok(())
}

pub async fn places(client: &Client, limit: usize, t: &Texts) -> Result<()> {
    let resp = client.places().await?;
    output::render_places(&resp.list, limit, t);
    Ok(())
}

pub async fn station(client: &Client, id: &str, t: &Texts) -> Result<()> {
    let ch = client.channel(id).await?;
    output::render_channel(&ch, t);
    Ok(())
}

pub async fn stream(client: &Client, id: &str) -> Result<()> {
    let url = client.stream_url(id).await?;
    println!("{url}");
    Ok(())
}

pub async fn geo(client: &Client, t: &Texts) -> Result<()> {
    let g = client.geo().await?;
    let fields: &[(&str, Option<String>)] = &[
        (t.geo_ip, g.ip.clone()),
        (t.geo_country, g.country_name.clone()),
        (t.geo_region, g.region_name.clone()),
        (t.geo_city, g.city.clone()),
        (
            t.geo_coords,
            match (g.latitude, g.longitude) {
                (Some(lat), Some(lng)) => Some(format!("{lat}, {lng}")),
                _ => None,
            },
        ),
        (t.geo_tz, g.time_zone.clone()),
    ];
    for (label, value) in fields {
        if let Some(v) = value {
            println!("{label:<12} {v}");
        }
    }
    Ok(())
}

pub async fn play(
    client: &Client,
    id: &str,
    player_opt: Option<&str>,
    url_only: bool,
    t: &Texts,
    proxy: &Proxy,
) -> Result<()> {
    let url = client.stream_url(id).await?;

    if url_only {
        println!("{url}");
        return Ok(());
    }

    // An explicit external player overrides the built-in backend.
    if let Some(program) = player_opt.filter(|p| *p != "builtin") {
        output::print_info(&crate::tf!(t.streaming_via, program));
        return player::play(program, &url).await;
    }

    output::print_info(t.connecting_stream);
    let _player = player::BuiltinPlayer::open(&url, proxy).await?;
    output::print_success(t.playing_ctrl_c);

    // Keep the process alive until interrupted; audio continues on its own
    // thread.
    tokio::signal::ctrl_c().await?;
    output::print_info(t.stopped);
    Ok(())
}

pub async fn fav_list(t: &Texts) -> Result<()> {
    let favs = Favorites::load()?;
    output::render_favorites(favs.list(), t);
    Ok(())
}

pub async fn fav_add(client: &Client, id: &str, t: &Texts) -> Result<()> {
    let ch = client.channel(id).await?;
    let fav = crate::favorites::Favorite::from_channel(&ch);
    let mut store = Favorites::load()?;
    if store.add(fav.clone())? {
        output::print_success(&crate::tf!(t.added_fav, fav.title));
    } else {
        output::print_warning(&crate::tf!(t.already_fav, fav.title));
    }
    Ok(())
}

pub async fn fav_remove(id: &str, t: &Texts) -> Result<()> {
    let mut store = Favorites::load()?;
    if store.remove(id)? {
        output::print_success(t.removed_fav);
    } else {
        output::print_warning(t.not_found_fav);
    }
    Ok(())
}

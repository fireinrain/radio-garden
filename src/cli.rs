//! Command-line interface definition (clap).

use clap::{CommandFactory, Parser, Subcommand};

use crate::i18n::{Lang, Texts};

#[derive(Parser)]
#[command(
    name = "radio-graden",
    version,
    about = "A friendly terminal client for radio.garden",
    long_about = "Search, browse and listen to radio stations from radio.garden.\n\n\
                  Run without arguments to enter the interactive terminal UI."
)]
pub struct Cli {
    /// Interface language (en or zh); defaults to the system locale
    #[arg(long, global = true, value_name = "LANG")]
    pub lang: Option<String>,

    /// Route requests through a proxy (http://, https:// or socks5://)
    #[arg(long, global = true, value_name = "URL")]
    pub proxy: Option<String>,

    /// Connect directly, ignoring any proxy or system settings
    #[arg(long, global = true, conflicts_with = "proxy")]
    pub no_proxy: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Parse the command line, translating help/usage into `lang`.
pub fn parse_with_lang(lang: Lang) -> Cli {
    let mut cmd = <Cli as CommandFactory>::command();
    translate(&mut cmd, Texts::for_lang(lang));
    let matches = cmd.get_matches();
    <Cli as clap::FromArgMatches>::from_arg_matches(&matches)
        .unwrap_or_else(|e| e.exit())
}

/// Look for an explicit `--lang` value in the raw arguments (before parsing).
pub fn lang_from_args() -> Option<Lang> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--lang" {
            return args.next().and_then(|v| Lang::parse(&v));
        }
        if let Some(v) = a.strip_prefix("--lang=") {
            return Lang::parse(v);
        }
    }
    None
}

/// Rewrite every user-visible help string on a clap [`Command`] tree.
fn translate(cmd: &mut clap::Command, t: &Texts) {
    *cmd = std::mem::take(cmd)
        .about(t.cli_about)
        .long_about(t.cli_long_about)
        .mut_arg("lang", |a| a.help(t.cli_lang_help))
        .mut_arg("proxy", |a| a.help(t.cli_proxy_help))
        .mut_arg("no_proxy", |a| a.help(t.cli_no_proxy_help))
        .mut_subcommand("search", |c| {
            c.about(t.cmd_search_about)
                .mut_arg("query", |a| a.help(t.cmd_search_query))
                .mut_arg("limit", |a| a.help(t.cmd_search_limit))
        })
        .mut_subcommand("place", |c| {
            c.about(t.cmd_place_about)
                .mut_arg("id", |a| a.help(t.cmd_place_id))
                .mut_arg("flat", |a| a.help(t.cmd_place_flat))
        })
        .mut_subcommand("places", |c| {
            c.about(t.cmd_places_about).mut_arg("limit", |a| a.help(t.cmd_places_limit))
        })
        .mut_subcommand("station", |c| {
            c.about(t.cmd_station_about).mut_arg("id", |a| a.help(t.cmd_station_id))
        })
        .mut_subcommand("stream", |c| {
            c.about(t.cmd_stream_about).mut_arg("id", |a| a.help(t.cmd_stream_id))
        })
        .mut_subcommand("play", |c| {
            c.about(t.cmd_play_about)
                .mut_arg("id", |a| a.help(t.cmd_play_id))
                .mut_arg("player", |a| a.help(t.cmd_play_player))
                .mut_arg("url_only", |a| a.help(t.cmd_play_url_only))
        })
        .mut_subcommand("geo", |c| c.about(t.cmd_geo_about))
        .mut_subcommand("fav", |c| {
            c.about(t.cmd_fav_about)
                .mut_subcommand("list", |c| c.about(t.cmd_fav_list))
                .mut_subcommand("add", |c| {
                    c.about(t.cmd_fav_add).mut_arg("id", |a| a.help(t.cmd_fav_add_id))
                })
                .mut_subcommand("remove", |c| {
                    c.about(t.cmd_fav_remove)
                        .mut_arg("id", |a| a.help(t.cmd_fav_remove_id))
                })
        });
}

#[derive(Subcommand)]
pub enum Command {
    /// Search for places and radio stations
    Search {
        /// Text to search for (e.g. a city, country or station name)
        query: String,
        /// Maximum number of results to show
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
    },
    /// List the stations available in a place
    Place {
        /// Place id (as shown by `search`)
        id: String,
        /// Print a flat list of stations only (one id per line)
        #[arg(short, long)]
        flat: bool,
    },
    /// List all places that have registered stations
    Places {
        /// Maximum number of places to show
        #[arg(short, long, default_value_t = 25)]
        limit: usize,
    },
    /// Show detailed information about a station
    Station {
        /// Station id (as shown by `search` or `place`)
        id: String,
    },
    /// Print the direct audio stream URL of a station
    Stream {
        /// Station id
        id: String,
    },
    /// Play a station in your local audio player
    Play {
        /// Station id
        id: String,
        /// Audio player executable to use (defaults to the built-in player)
        #[arg(long, value_name = "PROGRAM")]
        player: Option<String>,
        /// Show the stream URL instead of playing it
        #[arg(long)]
        url_only: bool,
    },
    /// Show the geolocation that radio.garden infers from your IP address
    Geo,
    /// Manage your favorite stations
    #[command(subcommand)]
    Fav(FavCommand),
}

#[derive(Subcommand)]
pub enum FavCommand {
    /// List favorite stations
    List,
    /// Add a station to favorites
    Add {
        /// Station id
        id: String,
    },
    /// Remove a station from favorites
    Remove {
        /// Station id
        id: String,
    },
}

mod cli;
mod commands;
mod config;
mod favorites;
mod i18n;
mod output;
mod player;
mod proxy;
mod tui;

use crate::i18n::Lang;

#[tokio::main]
async fn main() {
    // Translate help text using whatever language we can determine before
    // parsing (an explicit `--lang` flag, the saved config, or the locale).
    let pre_lang = cli::lang_from_args()
        .or_else(|| config::Config::load().ok().map(|c| c.lang()))
        .unwrap_or_else(Lang::detect);

    let cli = cli::parse_with_lang(pre_lang);

    let mut cfg = config::Config::load().unwrap_or_default();

    // A `--lang` flag takes precedence over the saved config.
    let lang = cli
        .lang
        .as_deref()
        .and_then(Lang::parse)
        .unwrap_or_else(|| cfg.lang());

    // Persist the language if it changed so the TUI toggle sticks next time.
    if cfg.lang() != lang {
        cfg.set_lang(lang);
        let _ = cfg.save();
    }

    let proxy = proxy::resolve(cli.proxy.as_deref(), cli.no_proxy, cfg.proxy.as_deref());

    let texts = i18n::Texts::for_lang(lang);

    let client = match radio_garden_api::Client::new_with_proxy(proxy.clone()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", crate::tf!(texts.client_init_failed, e));
            std::process::exit(1);
        }
    };

    let result = match &cli.command {
        Some(cmd) => commands::run(&client, cmd, texts, &proxy).await,
        None => tui::run(&client, lang, proxy).await,
    };

    if let Err(e) = result {
        eprintln!("{}{e:#}", texts.err_prefix);
        std::process::exit(1);
    }
}

//! Interactive terminal UI built with ratatui + crossterm.
//!
//! Run `radio-graden` without arguments to enter it. You can search, browse
//! places, inspect stations, play streams and manage favorites entirely from
//! the keyboard.

use std::io;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::{Frame, Terminal};

use radio_garden_api::models::{Channel, Geolocation, Page, Place, SearchResult};
use radio_garden_api::{Client, Proxy};

use crate::favorites::{Favorite, Favorites};
use crate::i18n::{Lang, Texts};
use crate::player;

// ---------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------

/// radio.garden brand green.
const GREEN: Color = Color::Rgb(0x1d, 0xb9, 0x54);
const CYAN: Color = Color::Cyan;
const YELLOW: Color = Color::Yellow;
const GRAY: Color = Color::DarkGray;
const WHITE: Color = Color::White;

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    Search,
    Places,
    Place,
    Station,
    Favorites,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Channel,
    Place,
}

#[derive(Clone)]
struct Row {
    title: String,
    subtitle: String,
    id: String,
    kind: RowKind,
}

impl Row {
    fn from_search_result(r: &SearchResult, t: &Texts) -> Option<Self> {
        let src = &r.source;
        let id = src.id()?;
        let kind = if src.is_channel() {
            RowKind::Channel
        } else {
            RowKind::Place
        };
        let title = src.title().unwrap_or_else(|| t.untitled.to_string());
        let subtitle = match kind {
            RowKind::Channel => src.country().unwrap_or_default(),
            RowKind::Place => {
                let sub = src.subtitle().unwrap_or_default();
                let count = src
                    .page
                    .as_ref()
                    .and_then(|p| p.count)
                    .map(|c| crate::tf!(t.stations_suffix, c))
                    .unwrap_or_default();
                format!("{sub} {count}").trim().to_string()
            }
        };
        Some(Self {
            title,
            subtitle,
            id,
            kind,
        })
    }

    fn from_page(p: &Page, kind: RowKind, t: &Texts) -> Self {
        let title = p.title.clone().unwrap_or_else(|| t.untitled.to_string());
        let subtitle = p
            .country
            .as_ref()
            .and_then(|c| c.title.clone())
            .unwrap_or_default();
        Self {
            title,
            subtitle,
            id: p.id().unwrap_or_default(),
            kind,
        }
    }

    fn from_place(p: &Place, t: &Texts) -> Option<Self> {
        let id = p.id.clone()?;
        Some(Self {
            title: p.title.clone().unwrap_or_else(|| t.untitled.to_string()),
            subtitle: p.country.clone().unwrap_or_default(),
            id,
            kind: RowKind::Place,
        })
    }

    fn from_favorite(f: &Favorite) -> Self {
        Self {
            title: f.title.clone(),
            subtitle: f.country.clone(),
            id: f.id.clone(),
            kind: RowKind::Channel,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Info,
    Success,
    Error,
}

impl StatusKind {
    fn style(self) -> Style {
        match self {
            StatusKind::Info => Style::default().fg(GRAY),
            StatusKind::Success => Style::default().fg(GREEN),
            StatusKind::Error => Style::default().fg(Color::Red),
        }
    }
}

/// A station that is currently playing through the built-in player.
struct NowPlaying {
    id: String,
    title: String,
}

enum Action {
    Quit,
    Search(String),
    OpenSelected,
    TogglePlay(String),
    Stream(String),
    ToggleFav(String),
    Geo,
    BrowsePlaces,
    ShowFavorites,
    Back,
    Home,
}

struct App {
    client: Client,
    lang: Lang,
    proxy: Proxy,
    view: View,
    back: Vec<View>,
    input: String,
    typing: bool,
    rows: Vec<Row>,
    list_title: String,
    selected: usize,
    station: Option<Channel>,
    geo: Option<Geolocation>,
    favorites: Favorites,
    status: String,
    status_kind: StatusKind,
    player: Option<crate::player::BuiltinPlayer>,
    now_playing: Option<NowPlaying>,
    volume: f32,
    show_help: bool,
}

impl App {
    fn new(client: Client, lang: Lang, proxy: Proxy) -> Result<Self> {
        let favorites = Favorites::load()?;
        let t = Texts::for_lang(lang);
        Ok(Self {
            client,
            lang,
            proxy,
            view: View::Home,
            back: Vec::new(),
            input: String::new(),
            typing: false,
            rows: Vec::new(),
            list_title: String::new(),
            selected: 0,
            station: None,
            geo: None,
            favorites,
            status: t.welcome.to_string(),
            status_kind: StatusKind::Info,
            player: None,
            now_playing: None,
            volume: 0.8,
            show_help: false,
        })
    }

    /// The translation table for the current language.
    fn t(&self) -> &'static Texts {
        Texts::for_lang(self.lang)
    }

    fn set_status(&mut self, msg: &str, kind: StatusKind) {
        self.status = msg.to_string();
        self.status_kind = kind;
    }

    fn push_view(&mut self, view: View) {
        self.back.push(self.view);
        self.view = view;
    }

    fn pop_view(&mut self) {
        self.station = None;
        self.view = self.back.pop().unwrap_or(View::Home);
    }

    fn move_selection(&mut self, delta: isize) {
        if self.rows.is_empty() {
            self.selected = 0;
            return;
        }
        let len = self.rows.len() as isize;
        let next = (self.selected as isize + delta).clamp(0, len - 1);
        self.selected = next as usize;
    }

    fn current_channel_id(&self) -> Option<String> {
        if self.view == View::Station {
            return self.station.as_ref().and_then(|c| c.id.clone());
        }
        self.rows
            .get(self.selected)
            .filter(|r| r.kind == RowKind::Channel)
            .map(|r| r.id.clone())
    }

    fn resolve_title(&self, id: &str) -> String {
        let t = self.t();
        if let Some(ch) = &self.station
            && ch.id.as_deref() == Some(id)
        {
            return ch
                .title
                .clone()
                .unwrap_or_else(|| t.untitled_station.to_string());
        }
        self.rows
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.title.clone())
            .unwrap_or_else(|| t.station.to_string())
    }

    fn stop_playback(&mut self, msg: &str) {
        self.player = None;
        self.now_playing = None;
        if !msg.is_empty() {
            self.set_status(msg, StatusKind::Info);
        }
    }

    fn toggle_pause(&mut self) {
        let t = self.t();
        let Some(player) = &self.player else {
            self.set_status(t.nothing_playing, StatusKind::Info);
            return;
        };
        if player.is_paused() {
            player.resume();
            self.set_status(t.resumed, StatusKind::Success);
        } else {
            player.pause();
            self.set_status(t.paused, StatusKind::Info);
        }
    }

    fn adjust_volume(&mut self, delta: f32) {
        let t = self.t();
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        let pct = (self.volume * 100.0).round() as u32;
        if let Some(p) = &self.player {
            p.set_volume(self.volume);
            self.set_status(&crate::tf!(t.volume_pct, pct), StatusKind::Info);
        } else {
            self.set_status(
                &crate::tf!(t.volume_when_start, pct),
                StatusKind::Info,
            );
        }
    }

    fn toggle_language(&mut self) {
        self.lang = match self.lang {
            Lang::En => Lang::Zh,
            Lang::Zh => Lang::En,
        };
        if let Ok(mut cfg) = crate::config::Config::load() {
            cfg.set_lang(self.lang);
            let _ = cfg.save();
        }
        let msg = crate::tf!(self.t().lang_switched, self.lang.label());
        self.set_status(&msg, StatusKind::Success);
    }

    // -----------------------------------------------------------------------
    // Input handling (synchronous; returns an action for async work)
    // -----------------------------------------------------------------------
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        if key.kind != KeyEventKind::Press {
            return None;
        }

        // The help overlay dismisses on any key press.
        if self.show_help {
            self.show_help = false;
            return None;
        }

        if self.typing {
            match key.code {
                KeyCode::Enter => {
                    self.typing = false;
                    let q = self.input.trim().to_string();
                    if !q.is_empty() {
                        return Some(Action::Search(q));
                    }
                }
                KeyCode::Esc => {
                    self.typing = false;
                    self.input.clear();
                }
                KeyCode::Char(c) => self.input.push(c),
                KeyCode::Backspace => {
                    self.input.pop();
                }
                _ => {}
            }
            return None;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Some(Action::Quit);
        }

        match key.code {
            KeyCode::Char('q') => Some(Action::Quit),
            KeyCode::Char('?') => {
                self.show_help = true;
                None
            }
            KeyCode::Char('L') => {
                self.toggle_language();
                None
            }
            KeyCode::Char('/') | KeyCode::Char('i') => {
                self.typing = true;
                self.input.clear();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_selection(1);
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_selection(-1);
                None
            }
            KeyCode::Char('g') => {
                self.selected = 0;
                None
            }
            KeyCode::Char('G') => {
                self.selected = self.rows.len().saturating_sub(1);
                None
            }
            KeyCode::Enter => match self.view {
                View::Station | View::Home => None,
                _ => Some(Action::OpenSelected),
            },
            KeyCode::Esc | KeyCode::Char('b') | KeyCode::Backspace | KeyCode::Left => {
                Some(Action::Back)
            }
            KeyCode::Char('h') => Some(Action::Home),
            KeyCode::Char('o') => Some(Action::BrowsePlaces),
            KeyCode::Char('v') => Some(Action::ShowFavorites),
            KeyCode::Char('d') => Some(Action::Geo),
            KeyCode::Char('p') => {
                if let Some(id) = self.current_channel_id() {
                    Some(Action::TogglePlay(id))
                } else {
                    self.set_status(self.t().select_station_first, StatusKind::Error);
                    None
                }
            }
            KeyCode::Char('s') => {
                if let Some(id) = self.current_channel_id() {
                    Some(Action::Stream(id))
                } else {
                    self.set_status(self.t().select_station_first, StatusKind::Error);
                    None
                }
            }
            KeyCode::Char('f') => {
                if let Some(id) = self.current_channel_id() {
                    Some(Action::ToggleFav(id))
                } else {
                    self.set_status(self.t().select_station_first, StatusKind::Error);
                    None
                }
            }
            KeyCode::Char(' ') => {
                self.toggle_pause();
                None
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.adjust_volume(0.1);
                None
            }
            KeyCode::Char('-') => {
                self.adjust_volume(-0.1);
                None
            }
            _ => None,
        }
    }

    // -----------------------------------------------------------------------
    // Async actions
    // -----------------------------------------------------------------------
    async fn run_action(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        action: Action,
    ) -> Result<bool> {
        let t = self.t();
        match action {
            Action::Quit => return Ok(true),

            Action::Search(q) => {
                self.set_status(&crate::tf!(t.searching, q), StatusKind::Info);
                terminal.draw(|f| self.draw(f))?;
                match self.client.search(&q).await {
                    Ok(res) => {
                        self.rows = res
                            .hits
                            .hits
                            .iter()
                            .filter_map(|r| Row::from_search_result(r, t))
                            .collect();
                        self.list_title = crate::tf!(t.search_list_title, q);
                        self.selected = 0;
                        self.push_view(View::Search);
                        self.set_status(
                            &crate::tf!(t.result_count, self.rows.len()),
                            StatusKind::Success,
                        );
                    }
                    Err(e) => {
                        self.set_status(&crate::tf!(t.search_failed, e), StatusKind::Error)
                    }
                }
            }

            Action::OpenSelected => {
                let Some(row) = self.rows.get(self.selected).cloned() else {
                    return Ok(false);
                };
                match row.kind {
                    RowKind::Channel => self.open_station(terminal, &row.id).await?,
                    RowKind::Place => self.open_place(terminal, &row.id, &row.title).await?,
                }
            }

            Action::TogglePlay(id) => {
                // Pressing `p` on the already-playing station stops it.
                if let Some(np) = &self.now_playing
                    && np.id == id
                    && self.player.is_some()
                {
                    self.stop_playback(t.playback_stopped);
                    return Ok(false);
                }

                self.stop_playback("");
                self.set_status(t.connecting_audio, StatusKind::Info);
                terminal.draw(|f| self.draw(f))?;
                match self.client.stream_url(&id).await {
                    Ok(url) => match player::BuiltinPlayer::open(&url, &self.proxy).await {
                        Ok(builtin) => {
                            let title = self.resolve_title(&id);
                            builtin.set_volume(self.volume);
                            self.player = Some(builtin);
                            self.now_playing = Some(NowPlaying {
                                id,
                                title: title.clone(),
                            });
                            self.set_status(&crate::tf!(t.now_playing, title), StatusKind::Success);
                        }
                        Err(e) => match player::auto_detect() {
                            Some(program) => {
                                let program = program.to_string();
                                let url2 = url.clone();
                                let prog = program.clone();
                                tokio::spawn(async move {
                                    let _ = player::play(&prog, &url2).await;
                                });
                                self.set_status(
                                    &crate::tf!(t.builtin_failed, e, program),
                                    StatusKind::Success,
                                );
                            }
                            None => self.set_status(
                                &crate::tf!(t.playback_failed, e, url),
                                StatusKind::Error,
                            ),
                        },
                    },
                    Err(e) => self.set_status(&crate::tf!(t.stream_failed, e), StatusKind::Error),
                }
            }

            Action::Stream(id) => {
                self.set_status(t.resolving_stream, StatusKind::Info);
                terminal.draw(|f| self.draw(f))?;
                match self.client.stream_url(&id).await {
                    Ok(url) => self.set_status(&url, StatusKind::Info),
                    Err(e) => self.set_status(&crate::tf!(t.stream_failed, e), StatusKind::Error),
                }
            }

            Action::ToggleFav(id) => {
                if self.favorites.contains(&id) {
                    self.favorites.remove(&id)?;
                    self.set_status(t.removed_fav_short, StatusKind::Success);
                } else {
                    self.set_status(t.loading_station, StatusKind::Info);
                    terminal.draw(|f| self.draw(f))?;
                    match self.client.channel(&id).await {
                        Ok(ch) => {
                            let fav = Favorite::from_channel(&ch);
                            self.favorites.add(fav)?;
                            self.set_status(t.added_fav_short, StatusKind::Success);
                        }
                        Err(e) => self.set_status(
                            &crate::tf!(t.failed_load_station, e),
                            StatusKind::Error,
                        ),
                    }
                }
            }

            Action::Geo => {
                self.set_status(t.locating, StatusKind::Info);
                terminal.draw(|f| self.draw(f))?;
                match self.client.geo().await {
                    Ok(g) => {
                        let desc = crate::tf!(
                            t.geo_where,
                            g.city.clone().unwrap_or_else(|| "?".into()),
                            g.region_name.clone().unwrap_or_else(|| "?".into()),
                            g.country_name.clone().unwrap_or_else(|| "?".into()),
                        );
                        self.geo = Some(g);
                        self.set_status(&desc, StatusKind::Success);
                    }
                    Err(e) => {
                        self.set_status(&crate::tf!(t.geo_failed, e), StatusKind::Error)
                    }
                }
            }

            Action::BrowsePlaces => {
                self.set_status(t.loading_places, StatusKind::Info);
                terminal.draw(|f| self.draw(f))?;
                match self.client.places().await {
                    Ok(res) => {
                        let mut rows: Vec<Row> =
                            res.list.iter().filter_map(|p| Row::from_place(p, t)).collect();
                        rows.sort_by(|a, b| {
                            b.subtitle.cmp(&a.subtitle).then(a.title.cmp(&b.title))
                        });
                        self.rows = rows;
                        self.list_title = t.places_list_title.to_string();
                        self.selected = 0;
                        self.push_view(View::Places);
                        self.set_status(
                            &crate::tf!(t.place_count, self.rows.len()),
                            StatusKind::Success,
                        );
                    }
                    Err(e) => self.set_status(
                        &crate::tf!(t.failed_load_places, e),
                        StatusKind::Error,
                    ),
                }
            }

            Action::ShowFavorites => {
                self.rows = self
                    .favorites
                    .list()
                    .iter()
                    .map(Row::from_favorite)
                    .collect();
                self.list_title = t.favorites_title.to_string();
                self.selected = 0;
                self.push_view(View::Favorites);
                self.set_status(
                    &crate::tf!(t.favorite_count, self.rows.len()),
                    StatusKind::Info,
                );
            }

            Action::Back => self.pop_view(),
            Action::Home => {
                self.back.clear();
                self.station = None;
                self.view = View::Home;
            }
        }
        Ok(false)
    }

    async fn open_station(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        id: &str,
    ) -> Result<()> {
        let t = self.t();
        self.set_status(t.loading_station, StatusKind::Info);
        terminal.draw(|f| self.draw(f))?;
        match self.client.channel(id).await {
            Ok(ch) => {
                self.station = Some(ch);
                self.push_view(View::Station);
                self.set_status(t.loaded, StatusKind::Success);
            }
            Err(e) => {
                self.set_status(&crate::tf!(t.failed_load_station, e), StatusKind::Error)
            }
        }
        Ok(())
    }

    async fn open_place(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        id: &str,
        title: &str,
    ) -> Result<()> {
        let t = self.t();
        self.set_status(t.loading_place, StatusKind::Info);
        terminal.draw(|f| self.draw(f))?;
        match self.client.place_channels(id).await {
            Ok(page) => {
                let rows: Vec<Row> = page
                    .channels()
                    .iter()
                    .map(|p| Row::from_page(p, RowKind::Channel, t))
                    .collect();
                self.rows = rows;
                self.list_title = page.title.clone().unwrap_or_else(|| title.to_string());
                self.selected = 0;
                self.push_view(View::Place);
                self.set_status(
                    &crate::tf!(t.station_count, self.rows.len()),
                    StatusKind::Success,
                );
            }
            Err(e) => {
                self.set_status(&crate::tf!(t.failed_load_place, e), StatusKind::Error)
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Rendering
    // -----------------------------------------------------------------------
    fn breadcrumb(&self) -> String {
        match self.view {
            View::Home => self.t().view_home.to_string(),
            View::Station => self.t().view_station.to_string(),
            _ => {
                let name = self.view_name(self.view);
                if self.list_title.is_empty() {
                    name.to_string()
                } else {
                    format!("{name} / {}", self.list_title)
                }
            }
        }
    }

    fn view_name(&self, v: View) -> &'static str {
        let t = self.t();
        match v {
            View::Home => t.view_home,
            View::Search => t.view_search,
            View::Places => t.view_places,
            View::Place => t.view_place,
            View::Station => t.view_station,
            View::Favorites => t.view_favorites,
        }
    }

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        let playing = self.player.is_some();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Min(3),
                Constraint::Length(if playing { 1 } else { 0 }),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(area);

        self.draw_header(f, chunks[0]);

        match self.view {
            View::Home => self.draw_home(f, chunks[1]),
            View::Station => self.draw_station(f, chunks[1]),
            _ => self.draw_list(f, chunks[1]),
        }

        if playing {
            self.draw_playbar(f, chunks[2]);
        }
        self.draw_status(f, chunks[3]);
        self.draw_command_bar(f, chunks[4]);

        if self.show_help {
            self.draw_help(f, area);
        }
    }

    fn draw_header(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let inner = Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(GREEN))
            .inner(area);

        let chunks = Layout::horizontal([Constraint::Min(24), Constraint::Length(30)]).split(inner);

        let left = if self.typing {
            Line::from(vec![
                Span::styled(
                    t.search_prompt,
                    Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{}_", self.input), Style::default().fg(WHITE)),
            ])
        } else {
            Line::from(vec![
                Span::styled(
                    " ♪ radio-graden ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(GREEN)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" {}", self.breadcrumb()), Style::default().fg(GRAY)),
            ])
        };
        f.render_widget(Paragraph::new(left), chunks[0]);

        let right = if let Some(np) = &self.now_playing {
            let paused = self.player.as_ref().map(|p| p.is_paused()).unwrap_or(false);
            let icon = if paused { "⏸" } else { "▶" };
            Line::from(vec![
                Span::styled(
                    format!("{icon} "),
                    Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
                ),
                Span::styled(np.title.clone(), Style::default().fg(WHITE)),
            ])
        } else {
            Line::from(Span::styled(t.idle, Style::default().fg(GRAY)))
        };
        f.render_widget(
            Paragraph::new(right).alignment(Alignment::Right),
            chunks[1],
        );
    }

    fn draw_home(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let favs = self.favorites.list().len();
        let mut lines = vec![
            Line::from(Span::styled(
                "  ♪  radio-graden",
                Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                t.home_subtitle,
                Style::default().fg(GRAY),
            )),
            Line::from(""),
        ];

        lines.push(key_hint("/", t.home_search));
        lines.push(key_hint("o", t.home_browse));
        lines.push(key_hint("v", &crate::tf!(t.home_favorites, favs)));
        lines.push(key_hint("d", t.home_geo));
        lines.push(key_hint("?", t.home_help));
        lines.push(key_hint("q", t.home_quit));

        lines.push(Line::from(""));
        if let Some(g) = &self.geo {
            lines.push(Line::from(vec![
                Span::styled(t.location_label, Style::default().fg(GREEN)),
                Span::raw(format!(
                    "{}, {}, {}",
                    g.city.clone().unwrap_or_else(|| "?".into()),
                    g.region_name.clone().unwrap_or_else(|| "?".into()),
                    g.country_name.clone().unwrap_or_else(|| "?".into()),
                )),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(t.location_label, Style::default().fg(GRAY)),
                Span::styled(t.location_undetected, Style::default().fg(GRAY)),
            ]));
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(format!(" {} ", t.view_home))
                    .border_style(Style::default().fg(GREEN)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(paragraph, area);
    }

    fn build_list_items(&self) -> Vec<ListItem<'_>> {
        self.rows
            .iter()
            .map(|row| {
                let (icon, color) = match row.kind {
                    RowKind::Channel => ("♪", GREEN),
                    RowKind::Place => ("⌂", CYAN),
                };
                let line = Line::from(vec![
                    Span::styled(format!("{icon} "), Style::default().fg(color)),
                    Span::styled(
                        row.title.clone(),
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("  "),
                    Span::styled(row.subtitle.clone(), Style::default().fg(GRAY)),
                ]);
                ListItem::new(line)
            })
            .collect()
    }

    fn draw_list(&mut self, f: &mut Frame, area: Rect) {
        let chunks = Layout::horizontal([
            Constraint::Percentage(62),
            Constraint::Percentage(38),
        ])
        .split(area);

        let items = self.build_list_items();
        let list = List::new(items)
            .block(
                Block::bordered()
                    .title(format!(" {} ", self.list_title))
                    .border_style(Style::default().fg(GREEN)),
            )
            .highlight_style(
                Style::default()
                    .bg(GREEN)
                    .fg(Color::Black)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶ ");
        let mut state = ListState::default();
        state.select(Some(self.selected));
        f.render_stateful_widget(list, chunks[0], &mut state);

        self.draw_detail_panel(f, chunks[1]);
    }

    fn draw_detail_panel(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let mut lines: Vec<Line<'static>> = Vec::new();
        if let Some(row) = self.rows.get(self.selected) {
            let (icon, color) = match row.kind {
                RowKind::Channel => ("♪", GREEN),
                RowKind::Place => ("⌂", CYAN),
            };
            lines.push(Line::from(Span::styled(
                format!("{icon} {}", row.title),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(""));
            match row.kind {
                RowKind::Channel => {
                    field(&mut lines, t.field_type, t.radio_station);
                    field(&mut lines, t.field_location, &row.subtitle);
                    field(&mut lines, t.field_id, &row.id);
                }
                RowKind::Place => {
                    field(&mut lines, t.field_type, t.place);
                    field(&mut lines, t.field_stations, &row.subtitle);
                    field(&mut lines, t.field_id, &row.id);
                }
            }
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                t.field_actions,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )));
            lines.push(key_hint("p", t.act_play_stop));
            lines.push(key_hint("space", t.act_pause_resume));
            lines.push(key_hint("s", t.act_stream_url));
            lines.push(key_hint("f", t.act_toggle_fav));
            lines.push(key_hint("Enter", t.act_open));
        } else {
            lines.push(Line::from(Span::styled(
                t.nothing_selected,
                Style::default().fg(GRAY),
            )));
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(format!(" {} ", t.col_details))
                    .border_style(Style::default().fg(GRAY)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(paragraph, area);
    }

    fn draw_station(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let mut lines: Vec<Line<'static>> = Vec::new();
        if let Some(ch) = &self.station {
            lines.push(Line::from(Span::styled(
                format!(
                    "♪ {}",
                    ch.title.clone().unwrap_or_else(|| t.untitled_station.to_string())
                ),
                Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
            )));
            if let Some(sub) = &ch.subtitle
                && !sub.is_empty()
            {
                lines.push(Line::from(Span::styled(
                    sub.clone(),
                    Style::default().fg(GRAY),
                )));
            }
            lines.push(Line::from(""));

            if let Some(country) = &ch.country
                && let Some(name) = &country.title
            {
                field(&mut lines, t.label_country, name);
            }
            if let Some(place) = &ch.place
                && let Some(name) = &place.title
            {
                field(&mut lines, t.label_place, name);
            }
            if let Some(website) = &ch.website
                && !website.is_empty()
            {
                field(&mut lines, t.label_website, website);
            }
            if let Some(id) = &ch.id {
                field(&mut lines, t.label_id, id);
            }
            for s in &ch.social {
                if let (Some(platform), Some(url)) = (&s.platform, &s.url) {
                    field(&mut lines, t.label_link, &format!("{platform}: {url}"));
                }
            }

            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                t.field_player,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )));
            lines.push(key_hint("p", t.act_play_stop));
            lines.push(key_hint("space", t.act_pause_resume));
            lines.push(key_hint("+ / -", t.act_volume));
            lines.push(key_hint("s", t.act_stream_url));
            lines.push(key_hint("f", t.act_toggle_fav));
        } else {
            lines.push(Line::from(t.no_station_loaded));
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(format!(" {} ", t.view_station))
                    .border_style(Style::default().fg(GREEN)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(paragraph, area);
    }

    fn draw_playbar(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let Some(np) = &self.now_playing else {
            return;
        };
        let paused = self.player.as_ref().map(|p| p.is_paused()).unwrap_or(false);
        let icon = if paused { "⏸" } else { "▶" };
        let filled = (self.volume * 10.0).round() as usize;
        let vol_bar = format!("{}{}", "▓".repeat(filled), "░".repeat(10 - filled));
        let line = Line::from(vec![
            Span::styled(
                format!(" {icon} "),
                Style::default()
                    .fg(Color::Black)
                    .bg(GREEN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} ", np.title),
                Style::default().fg(WHITE).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {} {vol_bar} {:.0}% ", t.vol_label, self.volume * 100.0),
                Style::default().fg(GRAY),
            ),
        ]);
        f.render_widget(Paragraph::new(line), area);
    }

    fn draw_status(&self, f: &mut Frame, area: Rect) {
        let style = self.status_kind.style();
        let line = Line::from(vec![
            Span::styled("● ", style),
            Span::styled(self.status.clone(), style),
        ]);
        f.render_widget(Paragraph::new(line), area);
    }

    fn command_bar_bindings(&self) -> Vec<(&'static str, &'static str)> {
        let t = self.t();
        if self.typing {
            return vec![("Enter", t.cb_search), ("Esc", t.cb_cancel)];
        }
        match self.view {
            View::Home => vec![
                ("/", t.cb_search),
                ("o", t.cb_places),
                ("v", t.cb_favorites),
                ("d", t.cb_geo),
                ("?", t.cb_help),
                ("q", t.cb_quit),
            ],
            View::Station => vec![
                ("p", t.cb_play_stop),
                ("space", t.cb_pause),
                ("s", t.cb_stream),
                ("f", t.cb_favorite),
                ("Esc", t.cb_back),
                ("h", t.cb_home),
                ("?", t.cb_help),
                ("q", t.cb_quit),
            ],
            _ => vec![
                ("j/k", t.cb_move),
                ("Enter", t.cb_open),
                ("p", t.cb_play_stop),
                ("space", t.cb_pause),
                ("f", t.cb_favorite),
                ("Esc", t.cb_back),
                ("?", t.cb_help),
                ("q", t.cb_quit),
            ],
        }
    }

    fn draw_command_bar(&self, f: &mut Frame, area: Rect) {
        let bindings = self.command_bar_bindings();
        let mut spans: Vec<Span<'static>> = Vec::new();
        for (i, (key, desc)) in bindings.iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw("  "));
            }
            spans.push(Span::styled(
                (*key).to_string(),
                Style::default()
                    .fg(Color::Black)
                    .bg(YELLOW)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(format!(" {desc}"), Style::default().fg(GRAY)));
        }
        f.render_widget(Paragraph::new(Line::from(spans)), area);
    }

    fn draw_help(&self, f: &mut Frame, area: Rect) {
        let t = self.t();
        let lines: Vec<Line<'static>> = vec![
            Line::from(Span::styled(
                t.help_title,
                Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                t.help_navigation,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )),
            key_hint("j / k / ↑ / ↓", t.help_move),
            key_hint("g / G", t.help_jump),
            key_hint("Enter", t.help_open),
            key_hint("Esc / b / ←", t.help_back),
            key_hint("h", t.help_home),
            Line::from(""),
            Line::from(Span::styled(
                t.help_playback,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )),
            key_hint("p", t.help_play_stop),
            key_hint("space", t.help_pause),
            key_hint("+ / -", t.help_volume),
            key_hint("s", t.help_stream),
            Line::from(""),
            Line::from(Span::styled(
                t.help_actions,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )),
            key_hint("/", t.help_search),
            key_hint("o", t.help_browse),
            key_hint("v", t.help_view_favs),
            key_hint("d", t.help_geo),
            key_hint("f", t.help_toggle_fav),
            Line::from(""),
            Line::from(Span::styled(
                t.help_global,
                Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
            )),
            key_hint("L", t.help_lang),
            key_hint("?", t.help_toggle_help),
            key_hint("q", t.help_quit),
        ];

        let area = centered_rect(70, 90, area);
        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(format!(" {} ", t.help_panel_title))
                    .border_style(Style::default().fg(GREEN)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(Clear, area);
        f.render_widget(paragraph, area);
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Render a labeled field as a single line.
fn field(lines: &mut Vec<Line<'static>>, label: &str, value: &str) {
    lines.push(Line::from(vec![
        Span::styled(
            format!("{label:<10}"),
            Style::default().fg(GREEN),
        ),
        Span::raw(value.to_string()),
    ]));
}

/// Render a key-cap + description line used in menus and the help overlay.
fn key_hint(key: &str, desc: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {key:<16}"),
            Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
        ),
        Span::raw(desc.to_string()),
    ])
}

/// A popup area centered within `r`, sized as a percentage of it.
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

/// Run the interactive terminal UI.
pub async fn run(client: &Client, lang: Lang, proxy: Proxy) -> Result<()> {
    let mut terminal = ratatui::init();
    let result = run_inner(client, lang, proxy, &mut terminal).await;
    ratatui::restore();
    result
}

async fn run_inner(
    client: &Client,
    lang: Lang,
    proxy: Proxy,
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<()> {
    let mut app = App::new(client.clone(), lang, proxy)?;

    loop {
        terminal.draw(|f| app.draw(f))?;

        let event = next_event().await?;
        if let Event::Key(key) = event
            && let Some(action) = app.handle_key(key)
            && app.run_action(terminal, action).await?
        {
            break;
        }
    }
    Ok(())
}

async fn next_event() -> io::Result<Event> {
    tokio::task::spawn_blocking(event::read)
        .await
        .expect("event task panicked")
}

//! Lightweight bilingual (English / 中文) text table.
//!
//! Every user-facing string lives in a [`Texts`] table. Two const tables
//! ([`EN`] and [`ZH`]) are compiled in, so switching languages is a single
//! pointer swap with no runtime allocation or dictionary lookups.

/// A display language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Zh,
}

impl Lang {
    /// Parse a language tag from a CLI argument, config value or env var.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" => Some(Self::En),
            "zh" | "zh-cn" | "zh_cn" | "zh-hans" | "chinese" | "中文" => Some(Self::Zh),
            _ => None,
        }
    }

    /// Stable identifier used when persisting to disk.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Zh => "zh",
        }
    }

    /// Native label shown when picking a language.
    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Zh => "中文",
        }
    }

    /// Detect a language from the process environment (`LANG`, `LC_ALL`, …).
    pub fn detect() -> Self {
        for key in ["LANG", "LC_ALL", "LC_MESSAGES"] {
            if let Ok(v) = std::env::var(key) {
                let lower = v.to_ascii_lowercase();
                if lower.starts_with("zh") || lower.contains("zh_") {
                    return Self::Zh;
                }
            }
        }
        Self::En
    }
}

/// All translatable strings, keyed by semantic name.
#[derive(Debug, Clone, Copy)]
pub struct Texts {
    // Generic nouns / fallbacks
    pub untitled: &'static str,
    pub untitled_station: &'static str,
    pub station: &'static str,
    pub place: &'static str,
    pub radio_station: &'static str,

    // Table headers
    pub col_type: &'static str,
    pub col_title: &'static str,
    pub col_details: &'static str,
    pub col_id: &'static str,
    pub col_num: &'static str,
    pub col_place: &'static str,
    pub col_country: &'static str,
    pub col_stations: &'static str,
    pub col_subtitle: &'static str,

    // CLI render labels (trailing colon)
    pub label_country: &'static str,
    pub label_place: &'static str,
    pub label_website: &'static str,
    pub label_id: &'static str,
    pub label_link: &'static str,
    pub label_stations: &'static str,

    // Empty states / hints
    pub no_results: &'static str,
    pub no_places: &'static str,
    pub no_stations_place: &'static str,
    pub no_favorites: &'static str,
    pub add_favorite_hint: &'static str,

    // Commands
    pub showing_results: &'static str, // "(showing {} of {} results)"
    pub geo_ip: &'static str,
    pub geo_country: &'static str,
    pub geo_region: &'static str,
    pub geo_city: &'static str,
    pub geo_coords: &'static str,
    pub geo_tz: &'static str,
    pub streaming_via: &'static str,
    pub connecting_stream: &'static str,
    pub playing_ctrl_c: &'static str,
    pub stopped: &'static str,
    pub added_fav: &'static str,
    pub already_fav: &'static str,
    pub removed_fav: &'static str,
    pub not_found_fav: &'static str,

    // TUI status / actions
    pub welcome: &'static str,
    pub err_prefix: &'static str,
    pub client_init_failed: &'static str,
    pub nothing_playing: &'static str,
    pub resumed: &'static str,
    pub paused: &'static str,
    pub volume_pct: &'static str,           // "Volume: {}%"
    pub volume_when_start: &'static str,    // "Volume: {}% (applies when playback starts)"
    pub select_station_first: &'static str,
    pub searching: &'static str,            // "Searching \"{}\"..."
    pub search_list_title: &'static str,    // "Search: {}"
    pub result_count: &'static str,         // "{} result(s)"
    pub search_failed: &'static str,        // "search failed: {}"
    pub playback_stopped: &'static str,
    pub connecting_audio: &'static str,
    pub now_playing: &'static str,          // "Now playing: {}"
    pub builtin_failed: &'static str,       // "built-in failed ({}); playing via {}"
    pub playback_failed: &'static str,      // "playback failed: {} (stream URL: {})"
    pub stream_failed: &'static str,        // "stream failed: {}"
    pub resolving_stream: &'static str,
    pub added_fav_short: &'static str,
    pub removed_fav_short: &'static str,
    pub loading_station: &'static str,
    pub failed_load_station: &'static str,
    pub locating: &'static str,
    pub geo_where: &'static str,            // "You appear to be in {}, {} ({})."
    pub geo_failed: &'static str,
    pub loading_places: &'static str,
    pub places_list_title: &'static str,
    pub place_count: &'static str,          // "{} place(s)"
    pub failed_load_places: &'static str,
    pub favorites_title: &'static str,
    pub favorite_count: &'static str,       // "{} favorite(s)"
    pub loading_place: &'static str,
    pub station_count: &'static str,        // "{} station(s)"
    pub failed_load_place: &'static str,
    pub loaded: &'static str,
    pub stations_suffix: &'static str,      // "{c} stations"

    // View names
    pub view_home: &'static str,
    pub view_search: &'static str,
    pub view_places: &'static str,
    pub view_place: &'static str,
    pub view_station: &'static str,
    pub view_favorites: &'static str,

    // Header
    pub search_prompt: &'static str, // "Search: "
    pub idle: &'static str,

    // Home screen
    pub home_subtitle: &'static str,
    pub home_search: &'static str,
    pub home_browse: &'static str,
    pub home_favorites: &'static str, // "your favorite stations ({})"
    pub home_geo: &'static str,
    pub home_help: &'static str,
    pub home_quit: &'static str,
    pub location_label: &'static str,     // "● Location: "
    pub location_undetected: &'static str,

    // Detail panel
    pub field_type: &'static str,
    pub field_location: &'static str,
    pub field_stations: &'static str,
    pub field_id: &'static str,
    pub field_actions: &'static str,
    pub field_player: &'static str,
    pub nothing_selected: &'static str,
    pub no_station_loaded: &'static str,

    // Key-hint descriptions
    pub act_play_stop: &'static str,
    pub act_pause_resume: &'static str,
    pub act_stream_url: &'static str,
    pub act_toggle_fav: &'static str,
    pub act_open: &'static str,
    pub act_volume: &'static str,

    // Command bar (short labels)
    pub cb_search: &'static str,
    pub cb_cancel: &'static str,
    pub cb_places: &'static str,
    pub cb_favorites: &'static str,
    pub cb_geo: &'static str,
    pub cb_help: &'static str,
    pub cb_quit: &'static str,
    pub cb_play_stop: &'static str,
    pub cb_pause: &'static str,
    pub cb_stream: &'static str,
    pub cb_favorite: &'static str,
    pub cb_back: &'static str,
    pub cb_home: &'static str,
    pub cb_move: &'static str,
    pub cb_open: &'static str,

    // Help overlay
    pub help_title: &'static str,
    pub help_navigation: &'static str,
    pub help_playback: &'static str,
    pub help_actions: &'static str,
    pub help_global: &'static str,
    pub help_move: &'static str,
    pub help_jump: &'static str,
    pub help_open: &'static str,
    pub help_back: &'static str,
    pub help_home: &'static str,
    pub help_play_stop: &'static str,
    pub help_pause: &'static str,
    pub help_volume: &'static str,
    pub help_stream: &'static str,
    pub help_search: &'static str,
    pub help_browse: &'static str,
    pub help_view_favs: &'static str,
    pub help_geo: &'static str,
    pub help_toggle_fav: &'static str,
    pub help_toggle_help: &'static str,
    pub help_quit: &'static str,

    // Play bar
    pub vol_label: &'static str,

    // CLI help text
    pub cli_about: &'static str,
    pub cli_long_about: &'static str,
    pub cli_lang_help: &'static str,
    pub cli_proxy_help: &'static str,
    pub cli_no_proxy_help: &'static str,
    pub cmd_search_about: &'static str,
    pub cmd_search_query: &'static str,
    pub cmd_search_limit: &'static str,
    pub cmd_place_about: &'static str,
    pub cmd_place_id: &'static str,
    pub cmd_place_flat: &'static str,
    pub cmd_places_about: &'static str,
    pub cmd_places_limit: &'static str,
    pub cmd_station_about: &'static str,
    pub cmd_station_id: &'static str,
    pub cmd_stream_about: &'static str,
    pub cmd_stream_id: &'static str,
    pub cmd_play_about: &'static str,
    pub cmd_play_id: &'static str,
    pub cmd_play_player: &'static str,
    pub cmd_play_url_only: &'static str,
    pub cmd_geo_about: &'static str,
    pub cmd_fav_about: &'static str,
    pub cmd_fav_list: &'static str,
    pub cmd_fav_add: &'static str,
    pub cmd_fav_add_id: &'static str,
    pub cmd_fav_remove: &'static str,
    pub cmd_fav_remove_id: &'static str,

    // Panel titles / language switching
    pub help_panel_title: &'static str,
    pub help_lang: &'static str,
    pub lang_switched: &'static str,
}

impl Texts {
    pub fn for_lang(lang: Lang) -> &'static Self {
        match lang {
            Lang::En => &EN,
            Lang::Zh => &ZH,
        }
    }
}

pub static EN: Texts = Texts {
    untitled: "Untitled",
    untitled_station: "Untitled station",
    station: "Station",
    place: "Place",
    radio_station: "Radio station",

    col_type: "Type",
    col_title: "Title",
    col_details: "Details",
    col_id: "ID",
    col_num: "#",
    col_place: "Place",
    col_country: "Country",
    col_stations: "Stations",
    col_subtitle: "Subtitle",

    label_country: "Country:",
    label_place: "Place:",
    label_website: "Website:",
    label_id: "ID:",
    label_link: "Link:",
    label_stations: "Stations:",

    no_results: "No results found.",
    no_places: "No places found.",
    no_stations_place: "No stations listed for this place.",
    no_favorites: "You have no favorite stations yet.",
    add_favorite_hint: "Add one with: radio-graden fav add <id>",

    showing_results: "(showing {} of {} results)",
    geo_ip: "IP",
    geo_country: "Country",
    geo_region: "Region",
    geo_city: "City",
    geo_coords: "Coordinates",
    geo_tz: "Time zone",
    streaming_via: "streaming via {} (Ctrl-C to stop)",
    connecting_stream: "connecting to the stream...",
    playing_ctrl_c: "playing (Ctrl-C to stop)",
    stopped: "stopped.",
    added_fav: "added \"{}\" to favorites.",
    already_fav: "\"{}\" is already a favorite.",
    removed_fav: "removed from favorites.",
    not_found_fav: "station not found in favorites.",

    welcome: "Welcome! Press `/` to search, `o` to browse, `?` for help.",
    err_prefix: "error: ",
    client_init_failed: "failed to initialise HTTP client: {}",
    nothing_playing: "nothing is playing.",
    resumed: "Resumed.",
    paused: "Paused.",
    volume_pct: "Volume: {}%",
    volume_when_start: "Volume: {}% (applies when playback starts)",
    select_station_first: "select a station first.",
    searching: "Searching \"{}\"...",
    search_list_title: "Search: {}",
    result_count: "{} result(s)",
    search_failed: "search failed: {}",
    playback_stopped: "Playback stopped.",
    connecting_audio: "Connecting to stream...",
    now_playing: "Now playing: {}",
    builtin_failed: "built-in failed ({}); playing via {}",
    playback_failed: "playback failed: {} (stream URL: {})",
    stream_failed: "stream failed: {}",
    resolving_stream: "Resolving stream...",
    added_fav_short: "added to favorites.",
    removed_fav_short: "removed from favorites.",
    loading_station: "Loading station...",
    failed_load_station: "failed to load station: {}",
    locating: "Locating...",
    geo_where: "You appear to be in {}, {} ({}).",
    geo_failed: "geolocation failed: {}",
    loading_places: "Loading places...",
    places_list_title: "Places with stations",
    place_count: "{} place(s)",
    failed_load_places: "failed to load places: {}",
    favorites_title: "Favorites",
    favorite_count: "{} favorite(s)",
    loading_place: "Loading place...",
    station_count: "{} station(s)",
    failed_load_place: "failed to load place: {}",
    loaded: "Loaded.",
    stations_suffix: "{} stations",

    view_home: "Home",
    view_search: "Search",
    view_places: "Places",
    view_place: "Place",
    view_station: "Station",
    view_favorites: "Favorites",

    search_prompt: "Search: ",
    idle: "idle",

    home_subtitle: "Browse and listen to live radio from radio.garden",
    home_search: "search places & stations",
    home_browse: "browse all places",
    home_favorites: "your favorite stations ({})",
    home_geo: "detect your location",
    home_help: "help & all key bindings",
    home_quit: "quit",
    location_label: "● Location: ",
    location_undetected: "not detected (press d)",

    field_type: "Type",
    field_location: "Location",
    field_stations: "Stations",
    field_id: "ID",
    field_actions: "Actions",
    field_player: "Player",
    nothing_selected: "Nothing selected.",
    no_station_loaded: "No station loaded.",

    act_play_stop: "play / stop",
    act_pause_resume: "pause / resume",
    act_stream_url: "show stream URL",
    act_toggle_fav: "toggle favorite",
    act_open: "open",
    act_volume: "volume up / down",

    cb_search: "search",
    cb_cancel: "cancel",
    cb_places: "places",
    cb_favorites: "favorites",
    cb_geo: "geo",
    cb_help: "help",
    cb_quit: "quit",
    cb_play_stop: "play/stop",
    cb_pause: "pause",
    cb_stream: "stream url",
    cb_favorite: "favorite",
    cb_back: "back",
    cb_home: "home",
    cb_move: "move",
    cb_open: "open",

    help_title: "Key Bindings",
    help_navigation: "Navigation",
    help_playback: "Playback",
    help_actions: "Actions",
    help_global: "Global",
    help_move: "move selection",
    help_jump: "jump to top / bottom",
    help_open: "open selected item",
    help_back: "go back",
    help_home: "go home",
    help_play_stop: "play / stop the selected station",
    help_pause: "pause / resume playback",
    help_volume: "volume up / down",
    help_stream: "show the stream URL",
    help_search: "search places & stations",
    help_browse: "browse all places",
    help_view_favs: "view favorites",
    help_geo: "detect location",
    help_toggle_fav: "toggle favorite",
    help_toggle_help: "toggle this help",
    help_quit: "quit",

    vol_label: "vol",

    cli_about: "A friendly terminal client for radio.garden",
    cli_long_about: "Search, browse and listen to radio stations from radio.garden.\n\nRun without arguments to enter the interactive terminal UI.",
    cli_lang_help: "Interface language (en or zh); defaults to the system locale",
    cli_proxy_help: "Route requests through a proxy (http://, https:// or socks5://)",
    cli_no_proxy_help: "Connect directly, ignoring any proxy or system settings",
    cmd_search_about: "Search for places and radio stations",
    cmd_search_query: "Text to search for (e.g. a city, country or station name)",
    cmd_search_limit: "Maximum number of results to show",
    cmd_place_about: "List the stations available in a place",
    cmd_place_id: "Place id (as shown by `search`)",
    cmd_place_flat: "Print a flat list of stations only (one id per line)",
    cmd_places_about: "List all places that have registered stations",
    cmd_places_limit: "Maximum number of places to show",
    cmd_station_about: "Show detailed information about a station",
    cmd_station_id: "Station id (as shown by `search` or `place`)",
    cmd_stream_about: "Print the direct audio stream URL of a station",
    cmd_stream_id: "Station id",
    cmd_play_about: "Play a station in your local audio player",
    cmd_play_id: "Station id",
    cmd_play_player: "Audio player executable to use (defaults to the built-in player)",
    cmd_play_url_only: "Show the stream URL instead of playing it",
    cmd_geo_about: "Show the geolocation that radio.garden infers from your IP address",
    cmd_fav_about: "Manage your favorite stations",
    cmd_fav_list: "List favorite stations",
    cmd_fav_add: "Add a station to favorites",
    cmd_fav_add_id: "Station id",
    cmd_fav_remove: "Remove a station from favorites",
    cmd_fav_remove_id: "Station id",

    help_panel_title: "Help",
    help_lang: "switch language (English / 中文)",
    lang_switched: "Language: {}",
};

pub static ZH: Texts = Texts {
    untitled: "未命名",
    untitled_station: "未命名电台",
    station: "电台",
    place: "地点",
    radio_station: "广播电台",

    col_type: "类型",
    col_title: "标题",
    col_details: "详情",
    col_id: "ID",
    col_num: "#",
    col_place: "地点",
    col_country: "国家",
    col_stations: "电台数",
    col_subtitle: "副标题",

    label_country: "国家：",
    label_place: "地点：",
    label_website: "网站：",
    label_id: "ID：",
    label_link: "链接：",
    label_stations: "电台：",

    no_results: "未找到结果。",
    no_places: "未找到地点。",
    no_stations_place: "该地点未列出电台。",
    no_favorites: "您还没有收藏任何电台。",
    add_favorite_hint: "使用以下命令添加：radio-graden fav add <id>",

    showing_results: "（显示 {} / {} 条结果）",
    geo_ip: "IP",
    geo_country: "国家",
    geo_region: "地区",
    geo_city: "城市",
    geo_coords: "坐标",
    geo_tz: "时区",
    streaming_via: "通过 {} 播放（按 Ctrl-C 停止）",
    connecting_stream: "正在连接音频流…",
    playing_ctrl_c: "正在播放（按 Ctrl-C 停止）",
    stopped: "已停止。",
    added_fav: "已将“{}”添加到收藏。",
    already_fav: "“{}”已经是收藏。",
    removed_fav: "已从收藏中移除。",
    not_found_fav: "收藏中未找到该电台。",

    welcome: "欢迎！按 `/` 搜索，按 `o` 浏览，按 `?` 查看帮助。",
    err_prefix: "错误：",
    client_init_failed: "初始化 HTTP 客户端失败：{}",
    nothing_playing: "当前没有正在播放的内容。",
    resumed: "已恢复播放。",
    paused: "已暂停。",
    volume_pct: "音量：{}%",
    volume_when_start: "音量：{}%（将在开始播放时生效）",
    select_station_first: "请先选择一个电台。",
    searching: "正在搜索“{}”…",
    search_list_title: "搜索：{}",
    result_count: "{} 个结果",
    search_failed: "搜索失败：{}",
    playback_stopped: "已停止播放。",
    connecting_audio: "正在连接音频流…",
    now_playing: "正在播放：{}",
    builtin_failed: "内置播放失败（{}）；改用 {} 播放",
    playback_failed: "播放失败：{}（音频流地址：{}）",
    stream_failed: "获取音频流失败：{}",
    resolving_stream: "正在解析音频流…",
    added_fav_short: "已添加到收藏。",
    removed_fav_short: "已从收藏中移除。",
    loading_station: "正在加载电台…",
    failed_load_station: "加载电台失败：{}",
    locating: "正在定位…",
    geo_where: "您似乎位于 {}、{}（{}）。",
    geo_failed: "定位失败：{}",
    loading_places: "正在加载地点…",
    places_list_title: "有电台的地点",
    place_count: "{} 个地点",
    failed_load_places: "加载地点列表失败：{}",
    favorites_title: "收藏",
    favorite_count: "{} 个收藏",
    loading_place: "正在加载地点…",
    station_count: "{} 个电台",
    failed_load_place: "加载地点失败：{}",
    loaded: "已加载。",
    stations_suffix: "{} 个电台",

    view_home: "主页",
    view_search: "搜索",
    view_places: "地点",
    view_place: "地点",
    view_station: "电台",
    view_favorites: "收藏",

    search_prompt: "搜索：",
    idle: "空闲",

    home_subtitle: "浏览并收听 radio.garden 的在线电台",
    home_search: "搜索地点和电台",
    home_browse: "浏览所有地点",
    home_favorites: "您的收藏电台（{}）",
    home_geo: "检测您的位置",
    home_help: "帮助与所有按键",
    home_quit: "退出",
    location_label: "● 位置：",
    location_undetected: "未检测到（按 d）",

    field_type: "类型",
    field_location: "位置",
    field_stations: "电台",
    field_id: "ID",
    field_actions: "操作",
    field_player: "播放器",
    nothing_selected: "未选择任何项目。",
    no_station_loaded: "未加载电台。",

    act_play_stop: "播放 / 停止",
    act_pause_resume: "暂停 / 恢复",
    act_stream_url: "显示音频流地址",
    act_toggle_fav: "切换收藏",
    act_open: "打开",
    act_volume: "音量升高 / 降低",

    cb_search: "搜索",
    cb_cancel: "取消",
    cb_places: "地点",
    cb_favorites: "收藏",
    cb_geo: "定位",
    cb_help: "帮助",
    cb_quit: "退出",
    cb_play_stop: "播放/停止",
    cb_pause: "暂停",
    cb_stream: "音频流",
    cb_favorite: "收藏",
    cb_back: "返回",
    cb_home: "主页",
    cb_move: "移动",
    cb_open: "打开",

    help_title: "按键绑定",
    help_navigation: "导航",
    help_playback: "播放",
    help_actions: "操作",
    help_global: "全局",
    help_move: "移动选择",
    help_jump: "跳到顶部 / 底部",
    help_open: "打开选中项目",
    help_back: "返回",
    help_home: "回到主页",
    help_play_stop: "播放 / 停止选中电台",
    help_pause: "暂停 / 恢复播放",
    help_volume: "音量升高 / 降低",
    help_stream: "显示音频流地址",
    help_search: "搜索地点和电台",
    help_browse: "浏览所有地点",
    help_view_favs: "查看收藏",
    help_geo: "检测位置",
    help_toggle_fav: "切换收藏",
    help_toggle_help: "切换帮助",
    help_quit: "退出",

    vol_label: "音量",

    cli_about: "radio.garden 的友好终端客户端",
    cli_long_about: "搜索、浏览并收听来自 radio.garden 的电台。\n\n不带参数运行以进入交互式终端界面。",
    cli_lang_help: "界面语言（en 或 zh）；默认使用系统区域设置",
    cli_proxy_help: "通过代理转发请求（http://、https:// 或 socks5://）",
    cli_no_proxy_help: "直接连接，忽略任何代理或系统设置",
    cmd_search_about: "搜索地点和电台",
    cmd_search_query: "要搜索的文本（例如城市、国家或电台名称）",
    cmd_search_limit: "最多显示的结果数量",
    cmd_place_about: "列出某地点的所有电台",
    cmd_place_id: "地点 id（见 `search`）",
    cmd_place_flat: "只打印电台的扁平列表（每行一个 id）",
    cmd_places_about: "列出所有注册了电台的地点",
    cmd_places_limit: "最多显示的地点数量",
    cmd_station_about: "显示电台的详细信息",
    cmd_station_id: "电台 id（见 `search` 或 `place`）",
    cmd_stream_about: "打印电台的直连音频流地址",
    cmd_stream_id: "电台 id",
    cmd_play_about: "在本地音频播放器中播放电台",
    cmd_play_id: "电台 id",
    cmd_play_player: "要使用的音频播放器可执行文件（默认使用内置播放器）",
    cmd_play_url_only: "显示音频流地址而不播放",
    cmd_geo_about: "显示 radio.garden 根据您的 IP 地址推断的地理位置",
    cmd_fav_about: "管理您的收藏电台",
    cmd_fav_list: "列出收藏电台",
    cmd_fav_add: "将电台添加到收藏",
    cmd_fav_add_id: "电台 id",
    cmd_fav_remove: "从收藏中移除电台",
    cmd_fav_remove_id: "电台 id",

    help_panel_title: "帮助",
    help_lang: "切换语言（English / 中文）",
    lang_switched: "语言：{}",
};

/// Substitute `{}` placeholders in a translated template with `Display` args.
///
/// `format!` requires a literal format string, so templates stored as
/// `&'static str` need this small runtime formatter.
#[macro_export]
macro_rules! tf {
    ($tpl:expr) => {
        ($tpl).to_string()
    };
    ($tpl:expr, $($arg:expr),+ $(,)?) => {{
        let _tpl: &str = $tpl;
        let mut _out = ::std::string::String::with_capacity(_tpl.len());
        let mut _rest = _tpl;
        $(
            if let Some(_i) = _rest.find("{}") {
                _out.push_str(&_rest[.._i]);
                _out.push_str(&::std::format!("{}", $arg));
                _rest = &_rest[_i + 2..];
            }
        )*
        _out.push_str(_rest);
        _out
    }};
}

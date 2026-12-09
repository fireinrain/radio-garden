# radio-graden

A friendly terminal client for [radio.garden](https://radio.garden/). Search,
browse and listen to thousands of live radio stations from around the world,
right from your terminal — no external media player required.

`radio-graden` ships with a built-in audio pipeline (pure Rust), so it plays
streams out of the box on macOS, Linux and Windows.

## Features

- **Search** places and stations across the radio.garden world map
- **Browse** all stations available in any place
- **Play** stations with the built-in player (MP3 / AAC / Ogg / FLAC / WAV)
- **Pause / resume** and **volume control** while listening
- **Favorites** persisted locally
- **Geo** — show the location radio.garden infers from your IP
- **Interactive TUI** with keyboard navigation and a live playback status bar
- **Bilingual UI** — switch between English and Chinese at any time (`L` key)
- **Proxy support** — `http://`, `https://`, `socks5://`, or automatic
  discovery of your system proxy / standard `http_proxy` environment variables

## Installation

### Prebuilt binaries

The quickest way is the one-line installer. It downloads the latest release
binary for your platform and installs it into `~/.local/bin`.

macOS / Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/fireinrain/radio-garden/main/scripts/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/fireinrain/radio-garden/main/scripts/install.ps1 | iex
```

Prebuilt binaries are published for:

- macOS (Apple Silicon `aarch64`, Intel `x86_64`)
- Linux (`x86_64`)
- Windows (`x86_64`)

You can also grab the archives manually from the
[releases page](https://github.com/fireinrain/radio-garden/releases).

### From source / crates.io

```sh
cargo install radio-graden
```

> On Linux, building from source requires ALSA development headers
> (`libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel` on Fedora).

## Usage

Run with no arguments to enter the interactive UI:

```sh
radio-graden
```

### Commands

```sh
radio-graden search <QUERY>       # search places and stations
radio-graden place <ID>           # list stations in a place (--flat for ids only)
radio-graden places               # list all places that have stations
radio-graden station <ID>         # show station details
radio-graden stream <ID>          # print the direct audio stream URL
radio-graden play <ID>            # play a station (built-in player by default)
radio-graden geo                  # show the location inferred from your IP
radio-graden fav list             # list favorite stations
radio-graden fav add <ID>         # add a station to favorites
radio-graden fav remove <ID>      # remove a station from favorites
```

Global flags:

```sh
--lang <en|zh>      # interface language (defaults to your system locale)
--proxy <URL>       # route requests through a proxy (http://, https://, socks5://)
--no-proxy          # connect directly, ignoring proxies and system settings
```

Example:

```sh
radio-graden search tokyo
radio-graden play --url-only <STATION_ID>
radio-graden --proxy socks5://127.0.0.1:1080 search jazz
```

### Interactive keys

| Key | Action |
| --- | --- |
| `/` or `i` | Search |
| `↑` / `↓` (or `j` / `k`) | Move selection |
| `g` / `G` | Jump to top / bottom |
| `Enter` | Open selected item |
| `Esc` / `b` / `Backspace` / `←` | Go back |
| `h` | Home |
| `o` | Browse places |
| `v` | Favorites |
| `d` | Show my geolocation |
| `p` | Play / stop the selected station |
| `Space` | Pause / resume playback |
| `+` / `-` | Volume up / down |
| `s` | Show the stream URL of the selected station |
| `f` | Toggle favorite |
| `L` | Toggle language (English / 中文) |
| `?` | Show help |
| `q` / `Ctrl-C` | Quit |

## Proxy support

`radio-graden` respects proxies in three ways, merged in this order:

1. **Command line** — `--proxy <URL>` overrides everything.
2. **Configuration** — a `proxy` entry saved in your config file.
3. **Automatic discovery** — if no explicit proxy is set, the system proxy
   (macOS network settings, Windows registry) and the standard
   `http_proxy` / `https_proxy` / `all_proxy` environment variables are used.

Supported schemes: `http://`, `https://`, `socks5://`. Use `--no-proxy` to
bypass all of the above and connect directly.

## Configuration

Preferences are stored as JSON in your platform's user data directory
(alongside `favorites.json`):

- macOS: `~/Library/Application Support/com.radio-garden.radio-graden/config.json`
- Linux: `~/.local/share/radio-graden/config.json`
- Windows: `%APPDATA%\radio-graden\config.json`

```json
{
  "lang": "en",
  "proxy": "socks5://127.0.0.1:1080"
}
```

`lang` is `en` or `zh`; `proxy` can be omitted to keep automatic discovery.

## Building from source

```sh
git clone https://github.com/fireinrain/radio-garden.git
cd radio-garden
cargo build --release
```

The workspace contains two crates:

- `radio-graden` — the terminal application (this README)
- `crates/radio-garden-api` — a typed client for the (unofficial) radio.garden
  API, published separately on crates.io as `radio-garden-api`

## License

[MIT](LICENSE)

`radio-graden` is a community project and is not affiliated with radio.garden.
//! Audio playback for a stream URL.
//!
//! The built-in backend streams the audio over HTTP (via `stream-download`)
//! and decodes/plays it with `rodio` + Symphonia, so no external program is
//! required. External command-line players remain available as a fallback.

use std::env;
use std::io::{Read, Seek};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::Stdio;

use anyhow::{Context, Result, bail};
use radio_garden_api::Proxy;
use stream_download::http::HttpStream;
use stream_download::storage::adaptive::AdaptiveStorageProvider;
use stream_download::storage::memory::MemoryStorageProvider;
use stream_download::storage::temp::TempStorageProvider;
use stream_download::{Settings, StreamDownload};
use tokio::process::Command;

/// Well-known command-line players, in order of preference (fallback only).
pub const CANDIDATES: &[&str] = &["mpv", "ffplay", "vlc", "mplayer", "mpg123"];

/// Find an executable on `PATH`.
pub fn find_executable(name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = candidate.metadata()
                    && meta.permissions().mode() & 0o111 != 0
                {
                    return Some(candidate);
                }
            }
            #[cfg(not(unix))]
            return Some(candidate);
        }
    }
    None
}

/// Pick the best available external player, or `None` when none is installed.
pub fn auto_detect() -> Option<&'static str> {
    CANDIDATES
        .iter()
        .copied()
        .find(|c| find_executable(c).is_some())
}

/// Spawn an external player for `stream_url` and wait for it to finish.
pub async fn play(program: &str, stream_url: &str) -> Result<()> {
    let exe = find_executable(program)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| program.to_string());

    let mut cmd = Command::new(&exe);
    cmd.arg(stream_url)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    if program == "mpv" {
        cmd.arg("--no-video");
    }

    let status = cmd
        .status()
        .await
        .with_context(|| format!("failed to start player `{program}`"))?;

    if !status.success() {
        bail!("player `{program}` exited with {status}");
    }
    Ok(())
}

/// A live stream being played through the built-in decoder.
///
/// Playback happens on rodio's audio thread; dropping this value stops it.
pub struct BuiltinPlayer {
    // Dropping the sink tears down the underlying OS audio stream.
    _sink: rodio::MixerDeviceSink,
    // Controls queued sounds and exposes volume/pause.
    player: rodio::Player,
}

impl BuiltinPlayer {
    /// Connect to `stream_url` and start decoding/playing it in the background.
    pub async fn open(stream_url: &str, proxy: &Proxy) -> Result<Self> {
        let reader = open_stream(stream_url, proxy).await?;

        // Opening the audio device and probing the codec are blocking, so run
        // them off the async runtime to keep the event loop responsive.
        tokio::task::spawn_blocking(move || {
            let mut sink = rodio::DeviceSinkBuilder::open_default_sink()
                .context("no audio output device is available")?;
            sink.log_on_drop(false);

            let player = rodio::Player::connect_new(sink.mixer());
            let decoder = rodio::Decoder::builder()
                .with_data(reader)
                .build()
                .map_err(|e| {
                    anyhow::anyhow!("could not decode the stream (unsupported audio format?): {e}")
                })?;
            player.append(decoder);

            Ok::<Self, anyhow::Error>(Self { _sink: sink, player })
        })
        .await
        .context("audio setup task failed")?
    }

    /// Set playback volume, clamped to `0.0..=1.0`.
    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume.clamp(0.0, 1.0));
    }

    /// Pause playback.
    pub fn pause(&self) {
        self.player.pause();
    }

    /// Resume playback.
    pub fn resume(&self) {
        self.player.play();
    }

    /// Whether playback is currently paused.
    pub fn is_paused(&self) -> bool {
        self.player.is_paused()
    }
}

/// Open a stream as a seekable reader, buffering in memory with disk spillover
/// for larger streams.
async fn open_stream(
    stream_url: &str,
    proxy: &Proxy,
) -> Result<impl Read + Seek + Send + Sync + 'static> {
    let url: reqwest::Url = stream_url.parse().context("invalid stream URL")?;
    // Build a dedicated reqwest client so the proxy configuration also applies
    // to the audio stream download, not just to API requests.
    let client = crate::proxy::build_stream_client(proxy)?;
    let stream = HttpStream::new(client, url)
        .await
        .context("failed to connect to the audio stream")?;
    let storage = AdaptiveStorageProvider::with_fixed_and_variable(
        MemoryStorageProvider,
        TempStorageProvider::new(),
        NonZeroUsize::new(512 * 1024).unwrap_or(NonZeroUsize::MIN),
    );
    let reader = StreamDownload::<
        AdaptiveStorageProvider<MemoryStorageProvider, TempStorageProvider>,
    >::from_stream(stream, storage, Settings::default())
    .await
    .context("failed to connect to the audio stream")?;
    Ok(reader)
}

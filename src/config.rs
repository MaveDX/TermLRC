use crate::cli::Cli;
use ratatui::layout::Alignment;
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const DEFAULT_CONFIG_TEMPLATE: &str = include_str!("../config.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GraphicsProtocol {
    None,
    Kitty,
    Sixel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FallbackProviderKind {
    LrcMux,
    LyricsPlus,
    LrcLib,
    KuGou,
    NetEase,
}

impl FallbackProviderKind {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "lrcmux" | "lrc_mux" | "lrc-mux" => Some(Self::LrcMux),
            "lyricsplus" | "lyrics_plus" | "lyrics-plus" | "kpoe" | "youly+" => {
                Some(Self::LyricsPlus)
            }
            "lrclib" | "lrc_lib" | "lrc-lib" => Some(Self::LrcLib),
            "kugou" | "ku_gou" | "ku-gou" => Some(Self::KuGou),
            "netease"
            | "netease_cloud_music"
            | "netease-cloud-music"
            | "neteasecloudmusic"
            | "163" => Some(Self::NetEase),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::LrcMux => "lrcmux",
            Self::LyricsPlus => "LyricsPlus",
            Self::LrcLib => "LRCLIB",
            Self::KuGou => "KuGou",
            Self::NetEase => "NetEase Cloud Music",
        }
    }

    pub fn is_secondary_cjk_provider(self) -> bool {
        matches!(self, Self::KuGou | Self::NetEase)
    }
}

/// Application settings loaded from `config.toml` (with optional CLI overrides).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub lyrics_dir: Option<String>,
    pub player: Option<String>,
    pub kitty_graphics: bool,
    pub sixel_graphics: bool,
    pub font_family: String,
    pub font_path: String,
    pub fallback_fonts: Vec<String>,
    pub font_size_active: f32,
    pub font_size_inactive: f32,
    pub pixel_line_spacing: f32,
    pub active_lyric_buffer_px: f32,
    pub inactive_lyric_buffer_px: f32,
    pub fps: u32,
    pub karaoke: bool,
    pub scroll_speed: f64,
    pub continuous_glide: bool,
    pub line_spacing: usize,
    pub active_lyric_buffer_rows: usize,
    pub offset_ms: i64,
    pub alignment: String,
    pub dim_inactive: bool,
    pub dim_past_only: bool,
    pub active_marker: String,
    pub empty_line_symbol: String,
    pub idle_symbol: String,
    #[serde(alias = "show_source", alias = "display_source")]
    pub show_lyrics_source: bool,
    pub mpris_poll_ms: u64,
    #[serde(
        alias = "blacklisted_dirs",
        alias = "disabled_dirs",
        alias = "ignore_dirs"
    )]
    pub blacklist_dirs: Vec<String>,
    #[serde(alias = "disabled_text", alias = "blacklist_text")]
    pub lyrics_disabled_text: String,
    #[serde(alias = "smart_id", alias = "smart_media_identification")]
    pub smart_identification: bool,
    pub verify_lyrics: bool,
    #[serde(alias = "rescan_invalid_lyrics")]
    pub rescan_failed_lyrics: bool,
    pub match_threshold: f64,
    pub fallback_match_threshold: f64,
    pub prefer_uncensored: bool,
    pub enable_metadata_identify: bool,
    pub save_lrc_file: bool,
    pub save_lrc_threshold: f64,
    #[serde(
        alias = "unmatched_lrc_dir",
        alias = "streamed_lrc_dir",
        alias = "fallback_lrc_dir"
    )]
    pub loose_lrc_dir: String,
    #[serde(alias = "organize_lrc")]
    pub organise_lrc: bool,
    #[serde(alias = "only_show_local_lyrics", alias = "display_local_only")]
    pub local_only_lyrics: bool,
    pub fallback_priority: Vec<String>,
    pub enable_lrcmux: bool,
    pub enable_lyricsplus: bool,
    pub enable_lrclib: bool,
    pub enable_kugou: bool,
    pub enable_netease: bool,
    pub lrcmux_api_url: String,
    pub lyricsplus_api_url: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lyrics_dir: None,
            player: None,
            kitty_graphics: true,
            sixel_graphics: false,
            font_family: String::from("Inter"),
            font_path: String::new(),
            fallback_fonts: vec![
                String::from("Noto Sans CJK"),
                String::from("IBM Plex Sans JP"),
                String::from("IBM Plex Sans SC"),
                String::from("IBM Plex Sans TC"),
                String::from("IBM Plex Sans KR"),
                String::from("WenQuanYi Zen Hei"),
                String::from("DejaVu Sans"),
                String::from("Unifont"),
            ],
            font_size_active: 25.0,
            font_size_inactive: 17.5,
            pixel_line_spacing: 25.0,
            active_lyric_buffer_px: 18.0,
            inactive_lyric_buffer_px: 10.0,
            fps: 60,
            karaoke: false,
            scroll_speed: 10.0,
            continuous_glide: false,
            line_spacing: 2,
            active_lyric_buffer_rows: 1,
            offset_ms: 0,
            alignment: String::from("left"),
            dim_inactive: true,
            dim_past_only: false,
            active_marker: String::new(),
            empty_line_symbol: String::from("♪"),
            idle_symbol: String::from("♪"),
            show_lyrics_source: true,
            mpris_poll_ms: 250,
            blacklist_dirs: Vec::new(),
            lyrics_disabled_text: String::from("Lyrics Disabled"),
            smart_identification: true,
            verify_lyrics: true,
            rescan_failed_lyrics: true,
            match_threshold: 0.62,
            fallback_match_threshold: 0.72,
            prefer_uncensored: true,
            enable_metadata_identify: true,
            save_lrc_file: true,
            save_lrc_threshold: 0.85,
            loose_lrc_dir: String::from("Loose"),
            organise_lrc: true,
            local_only_lyrics: false,
            fallback_priority: vec![
                String::from("lrcmux"),
                String::from("lyricsplus"),
                String::from("lrclib"),
                String::from("kugou"),
                String::from("netease"),
            ],
            enable_lrcmux: true,
            enable_lyricsplus: true,
            enable_lrclib: true,
            enable_kugou: true,
            enable_netease: true,
            lrcmux_api_url: String::new(),
            lyricsplus_api_url: String::new(),
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        self.fps = self.fps.clamp(15, 240);
        self.font_size_active = self.font_size_active.clamp(10.0, 120.0);
        self.font_size_inactive = self.font_size_inactive.clamp(8.0, 96.0);
        self.pixel_line_spacing = self.pixel_line_spacing.clamp(12.0, 240.0);
        self.active_lyric_buffer_px = self.active_lyric_buffer_px.clamp(2.0, 160.0);
        self.inactive_lyric_buffer_px = self.inactive_lyric_buffer_px.clamp(2.0, 120.0);
        self.scroll_speed = self.scroll_speed.clamp(0.5, 50.0);
        self.line_spacing = self.line_spacing.clamp(1, 5);
        self.active_lyric_buffer_rows = self.active_lyric_buffer_rows.clamp(0, 4);
        self.mpris_poll_ms = self.mpris_poll_ms.clamp(50, 2000);
        self.match_threshold = self.match_threshold.clamp(0.1, 0.99);
        self.fallback_match_threshold = self.fallback_match_threshold.clamp(0.1, 0.99);
        self.save_lrc_threshold = self.save_lrc_threshold.clamp(0.1, 0.99);
        if let Some(ref p) = self.player {
            if p.trim().is_empty() {
                self.player = None;
            }
        }
        self
    }

    /// Return the ordered list of enabled fallback providers according to `fallback_priority`.
    pub fn enabled_fallback_providers(&self) -> Vec<FallbackProviderKind> {
        let mut out = Vec::new();
        for name in &self.fallback_priority {
            if let Some(kind) = FallbackProviderKind::from_name(name) {
                let enabled = match kind {
                    FallbackProviderKind::LrcMux => self.enable_lrcmux,
                    FallbackProviderKind::LyricsPlus => self.enable_lyricsplus,
                    FallbackProviderKind::LrcLib => self.enable_lrclib,
                    FallbackProviderKind::KuGou => self.enable_kugou,
                    FallbackProviderKind::NetEase => self.enable_netease,
                };
                if enabled && !out.contains(&kind) {
                    out.push(kind);
                }
            }
        }
        out
    }

    pub fn graphics_protocol(&self) -> GraphicsProtocol {
        if self.sixel_graphics {
            GraphicsProtocol::Sixel
        } else if self.kitty_graphics {
            GraphicsProtocol::Kitty
        } else {
            GraphicsProtocol::None
        }
    }

    pub fn text_alignment(&self) -> Alignment {
        match self.alignment.trim().to_ascii_lowercase().as_str() {
            "left" => Alignment::Left,
            "right" => Alignment::Right,
            _ => Alignment::Center,
        }
    }

    pub fn resolved_lyrics_dir(&self, cli: &Cli) -> PathBuf {
        if let Some(ref d) = cli.dir_flag {
            return expand_tilde(d);
        }
        if let Some(ref f) = cli.folder {
            return expand_tilde(f);
        }
        if let Some(ref cfg_dir) = self.lyrics_dir {
            let trimmed = cfg_dir.trim();
            if !trimmed.is_empty() {
                return expand_tilde(&PathBuf::from(trimmed));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let music = PathBuf::from(home).join("Music");
            if music.is_dir() {
                return music;
            }
        }
        PathBuf::from(".")
    }

    pub fn apply_cli_overrides(&mut self, cli: &Cli) {
        if let Some(ref player) = cli.player {
            self.player = if player.trim().is_empty() {
                None
            } else {
                Some(player.clone())
            };
        }
        if let Some(kitty) = cli.kitty_graphics {
            self.kitty_graphics = kitty;
            if kitty && cli.sixel_graphics.is_none() {
                self.sixel_graphics = false;
            }
        }
        if let Some(sixel) = cli.sixel_graphics {
            self.sixel_graphics = sixel;
            if sixel && cli.kitty_graphics.is_none() {
                self.kitty_graphics = false;
            }
        }
        if let Some(ref font) = cli.font_path {
            if let Some(s) = font.to_str() {
                self.font_path = s.to_string();
            }
        }
        if let Some(fps) = cli.fps {
            self.fps = fps;
        }
        if let Some(offset) = cli.offset_ms {
            self.offset_ms = offset;
        }
        if let Some(spacing) = cli.line_spacing {
            self.line_spacing = spacing;
        }
        if let Some(speed) = cli.scroll_speed {
            self.scroll_speed = speed;
        }
        if let Some(glide) = cli.continuous_glide {
            self.continuous_glide = glide;
        }
        if let Some(karaoke) = cli.karaoke {
            self.karaoke = karaoke;
        }
        if let Some(save_lrc) = cli.save_lrc_file {
            self.save_lrc_file = save_lrc;
        }
        if let Some(local_only) = cli.local_only_lyrics {
            self.local_only_lyrics = local_only;
        }
        if let Some(show_src) = cli.show_lyrics_source {
            self.show_lyrics_source = show_src;
        }
        if let Some(verify) = cli.verify_lyrics {
            self.verify_lyrics = verify;
        }
        if let Some(rescan_failed) = cli.rescan_failed_lyrics {
            self.rescan_failed_lyrics = rescan_failed;
        }
        if let Some(smart_id) = cli.smart_identification {
            self.smart_identification = smart_id;
        }
        if let Some(ref loose_dir) = cli.loose_lrc_dir {
            if let Some(s) = loose_dir.to_str() {
                self.loose_lrc_dir = s.to_string();
            }
        }
        if let Some(organise) = cli.organise_lrc {
            self.organise_lrc = organise;
        }
        *self = self.clone().sanitized();
    }

    /// Resolve `loose_lrc_dir` where unmatched/streamed `.lrc` files are stored.
    /// Relative paths are resolved inside `lyrics_dir`; absolute or `~/...` paths are used directly.
    pub fn resolved_loose_lrc_dir(&self, lyrics_dir: &Path) -> Option<PathBuf> {
        let trimmed = self.loose_lrc_dir.trim();
        if trimmed.is_empty() {
            return None;
        }
        let expanded = expand_tilde(&PathBuf::from(trimmed));
        if expanded.is_absolute() {
            Some(expanded)
        } else {
            Some(lyrics_dir.join(expanded))
        }
    }

    pub fn resolved_blacklist_dirs(&self) -> Vec<PathBuf> {
        self.blacklist_dirs
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| expand_tilde(&PathBuf::from(s)))
            .collect()
    }
}

/// Manages loading and live-reloading `config.toml` while preserving any CLI overrides.
pub struct SettingsManager {
    config_paths: Vec<PathBuf>,
    last_active_path: Option<PathBuf>,
    last_mtime: Option<SystemTime>,
    last_check: Instant,
    cli: Cli,
    current: Settings,
}

impl SettingsManager {
    pub fn new(cli: Cli) -> Self {
        let config_paths = resolve_or_create_config_paths(cli.config.as_ref());
        let (last_active_path, last_mtime, mut current) =
            load_newest_config(&config_paths).unwrap_or_else(|| (None, None, Settings::default()));
        current.apply_cli_overrides(&cli);

        Self {
            config_paths,
            last_active_path,
            last_mtime,
            last_check: Instant::now(),
            cli,
            current,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.current
    }

    /// Periodically check if `config.toml` was modified on disk and reload it if so.
    /// Returns `Some(&Settings)` when the settings have changed.
    pub fn poll_reload(&mut self) -> Option<&Settings> {
        if self.last_check.elapsed() < Duration::from_millis(350) {
            return None;
        }
        self.last_check = Instant::now();

        let (newest_path, newest_mtime) = find_newest_mtime(&self.config_paths)?;
        if self.last_active_path.as_ref() == Some(&newest_path)
            && self.last_mtime == Some(newest_mtime)
        {
            return None;
        }

        // Only advance `last_mtime` once `load_settings_from_file` succeeds so atomic/partial saves retry cleanly
        let mut loaded = load_settings_from_file(&newest_path)?;
        self.last_active_path = Some(newest_path);
        self.last_mtime = Some(newest_mtime);

        loaded.apply_cli_overrides(&self.cli);
        if loaded != self.current {
            self.current = loaded;
            return Some(&self.current);
        }
        None
    }
}

fn load_settings_from_file(path: &Path) -> Option<Settings> {
    let content = fs::read_to_string(path).ok()?;
    if content.trim().is_empty() {
        return None;
    }
    let parsed: Settings = toml::from_str(&content).ok()?;
    Some(parsed.sanitized())
}

fn find_newest_mtime(paths: &[PathBuf]) -> Option<(PathBuf, SystemTime)> {
    let mut best: Option<(PathBuf, SystemTime)> = None;
    for p in paths {
        if let Ok(mtime) = fs::metadata(p).and_then(|m| m.modified()) {
            let is_newer = match &best {
                None => true,
                Some((_, prev_t)) => mtime > *prev_t,
            };
            if is_newer {
                best = Some((p.clone(), mtime));
            }
        }
    }
    best
}

fn load_newest_config(paths: &[PathBuf]) -> Option<(Option<PathBuf>, Option<SystemTime>, Settings)> {
    let (newest_path, newest_mtime) = find_newest_mtime(paths)?;
    let settings = load_settings_from_file(&newest_path)?;
    Some((Some(newest_path), Some(newest_mtime), settings))
}

fn resolve_or_create_config_paths(custom: Option<&PathBuf>) -> Vec<PathBuf> {
    if let Some(p) = custom {
        return vec![expand_tilde(p)];
    }

    let mut paths = Vec::new();
    let local = PathBuf::from("config.toml");
    if local.is_file() {
        paths.push(local);
    }

    if let Ok(xdg_dir) = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
    {
        let user_cfg = xdg_dir.join("termlrc").join("config.toml");
        if !user_cfg.exists() && paths.is_empty() {
            if let Some(parent) = user_cfg.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&user_cfg, DEFAULT_CONFIG_TEMPLATE);
        }
        if user_cfg.is_file() {
            paths.push(user_cfg);
        }
    }

    paths
}

pub fn data_cache_file_path() -> Option<PathBuf> {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .ok()?;
    let dir = base.join("termlrc");
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("lyrics_cache.json"))
}

pub fn expand_tilde(path: &PathBuf) -> PathBuf {
    if let Some(s) = path.to_str() {
        if s == "~" {
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home);
            }
        } else if let Some(rest) = s.strip_prefix("~/") {
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home).join(rest);
            }
        }
    }
    path.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_default_config_template() {
        let parsed: Settings =
            toml::from_str(DEFAULT_CONFIG_TEMPLATE).expect("Default config.toml must be valid TOML");
        let s = parsed.sanitized();
        assert!((15..=240).contains(&s.fps));
        assert!((1..=5).contains(&s.line_spacing));

        let mut custom = Settings::default();
        custom.fallback_priority = vec![
            String::from("lrcmux"),
            String::from("lyricsplus"),
            String::from("lrclib"),
            String::from("kugou"),
        ];
        custom.enable_lrcmux = true;
        custom.enable_lyricsplus = false;
        custom.enable_lrclib = true;
        custom.enable_kugou = true;
        assert_eq!(
            custom.enabled_fallback_providers(),
            vec![
                FallbackProviderKind::LrcMux,
                FallbackProviderKind::LrcLib,
                FallbackProviderKind::KuGou,
            ]
        );
    }

    #[test]
    fn test_graphics_protocol_resolution() {
        let mut s = Settings::default();
        assert_eq!(s.graphics_protocol(), GraphicsProtocol::Kitty);

        s.sixel_graphics = true;
        assert_eq!(s.graphics_protocol(), GraphicsProtocol::Sixel);

        s.kitty_graphics = false;
        assert_eq!(s.graphics_protocol(), GraphicsProtocol::Sixel);

        s.sixel_graphics = false;
        assert_eq!(s.graphics_protocol(), GraphicsProtocol::None);
    }
}

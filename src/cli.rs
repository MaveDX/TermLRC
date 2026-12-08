use clap::Parser;
use std::path::PathBuf;

/// Pure synced-lyrics terminal showcase with Kitty pixel-level scrolling, MPRIS song detection, and recursive LRC search.
#[derive(Parser, Debug, Clone)]
#[command(name = "termlrc", version, about, long_about = None)]
pub struct Cli {
    /// Path to the folder containing LRC files (searched recursively).
    /// Overrides `lyrics_dir` in config.toml.
    #[arg(value_name = "LYRICS_DIR", env = "TERMLRC_DIR")]
    pub folder: Option<PathBuf>,

    /// Alternative flag to specify the folder containing LRC files.
    #[arg(short = 'd', long = "dir", value_name = "DIR")]
    pub dir_flag: Option<PathBuf>,

    /// Path to a custom config.toml settings file.
    #[arg(short = 'c', long = "config", value_name = "FILE", env = "TERMLRC_CONFIG")]
    pub config: Option<PathBuf>,

    /// Preferred MPRIS media player bus name fragment (e.g., "spotify", "mpd", "vlc").
    #[arg(short = 'p', long = "player", value_name = "PLAYER")]
    pub player: Option<String>,

    /// Enable or disable Kitty Graphics Protocol pixel-scrolling mode (overrides config.toml).
    #[arg(long = "kitty")]
    pub kitty_graphics: Option<bool>,

    /// Enable or disable Sixel graphics pixel-scrolling mode (overrides config.toml).
    #[arg(long = "sixel")]
    pub sixel_graphics: Option<bool>,

    /// Path to a custom .ttf or .otf font file for pixel graphics mode (overrides config.toml).
    #[arg(long = "font", value_name = "FONT_PATH")]
    pub font_path: Option<PathBuf>,

    /// Target frame rate for smooth scrolling and animations (overrides config.toml).
    #[arg(long = "fps")]
    pub fps: Option<u32>,

    /// Initial lyric timing offset in milliseconds (overrides config.toml).
    #[arg(short = 'o', long = "offset")]
    pub offset_ms: Option<i64>,

    /// Vertical line spacing (number of rows per lyric entry, 1..=5, overrides config.toml).
    #[arg(short = 's', long = "spacing")]
    pub line_spacing: Option<usize>,

    /// Smooth scroll damping speed (higher = snappier, lower = softer glide, overrides config.toml).
    #[arg(long = "scroll-speed")]
    pub scroll_speed: Option<f64>,

    /// Enable or disable continuous vertical glide (overrides config.toml).
    #[arg(short = 'g', long = "glide")]
    pub continuous_glide: Option<bool>,

    /// Enable or disable karaoke-style highlight sweep (overrides config.toml).
    #[arg(short = 'k', long = "karaoke")]
    pub karaoke: Option<bool>,

    /// Save fetched remote lyrics as a `.lrc` sidecar file next to the matching local song file (overrides config.toml).
    #[arg(long = "save-lrc-file", alias = "save-sidecar")]
    pub save_lrc_file: Option<bool>,

    /// Only display lyrics that exist as or have been downloaded to a local `.lrc` file (overrides config.toml).
    #[arg(long = "local-only", alias = "local-only-lyrics")]
    pub local_only_lyrics: Option<bool>,

    /// Show where the lyrics for each song are sourced from above the lyrics (overrides config.toml).
    #[arg(long = "show-source", alias = "show-lyrics-source")]
    pub show_lyrics_source: Option<bool>,

    /// Enable or disable lyrics verification against credit-only/non-lyric placeholders (overrides config.toml).
    #[arg(long = "verify-lyrics")]
    pub verify_lyrics: Option<bool>,

    /// Automatically rescan remote providers when a local `.lrc` file fails lyrics verification (overrides config.toml).
    #[arg(long = "rescan-failed", alias = "rescan-failed-lyrics")]
    pub rescan_failed_lyrics: Option<bool>,

    /// Enable or disable Smart Identification of instrumental/non-lyric media via metadata and folder names (overrides config.toml).
    #[arg(long = "smart-identification", alias = "smart-id")]
    pub smart_identification: Option<bool>,

    /// Directory where fetched `.lrc` files without a matching local audio file are stored (overrides config.toml).
    #[arg(long = "loose-lrc-dir", value_name = "DIR")]
    pub loose_lrc_dir: Option<PathBuf>,

    /// Organise unmatched `.lrc` files in `loose_lrc_dir` into an `<Artist>/<Album>/<Track>.lrc` hierarchy (overrides config.toml).
    #[arg(long = "organise-lrc", alias = "organize-lrc")]
    pub organise_lrc: Option<bool>,
}

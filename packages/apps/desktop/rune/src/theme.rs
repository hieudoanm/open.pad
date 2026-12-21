//! The Linear-inspired theme, built through rune-kit's palette seed.

use rune::{Color, color::hex};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

pub const ACCENT: &str = "#eb5757";
pub const DARK_BG: &str = "#08090a";
pub const DARK_FG: &str = "#f7f8f8";
pub const LIGHT_BG: &str = "#f7f8f8";
pub const LIGHT_FG: &str = "#17181a";

fn color(value: &str, fallback: Color) -> Color {
    hex(value).unwrap_or(fallback)
}

pub fn linear_kit(dark: bool) -> Kit {
    let (bg, fg) = if dark {
        (DARK_BG, DARK_FG)
    } else {
        (LIGHT_BG, LIGHT_FG)
    };
    let seed = PaletteSeed {
        bg: color(bg, Color::BLACK),
        fg: color(fg, Color::WHITE),
        accent: color(ACCENT, Color::WHITE),
    };
    Kit::from_palette_focus(seed, PaletteFocus::Accent)
}

pub fn accent() -> Color {
    color(ACCENT, Color::WHITE)
}

pub fn success() -> Color {
    color("#4cb782", Color::WHITE)
}

pub fn warning() -> Color {
    color("#f2c94c", Color::WHITE)
}

pub fn danger() -> Color {
    color("#eb5757", Color::WHITE)
}

/// Warm amber used for brightness zones in the trackpad visual.
pub fn amber() -> Color {
    color("#e8a33d", Color::WHITE)
}

/// Cool blue of the volume touch areas (left/right edges) — in the trackpad
/// visual, the HUD bezel, and every piece of copy that means volume.
pub fn volume_zone() -> Color {
    color("#3b82f6", Color::WHITE)
}

/// Warm red of the brightness touch areas (top/bottom edges).
pub fn brightness_zone() -> Color {
    color("#eb5757", Color::WHITE)
}

pub fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

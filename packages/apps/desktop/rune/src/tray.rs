//! The menu-bar presence: two adjacent status items — a native speaker icon
//! with the live volume percentage and a native sun icon with the live
//! brightness percentage, mirroring how macOS's own Control Center modules
//! look. Rune marshals every tray mutation onto the main run loop internally,
//! so the worker thread can push title updates directly.

use std::sync::Arc;

use rune::{Tray, TrayIcon, TrayItem, TraySpec};

/// Both icons are SF Symbols rendered to 64x64 raw RGBA bitmaps at dev time
/// by `scripts/render-tray-icons.swift` — `speaker.wave.2.fill` and
/// `sun.max.fill` are the exact glyphs macOS itself uses for volume and
/// brightness — and embedded. Marked as template images so the menu bar
/// tints them flat white/black with the theme, like native status items.
fn bitmap_icon(bytes: &[u8]) -> TrayIcon {
    TrayIcon::rgba(64, 64, bytes.to_vec()).template(true)
}

pub fn speaker_icon() -> TrayIcon {
    bitmap_icon(include_bytes!("../assets/speaker.rgba"))
}

pub fn sun_icon() -> TrayIcon {
    bitmap_icon(include_bytes!("../assets/sun.rgba"))
}

/// The pair of status items the worker pushes level updates into.
pub struct Trays {
    pub volume: Arc<Tray>,
    pub brightness: Arc<Tray>,
}

/// A tray title is just the percentage — the icon beside it carries the
/// meaning. `--` for a parameter the system did not report.
pub fn percent_title(value: Option<f32>) -> String {
    value.map_or("--".to_string(), |v| format!("{:.0}%", v * 100.0))
}

fn menu() -> Vec<TrayItem> {
    vec![
        TrayItem::action("open", "Open OpenPad"),
        TrayItem::Separator,
        TrayItem::action("quit", "Quit OpenPad"),
    ]
}

pub fn volume_spec() -> TraySpec {
    TraySpec::new("com.openpad.tray.volume", "", speaker_icon())
        .tooltip("OpenPad — volume (trackpad side edges)")
        .menu(menu())
}

pub fn brightness_spec() -> TraySpec {
    TraySpec::new("com.openpad.tray.brightness", "", sun_icon())
        .tooltip("OpenPad — brightness (trackpad top/bottom edges)")
        .menu(menu())
}

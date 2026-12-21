//! The menu-bar tray: a template dial icon plus a live title carrying the
//! current volume and brightness levels, so a glance at the menu bar shows
//! where both dials sit. Rune marshals every tray mutation onto the main run
//! loop internally, so the worker thread can push title updates directly.

use rune::{TrayIcon, TrayItem, TraySpec};

/// The dial glyph: a ring with a marker dot at two o'clock, drawn as a
/// macOS template image so it tints with the menu bar theme.
pub fn dial_icon() -> TrayIcon {
    const SIZE: u32 = 44;
    let center = (SIZE as f32 - 1.0) * 0.5;
    let ink = [240u8, 240, 240];
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring = (1.8 - (dist - 13.0).abs()).clamp(0.0, 1.0);
            // marker dot at two o'clock on the ring
            let mx = center + 9.2;
            let my = center - 9.2;
            let mdist = ((x as f32 - mx).powi(2) + (y as f32 - my).powi(2)).sqrt();
            let dot = (3.8 - mdist).clamp(0.0, 1.0);
            #[allow(clippy::cast_sign_loss)]
            let alpha = (ring.max(dot) * 255.0).round() as u8;
            let idx = ((y * SIZE + x) * 4) as usize;
            pixels[idx..idx + 4].copy_from_slice(&[ink[0], ink[1], ink[2], alpha]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, pixels).template(true)
}

/// The compact level readout beside the icon: `🔊 42% ☀ 65%`, `--` for a
/// parameter the system did not report.
pub fn levels_title(volume: Option<f32>, brightness: Option<f32>) -> String {
    fn percent(value: Option<f32>) -> String {
        value.map_or("--".to_string(), |v| format!("{:.0}%", v * 100.0))
    }
    format!(
        "\u{1f50a}\u{fe0e} {} \u{2600}\u{fe0e} {}",
        percent(volume),
        percent(brightness)
    )
}

pub fn spec() -> TraySpec {
    TraySpec::new("com.openpad.tray", "", dial_icon())
        .tooltip("OpenPad — trackpad edge dials")
        .menu(vec![
            TrayItem::action("open", "Open OpenPad"),
            TrayItem::Separator,
            TrayItem::action("quit", "Quit OpenPad"),
        ])
}

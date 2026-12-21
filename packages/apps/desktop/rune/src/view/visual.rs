//! The live trackpad visual: edge zones in volume/brightness colors, live
//! touch dots, drawn in a fixed coordinate space whose height follows the
//! physical aspect ratio of the real trackpad surface.

use rune::{Color, El, Shape, canvas, col, el, row, text};
use rune_kit::Kit;

use super::super::engine::Edge;
use super::super::state::State;
use super::super::theme;

/// The visual's coordinate space width; height derives from the pad ratio.
const VW: f32 = 100.0;

fn circle(shape: Shape, cx: f32, cy: f32, r: f32, color: Color) -> Shape {
    let points: Vec<[f32; 2]> = (0..20)
        .map(|i| {
            let angle = i as f32 / 20.0 * std::f32::consts::TAU;
            [cx + r * angle.cos(), cy + r * angle.sin()]
        })
        .collect();
    shape.fill(points, color)
}

fn zone_fills(s: &State, k: &Kit) -> (Color, Color, Color, Color) {
    let volume = theme::with_alpha(theme::volume_zone(), 0.30);
    let volume_lit = theme::with_alpha(theme::volume_zone(), 0.65);
    let bright = theme::with_alpha(theme::brightness_zone(), 0.28);
    let bright_lit = theme::with_alpha(theme::brightness_zone(), 0.62);
    let disabled = theme::with_alpha(k.c.text_faint, 0.10);
    let edge_of = |edge: Edge| s.gesture_edge == Some(edge);
    let pick = |edge: Edge, normal: Color, lit: Color| {
        if edge_of(edge) { lit } else { normal }
    };
    let (left_fill, right_fill) = if s.config.volume_edges {
        (
            pick(Edge::Left, volume, volume_lit),
            pick(Edge::Right, volume, volume_lit),
        )
    } else {
        (disabled, disabled)
    };
    let (top_fill, bottom_fill) = if s.config.brightness_edges {
        (
            pick(Edge::Top, bright, bright_lit),
            pick(Edge::Bottom, bright, bright_lit),
        )
    } else {
        (disabled, disabled)
    };
    (left_fill, right_fill, top_fill, bottom_fill)
}

fn touch_dots(mut shape: Shape, s: &State, k: &Kit, vh: f32) -> Shape {
    for touch in &s.touches {
        if !touch.x.is_finite() || !touch.y.is_finite() {
            continue;
        }
        let cx = touch.x.clamp(0.0, 1.0) * VW;
        let cy = (1.0 - touch.y.clamp(0.0, 1.0)) * vh;
        let dot = match s.gesture_edge {
            Some(edge) if edge.is_volume() => theme::volume_zone(),
            Some(_) => theme::brightness_zone(),
            None => theme::with_alpha(k.c.text_base, 0.85),
        };
        shape = circle(shape, cx, cy, 2.1, dot);
        shape = circle(shape, cx, cy, 3.4, theme::with_alpha(dot, 0.25));
    }
    shape
}

fn zone_labels(k: &Kit) -> El {
    row()
        .w_full()
        .px(4.0)
        .child(
            text("vol")
                .font(k.ty.caption())
                .color(theme::with_alpha(theme::volume_zone(), 0.9)),
        )
        .child(el().grow(1.0))
        .child(
            text("brightness")
                .font(k.ty.caption())
                .color(theme::with_alpha(theme::brightness_zone(), 0.95)),
        )
        .child(el().grow(1.0))
        .child(
            text("vol")
                .font(k.ty.caption())
                .color(theme::with_alpha(theme::volume_zone(), 0.9)),
        )
}

// Cohesive painter routine — splitting it would hurt readability more than the length does.
#[allow(clippy::too_many_lines)]
pub(super) fn trackpad_visual(s: &State, k: &Kit) -> El {
    let ratio = s.pad_ratio;
    let vh = VW / ratio;
    let margin = s.config.edge_margin;
    let mx = margin * VW;
    let my = margin * vh;
    let (left_fill, right_fill, top_fill, bottom_fill) = zone_fills(s, k);

    let mut shape = Shape::new().rounded_rect(
        [0.0, 0.0, VW, vh],
        7.0,
        theme::with_alpha(k.c.text_base, 0.045),
    );
    // edge zones: engine y grows upward, so pad-top is visual y=0
    shape = shape
        .rounded_rect([1.2, 1.2, mx - 1.2, vh - 2.4], 3.0, left_fill)
        .rounded_rect([VW - mx, 1.2, mx - 1.2, vh - 2.4], 3.0, right_fill)
        .rounded_rect(
            [mx + 1.5, 1.2, VW - 2.0 * mx - 3.0, my - 1.2],
            2.5,
            top_fill,
        )
        .rounded_rect(
            [mx + 1.5, vh - my, VW - 2.0 * mx - 3.0, my - 1.2],
            2.5,
            bottom_fill,
        );
    let shape = touch_dots(shape, s, k, vh);

    col().w_full().gap(6.0).child(zone_labels(k)).child(
        canvas(shape.view_box(VW, vh))
            .key("trackpad")
            .w_full()
            .aspect_ratio(ratio)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0),
    )
}

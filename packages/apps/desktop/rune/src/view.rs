//! The single config screen: live trackpad visual, every control, and status.

use rune::{Color, El, Shape, canvas, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit, SegmentedControl, Slider, Switch};

use crate::config::ChannelMode;
use crate::engine::Edge;
use crate::state::{CaptureStatus, State, commit_config};
use crate::theme;

/// The `PiHandSwipeLeft` phosphor glyph (256 × 256 SVG path data) — the same
/// mark as the branding in `assets/branding/svg/logo.svg`.
const HAND_SWIPE_PATH: &str = "M216,140v36c0,25.59-8.49,42.85-8.85,43.58A8,8,0,0,1,200,224a7.9,7.9,0,0,1-3.57-.85,8,8,0,0,1-3.58-10.73c.06-.12,7.16-14.81,7.16-36.42V140a12,12,0,0,0-24,0v4a8,8,0,0,1-16,0V124a12,12,0,0,0-24,0v12a8,8,0,0,1-16,0V68a12,12,0,0,0-24,0V176a8,8,0,0,1-14.79,4.23l-18.68-30-.14-.23A12,12,0,1,0,41.6,162L70.89,212A8,8,0,1,1,57.08,220l-29.32-50a28,28,0,0,1,48.41-28.17L80,148V68a28,28,0,0,1,56,0V98.7a28,28,0,0,1,38.65,16.69A28,28,0,0,1,216,140Zm32-92H195.31l18.34-18.34a8,8,0,0,0-11.31-11.32l-32,32a8,8,0,0,0,0,11.32l32,32a8,8,0,0,0,11.31-11.32L195.31,64H248a8,8,0,0,0,0-16Z";

/// Dark ink of the brand mark (`#0A0A0A` in the logo).
const MARK_INK: Color = Color {
    r: 0.039,
    g: 0.039,
    b: 0.039,
    a: 1.0,
};

// The visual's coordinate space: 100 units wide, y pointing down; the height
// follows the physical aspect ratio of the real trackpad surface.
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

// Cohesive painter routine — splitting it would hurt readability more than the length does.
#[allow(clippy::too_many_lines)]
fn trackpad_visual(s: &State, k: &Kit) -> El {
    let ratio = s.pad_ratio;
    let vh = VW / ratio;
    let margin = s.config.edge_margin;
    let mx = margin * VW;
    let my = margin * vh;
    let volume = theme::with_alpha(theme::volume_zone(), 0.30);
    let volume_lit = theme::with_alpha(theme::volume_zone(), 0.65);
    let bright = theme::with_alpha(theme::brightness_zone(), 0.28);
    let bright_lit = theme::with_alpha(theme::brightness_zone(), 0.62);
    let disabled = theme::with_alpha(k.c.text_faint, 0.10);

    let mut shape = Shape::new().rounded_rect(
        [0.0, 0.0, VW, vh],
        7.0,
        theme::with_alpha(k.c.text_base, 0.045),
    );

    // edge zones: engine y grows upward, so pad-top is visual y=0
    let edge_of = |edge: Edge| s.gesture_edge == Some(edge);
    let (left_fill, right_fill) = if s.config.volume_edges {
        (
            if edge_of(Edge::Left) {
                volume_lit
            } else {
                volume
            },
            if edge_of(Edge::Right) {
                volume_lit
            } else {
                volume
            },
        )
    } else {
        (disabled, disabled)
    };
    let (top_fill, bottom_fill) = if s.config.brightness_edges {
        (
            if edge_of(Edge::Top) {
                bright_lit
            } else {
                bright
            },
            if edge_of(Edge::Bottom) {
                bright_lit
            } else {
                bright
            },
        )
    } else {
        (disabled, disabled)
    };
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

    // live touch dots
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

    let labels = row()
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
        );

    col().w_full().gap(6.0).child(labels).child(
        canvas(shape.view_box(VW, vh))
            .key("trackpad")
            .w_full()
            .aspect_ratio(ratio)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0),
    )
}

fn status_line(s: &State, k: &Kit) -> El {
    let (label, color) = match &s.capture {
        CaptureStatus::Starting => ("capture starting…".to_string(), k.c.text_muted),
        CaptureStatus::Running { devices } => (
            format!("capture live · {devices} device(s)"),
            theme::success(),
        ),
        CaptureStatus::Failed(reason) => {
            (format!("capture unavailable: {reason}"), theme::danger())
        }
    };
    let output = if s.output_name.is_empty() {
        String::new()
    } else if s.headphones {
        format!("{} · headphones (per-channel)", s.output_name)
    } else {
        format!("{} · speakers", s.output_name)
    };
    let mut bar = row()
        .w_full()
        .items_center()
        .gap(14.0)
        .child(text(label).font(k.ty.caption()).color(color));
    if !output.is_empty() {
        bar = bar.child(
            text(output)
                .font(k.ty.caption())
                .color(k.c.text_muted)
                .truncate(),
        );
    }
    bar.child(el().grow(1.0)).child(
        text(if s.last_action.is_empty() {
            "slide along an edge to adjust"
        } else {
            &s.last_action
        })
        .font(k.ty.caption())
        .color(if s.last_action.is_empty() {
            k.c.text_faint
        } else {
            k.c.text_base
        }),
    )
}

fn toggle_row(
    k: &Kit,
    key: &'static str,
    title: &'static str,
    desc: &'static str,
    on: bool,
    flip: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(
            col()
                .gap(1.0)
                .child(text(title).font(k.ty.small_medium).color(k.c.text_base))
                .child(
                    text(desc)
                        .font(k.ty.caption())
                        .color(k.c.text_faint)
                        .truncate(),
                )
                .grow(1.0)
                .flex_basis(0.0),
        )
        .child(
            Switch::new(on)
                .label(title)
                .hide_label()
                .on_toggle(move |s: &mut State| {
                    flip(s);
                    commit_config(s, true);
                })
                .build(k)
                .key(key),
        )
}

fn controls(s: &State, k: &Kit) -> Vec<El> {
    let margin = Slider::new("edge-margin", s.config.edge_margin)
        .range(0.05..=0.30)
        .step(0.01)
        .label("Edge margin")
        .value_text(format!("{:.0}%", s.config.edge_margin * 100.0))
        .width(240.0)
        .on_change(|s: &mut State, value, done| {
            s.config.edge_margin = value;
            commit_config(s, done);
        })
        .build(k);
    let sensitivity = Slider::new("sensitivity", s.config.sensitivity)
        .range(0.25..=4.0)
        .step(0.05)
        .label("Sensitivity")
        .value_text(format!("{:.2}×", s.config.sensitivity))
        .width(240.0)
        .on_change(|s: &mut State, value, done| {
            s.config.sensitivity = value;
            commit_config(s, done);
        })
        .build(k);

    let modes = ["Auto", "Always", "Never"];
    let selected = match s.config.channel_mode {
        ChannelMode::Auto => 0,
        ChannelMode::Always => 1,
        ChannelMode::Never => 2,
    };
    let segmented = SegmentedControl::new(&modes, Some(selected))
        .label("Per-channel volume")
        .on_pick(|s: &mut State, index, _tx| {
            s.config.channel_mode = match index {
                1 => ChannelMode::Always,
                2 => ChannelMode::Never,
                _ => ChannelMode::Auto,
            };
            commit_config(s, true);
        })
        .build(k)
        .key("channel-mode");

    vec![
        text("Controls").font(k.ty.body_medium).color(k.c.text_base),
        toggle_row(
            k,
            "volume-edges",
            "Volume edges",
            "Vertical slides on the left/right edges",
            s.config.volume_edges,
            |s| {
                s.config.volume_edges = !s.config.volume_edges;
            },
        ),
        toggle_row(
            k,
            "brightness-edges",
            "Brightness edges",
            "Horizontal slides on the top/bottom edges",
            s.config.brightness_edges,
            |s| {
                s.config.brightness_edges = !s.config.brightness_edges;
            },
        ),
        el().h(4.0),
        margin,
        sensitivity,
        el().h(4.0),
        col()
            .w_full()
            .gap(6.0)
            .child(
                text("Per-channel volume")
                    .font(k.ty.small_medium)
                    .color(k.c.text_base),
            )
            .child(
                text("Auto follows headphone output")
                    .font(k.ty.caption())
                    .color(k.c.text_faint),
            )
            .child(segmented),
        el().h(4.0),
        toggle_row(
            k,
            "invert",
            "Invert direction",
            "Reverse both dial directions",
            s.config.invert_direction,
            |s| {
                s.config.invert_direction = !s.config.invert_direction;
            },
        ),
    ]
}

fn header(s: &State, k: &Kit) -> El {
    // Brand mark: the phosphor hand-swipe glyph in dark ink on a light badge,
    // matching `assets/branding/svg/logo.svg`. The canvas element supplies the
    // padding — the glyph itself is drawn in its native 256-space.
    let glyph = Shape::new().fill_svg(HAND_SWIPE_PATH, MARK_INK);
    let mark = col()
        .size(30.0, 30.0)
        .center()
        .fill(Color::WHITE)
        .radius(7.0)
        .child(
            canvas(glyph.view_box(256.0, 256.0))
                .key("mark")
                .size(21.0, 21.0),
        );

    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(mark)
        .child(
            col()
                .gap(1.0)
                .child(text("OpenPad").font(k.ty.body_medium).color(k.c.text_base))
                .child(
                    text("trackpad edges as volume & brightness dials")
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        )
        .child(el().grow(1.0))
        .child(
            text(if s.config.enabled {
                "enabled"
            } else {
                "paused"
            })
            .font(k.ty.caption())
            .color(if s.config.enabled {
                theme::success()
            } else {
                k.c.text_faint
            }),
        )
        .child(
            Switch::new(s.config.enabled)
                .label("OpenPad enabled")
                .hide_label()
                .on_toggle(|s: &mut State| {
                    s.config.enabled = !s.config.enabled;
                    commit_config(s, true);
                })
                .build(k)
                .key("master"),
        )
}

fn footer(s: &State, k: &Kit) -> El {
    let mut bar = row().w_full().items_center().gap(12.0);
    if !s.control_error.is_empty() {
        bar = bar.child(
            text(format!("control error: {}", s.control_error))
                .font(k.ty.caption())
                .color(theme::danger())
                .truncate(),
        );
    } else if !s.save_error.is_empty() {
        bar = bar.child(
            text(format!("config save failed: {}", s.save_error))
                .font(k.ty.caption())
                .color(theme::warning())
                .truncate(),
        );
    } else {
        bar = bar.child(
            text("gestures never start in the middle — normal trackpad use is untouched")
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .truncate(),
        );
    }
    bar.child(el().grow(1.0)).child(
        Button::new("Reset defaults")
            .variant(ButtonVariant::Ghost)
            .on_press(|s: &mut State, _tx: &mut rune::Tx| {
                s.config = crate::config::Config::default();
                commit_config(s, true);
            })
            .build(k)
            .key("reset"),
    )
}

pub fn view(s: &State, k: &Kit) -> El {
    let visual_column = col()
        .gap(10.0)
        .child(trackpad_visual(s, k))
        .child(status_line(s, k))
        .grow(1.0)
        .flex_basis(0.0);

    let control_column = col().w(360.0).gap(10.0).children(controls(s, k));

    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .px(20.0)
        .py(16.0)
        .gap(16.0)
        .child(el().h(14.0))
        .child(header(s, k))
        .child(
            row()
                .w_full()
                .gap(18.0)
                .child(visual_column)
                .child(control_column)
                .grow(1.0)
                .flex_basis(0.0),
        )
        .child(footer(s, k))
}

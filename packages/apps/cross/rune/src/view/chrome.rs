//! Window chrome: the header (brand mark, master enable switch) and the
//! footer (error surfacing, reset-to-defaults).

use rune::{Color, El, Shape, canvas, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit, Switch};

use super::super::state::{State, commit_config};
use super::super::theme;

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

fn brand_mark() -> El {
    // The phosphor hand-swipe glyph in dark ink on a light badge, matching
    // `assets/branding/svg/logo.svg`. The canvas element supplies the
    // padding — the glyph itself is drawn in its native 256-space.
    let glyph = Shape::new().fill_svg(HAND_SWIPE_PATH, MARK_INK);
    col()
        .size(30.0, 30.0)
        .center()
        .fill(Color::WHITE)
        .radius(7.0)
        .child(
            canvas(glyph.view_box(256.0, 256.0))
                .key("mark")
                .size(21.0, 21.0),
        )
}

pub(super) fn header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(brand_mark())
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
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(rune_kit::ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k),
        )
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

pub(super) fn footer(s: &State, k: &Kit) -> El {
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

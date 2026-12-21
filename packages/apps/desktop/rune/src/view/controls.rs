//! The control column: edge toggles, margin/sensitivity sliders, per-channel
//! mode picker and the direction invert — every change commits the config.

use rune::{El, col, el, row, text};
use rune_kit::{Kit, SegmentedControl, Slider, Switch};

use super::super::config::ChannelMode;
use super::super::state::{State, commit_config};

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

struct SliderSpec {
    key: &'static str,
    title: &'static str,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    value: f32,
    value_text: String,
}

fn slider_block(spec: SliderSpec, k: &Kit, apply: impl Fn(&mut State, f32) + 'static) -> El {
    let slider = Slider::new(spec.key, spec.value)
        .range(spec.range)
        .step(spec.step)
        .label(spec.title)
        .hide_label()
        .value_text(spec.value_text.clone())
        .width(240.0)
        .on_change(move |s: &mut State, value, done| {
            apply(s, value);
            commit_config(s, done);
        })
        .build(k);
    col()
        .w_full()
        .gap(4.0)
        .child(
            row()
                .w_full()
                .items_end()
                .child(
                    text(spec.title)
                        .font(k.ty.small_medium)
                        .color(k.c.text_base),
                )
                .child(el().grow(1.0))
                .child(
                    text(spec.value_text)
                        .font(k.ty.caption())
                        .color(k.c.text_muted),
                ),
        )
        .child(slider)
}

fn sliders(s: &State, k: &Kit) -> Vec<El> {
    vec![
        slider_block(
            SliderSpec {
                key: "edge-margin",
                title: "Edge margin",
                range: 0.05..=0.30,
                step: 0.01,
                value: s.config.edge_margin,
                value_text: format!("{:.0}%", s.config.edge_margin * 100.0),
            },
            k,
            |s, value| s.config.edge_margin = value,
        ),
        slider_block(
            SliderSpec {
                key: "sensitivity",
                title: "Sensitivity",
                range: 0.25..=4.0,
                step: 0.05,
                value: s.config.sensitivity,
                value_text: format!("{:.2}×", s.config.sensitivity),
            },
            k,
            |s, value| s.config.sensitivity = value,
        ),
    ]
}

fn channel_mode(s: &State, k: &Kit) -> El {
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
        .child(segmented)
}

pub(super) fn controls(s: &State, k: &Kit) -> Vec<El> {
    let mut items = vec![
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
    ];
    items.extend(sliders(s, k));
    items.extend([
        el().h(4.0),
        channel_mode(s, k),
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
    ]);
    items
}

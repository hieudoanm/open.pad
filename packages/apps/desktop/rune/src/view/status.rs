//! The status line under the trackpad visual: capture state, output device,
//! and the last applied adjustment.

use rune::{El, el, row, text};
use rune_kit::Kit;

use super::super::state::{CaptureStatus, State};
use super::super::theme;

fn capture_label(s: &State, k: &Kit) -> (String, rune::Color) {
    match &s.capture {
        CaptureStatus::Starting => ("capture starting…".to_string(), k.c.text_muted),
        CaptureStatus::Running { devices } => (
            format!("capture live · {devices} device(s)"),
            theme::success(),
        ),
        CaptureStatus::Failed(reason) => {
            (format!("capture unavailable: {reason}"), theme::danger())
        }
    }
}

fn output_label(s: &State) -> String {
    if s.output_name.is_empty() {
        String::new()
    } else if s.headphones {
        format!("{} · headphones (per-channel)", s.output_name)
    } else {
        format!("{} · speakers", s.output_name)
    }
}

pub(super) fn status_line(s: &State, k: &Kit) -> El {
    let (label, color) = capture_label(s, k);
    let output = output_label(s);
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

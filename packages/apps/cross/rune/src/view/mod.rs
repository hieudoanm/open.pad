//! The single config screen: live trackpad visual, every control, and status.

use rune::{El, col, row};
use rune_kit::Kit;

use crate::state::State;

mod chrome;
mod controls;
mod status;
mod visual;

pub fn view(s: &State, k: &Kit) -> El {
    let visual_column = col()
        .gap(10.0)
        .child(visual::trackpad_visual(s, k))
        .child(status::status_line(s, k))
        .grow(1.0)
        .flex_basis(0.0);

    let control_column = col().w(360.0).gap(10.0).children(controls::controls(s, k));

    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .px(20.0)
        .py(16.0)
        .gap(16.0)
        .child(rune::el().h(14.0))
        .child(chrome::header(s, k))
        .child(
            row()
                .w_full()
                .gap(18.0)
                .child(visual_column)
                .child(control_column)
                .grow(1.0)
                .flex_basis(0.0),
        )
        .child(chrome::footer(s, k))
}

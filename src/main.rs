#![forbid(unsafe_code)]

mod state;
mod ui;

use rune::tok;
use rune::{App, AppSpec, Cx, El, Titlebar, col, el, row, text};
use state::State;
use ui::dropzone::dropzone;

const HEIGHT: f32 = 32.0;

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let insets = cx.chrome_insets();
    let titlebar = row()
        .key("titlebar")
        .w_full()
        .h(HEIGHT)
        .fill(t.bg)
        .center_y()
        .window_drag()
        .pl(insets.leading + 12.0)
        .pr(insets.trailing + 12.0)
        .child(text("optimage").color(t.text))
        .child(el().grow(1.0));
    let dropzone = dropzone(state.drop_hovered)
        .on_drop_hover(|state: &mut State, hovered, _| state.drop_hovered = hovered)
        .on_drop_files(|state: &mut State, paths, _| {
            state.drop_hovered = false;
            state.add_dropped_files(paths);
        });
    let content = col().w_full().grow(1.0).padding(24.0).child(dropzone);
    col()
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(titlebar)
        .child(content)
}

fn main() {
    App::new(AppSpec::<State>::new(
        "Optimage",
        (800.0, 600.0),
        State::default,
        view,
    ))
    .titlebar(Titlebar::new(HEIGHT))
    .run();
}

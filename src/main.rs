#![forbid(unsafe_code)]
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod archive;
mod i18n;
mod jobs;
mod locale;
mod processing;
mod settings;
mod state;
mod ui;

use rune::tok;
use rune::{App, AppSpec, Cx, El, FileDialogOptions, ImageCache, Titlebar, Tx, col, el, row, text};
use state::{IMAGE_EXTENSIONS, State};
use ui::bulk_download::bulk_download_bar;
use ui::dropzone::{drop_overlay, import_button};
use ui::image_list::{image_list, summary};
use ui::section::section;
use ui::section::section_header;
use ui::settings::settings_section;

const HEIGHT: f32 = 32.0;
const PADDING: f32 = 24.0;

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let texts = i18n::texts(state.language);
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
    let choose = move |_: &mut State, tx: &mut Tx| {
        let options = FileDialogOptions {
            title: texts.add_images_title.into(),
            ..FileDialogOptions::new()
        }
        .filter(texts.images_filter, IMAGE_EXTENSIONS);
        tx.open_files(options, |state: &mut State, result, _| {
            state.add_picked_files(result);
            state.start_pending();
        });
    };
    let input_images = section_header(
        texts.input_images,
        Some(import_button(choose, texts, dark)),
        dark,
    );
    let settings = settings_section(
        &state.settings,
        state.outdated_count(),
        cx.window_size().0 - 2.0 * PADDING,
        texts,
        dark,
    );
    let selected_images = section(
        texts.selected_images,
        summary(&state.images, texts, dark),
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(8.0)
            .child(bulk_download_bar(state, texts, dark))
            .child(image_list(&state.images, texts, dark)),
        dark,
    )
    .grow(1.0)
    .min_h(0.0);
    let content = col()
        .w_full()
        .grow(1.0)
        .padding(PADDING)
        .gap(24.0)
        .child(input_images)
        .child(settings)
        .child(selected_images);
    col()
        .w_full()
        .h_full()
        .fill(t.bg)
        .on_drop_hover(|state: &mut State, hovered, _| state.drop_hovered = hovered)
        .on_drop_files(|state: &mut State, paths, _| {
            state.drop_hovered = false;
            state.add_image_files(paths);
            state.start_pending();
        })
        .child(titlebar)
        .child(content)
        .children(state.drop_hovered.then(|| drop_overlay(texts, dark)))
}

fn main() {
    let mut spec = AppSpec::<State>::new("Optimage", (460.0, 960.0), State::default, view);
    spec.setup = Some(|state, waker| {
        state.jobs.set_waker(waker.clone());
        state.thumbnails = Some(ImageCache::new(waker));
    });
    spec.poll = Some(|state, _, _| {
        let finished = state.receive_results();
        let started = state.start_pending();
        let revealed = state.reveal_ready_thumbnails();
        finished | started | revealed
    });
    App::new(spec).titlebar(Titlebar::new(HEIGHT)).run();
}

use rune::tok::type_;
use rune::{El, FileDialogOptions, Icon, Tx, col, el, icon, row, text};
use rune_kit_core::{Button, ButtonVariant, ControlSize, Kit};

use crate::archive::build_archive;
use crate::i18n::Texts;
use crate::state::State;

static DOWNLOAD: Icon = Icon {
    name: "optimage-download-archive",
    view: 16.0,
    body: concat!(
        r#"<path d="M8.75 2.75a.75.75 0 0 0-1.5 0v5.69L5.03 6.22a.75.75 0 0 0-1.06 1.06l3.5 3.5a.75.75 0 0 0 1.06 0l3.5-3.5a.75.75 0 0 0-1.06-1.06L8.75 8.44V2.75Z" fill="currentColor"/>"#,
        r#"<path d="M3.5 9.75a.75.75 0 0 0-1.5 0v1.5A2.75 2.75 0 0 0 4.75 14h6.5A2.75 2.75 0 0 0 14 11.25v-1.5a.75.75 0 0 0-1.5 0v1.5c0 .69-.56 1.25-1.25 1.25h-6.5c-.69 0-1.25-.56-1.25-1.25v-1.5Z" fill="currentColor"/>"#
    ),
};

pub fn bulk_download_bar(state: &State, texts: &'static Texts, dark: bool) -> El {
    let kit = Kit::neutral(dark);
    let count = state.downloadable_count();
    let button = Button::new(texts.download_images(count))
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Large)
        .leading_with(|color| icon(&DOWNLOAD, 16.0).color(color))
        .disabled(count == 0)
        .rolling("bulk-download-count")
        .on_press(move |state: &mut State, tx: &mut Tx| {
            if state.downloadable_count() == 0 {
                return;
            }

            let bytes = match build_archive(&state.images) {
                Ok(bytes) => bytes,
                Err(error) => {
                    state.set_archive_save_result(Err(error.to_string()));
                    return;
                }
            };
            state.set_archive_save_result(Ok(()));

            let options = FileDialogOptions {
                title: texts.save_archive_title.into(),
                file_name: Some("optimage-images.zip".to_string()),
                ..FileDialogOptions::new()
            }
            .filter(texts.save_archive_filter, &["zip"]);
            tx.save_file(options, move |state: &mut State, result, _| match result {
                Ok(Some(destination)) => state.save_archive(&bytes, &destination),
                Ok(None) => {}
                Err(error) => state.set_archive_save_result(Err(error.0)),
            });
        })
        .build(&kit);
    let button = button.pl(8.0).pr(12.0);

    let toolbar = row().w_full().child(el().grow(1.0)).child(button);

    let content = col().w_full().gap(6.0).child(toolbar);
    match state.archive_save_error.as_ref() {
        Some(error) => content.child(
            text(error.clone())
                .font(type_::BODY)
                .color(kit.c.danger.icon)
                .truncate_fade(),
        ),
        None => content,
    }
}

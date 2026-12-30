use std::f32::consts::FRAC_PI_2;

use rune::{El, FileDialogOptions, Icon, Transition, Tx, row};
use rune_kit_core::{IconButton, IconButtonVariant, Kit};

use crate::i18n::Texts;
use crate::state::{InputImage, State};

static DOWNLOAD: Icon = Icon {
    name: "optimage-download",
    view: 24.0,
    body: concat!(
        r#"<path d="M12 4V15" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
        r#"<path d="M7.5 10.5L12 15L16.5 10.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M5 19H19" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#
    ),
};

static TRASH: Icon = Icon {
    name: "optimage-trash",
    view: 24.0,
    body: concat!(
        r#"<path d="M4 7H20" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
        r#"<path d="M9 7V5.5C9 4.67 9.67 4 10.5 4H13.5C14.33 4 15 4.67 15 5.5V7" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#,
        r#"<path d="M6.5 7L7.3 18.2C7.37 19.2 8.2 20 9.2 20H14.8C15.8 20 16.63 19.2 16.7 18.2L17.5 7" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#,
        r#"<path d="M10 11V16M14 11V16" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#
    ),
};

pub fn image_actions(
    image: &InputImage,
    bottom_inset: f32,
    texts: &'static Texts,
    dark: bool,
) -> El {
    let kit = Kit::neutral(dark);
    let source = image.path.clone();
    let file_name = image
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_string();
    let extension = image
        .path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_string();
    let download = IconButton::new(&DOWNLOAD)
        .variant(IconButtonVariant::Ghost)
        .side(32.0)
        .help(texts.download_help)
        .disabled(!image.can_download())
        .on_press(move |_: &mut State, tx: &mut Tx| {
            let options = FileDialogOptions {
                title: texts.save_image_title.into(),
                file_name: Some(file_name.clone()),
                ..FileDialogOptions::new()
            }
            .filter(
                texts.save_filter(&extension.to_uppercase()),
                &[extension.as_str()],
            );
            let source = source.clone();
            tx.save_file(options, move |state: &mut State, result, _| match result {
                Ok(Some(destination)) => state.save_output(&source, &destination),
                Ok(None) => {}
                Err(error) => state.set_save_result(&source, Err(error.0)),
            });
        })
        .build(&kit);
    let target = image.path.clone();
    let trash = IconButton::new(&TRASH)
        .variant(IconButtonVariant::GhostDanger)
        .side(32.0)
        .help(texts.remove_help)
        .on_press(move |state: &mut State, tx: &mut Tx| {
            tx.animated();
            state.remove_image(&target);
        })
        .build(&kit);
    row()
        .key(format!("actions:{}", image.path.display()))
        .pin(None, Some(0.0), Some(0.0), Some(bottom_inset))
        .pl(24.0)
        .pr(12.0)
        .center_y()
        .transition(Transition::none())
        .group_opacity(0.0, 1.0)
        .linear_gradient(FRAC_PI_2, [(0.0, kit.c.page.alpha(0.0)), (0.5, kit.c.page)])
        .child(download)
        .child(trash)
}

use std::f32::consts::FRAC_PI_2;
use std::path::Path;

use rune::{El, Icon, Transition, Tx, row};
use rune_kit_core::{IconButton, IconButtonVariant, Kit};

use crate::state::State;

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

pub fn image_actions(path: &Path, bottom_inset: f32, dark: bool) -> El {
    let kit = Kit::neutral(dark);
    let target = path.to_path_buf();
    let trash = IconButton::new(&TRASH)
        .variant(IconButtonVariant::GhostDanger)
        .side(32.0)
        .help("Remove image")
        .on_press(move |state: &mut State, tx: &mut Tx| {
            tx.animated();
            state.remove_image(&target);
        })
        .build(&kit);
    row()
        .key(format!("actions:{}", path.display()))
        .pin(None, Some(0.0), Some(0.0), Some(bottom_inset))
        .pl(24.0)
        .pr(12.0)
        .center_y()
        .transition(Transition::none())
        .group_opacity(0.0, 1.0)
        .linear_gradient(FRAC_PI_2, [(0.0, kit.c.page.alpha(0.0)), (0.5, kit.c.page)])
        .child(trash)
}

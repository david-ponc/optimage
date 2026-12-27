use rune::tok::type_;
use rune::{El, Icon, Tx, col, icon, text, tok};
use rune_kit_core::{Button, ControlSize, Kit};

static UPLOAD: Icon = Icon {
    name: "optimage-upload",
    view: 24.0,
    body: concat!(
        r#"<path d="M12 15V4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
        r#"<path d="M7.5 8.5L12 4L16.5 8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M4 15V18C4 19.1 4.9 20 6 20H18C19.1 20 20 19.1 20 18V15" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#
    ),
};

pub fn dropzone<S: 'static>(hovered: bool, on_choose: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    let t = tok::theme(true);
    let choose = Button::new("Choose images")
        .control_size(ControlSize::Large)
        .on_press(on_choose)
        .build(&Kit::neutral(true));
    let (fill, border) = if hovered {
        (t.hover, t.text_secondary)
    } else {
        (t.card, t.separator.alpha(0.1))
    };
    col()
        .key("dropzone")
        .w_full()
        .min_h(160.0)
        .padding(20.0)
        .radius(12.0)
        .fill(fill)
        .border(1.0, border)
        .border_dash(6.0, 4.0)
        .justify_center()
        .items_center()
        .gap(16.0)
        .child(icon(&UPLOAD, 24.0).color(t.text_secondary))
        .child(
            col()
                .gap(4.0)
                .items_center()
                .child(text("Drop images here").font(type_::TITLE).color(t.text))
                .child(
                    text("Any image format. Other files are ignored.")
                        .font(type_::BODY)
                        .color(t.text_secondary),
                ),
        )
        .child(choose)
}

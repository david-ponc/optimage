use rune::tok::type_;
use rune::{El, Icon, Tx, col, icon, text};
use rune_kit_core::{Button, ButtonVariant, ControlSize, Kit};

static UPLOAD: Icon = Icon {
    name: "optimage-upload",
    view: 24.0,
    body: concat!(
        r#"<path d="M12 15V4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
        r#"<path d="M7.5 8.5L12 4L16.5 8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M4 15V18C4 19.1 4.9 20 6 20H18C19.1 20 20 19.1 20 18V15" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#
    ),
};

pub fn dropzone<S: 'static>(on_choose: impl Fn(&mut S, &mut Tx) + 'static, dark: bool) -> El {
    let kit = Kit::neutral(dark);
    let c = &kit.c;
    let choose = Button::new("Choose images")
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Large)
        .on_press(on_choose)
        .build(&kit);
    col()
        .key("dropzone")
        .w_full()
        .min_h(160.0)
        .padding(20.0)
        .radius(12.0)
        .fill(c.surface_raised)
        .border(1.0, c.border_muted)
        .border_dash(6.0, 4.0)
        .justify_center()
        .items_center()
        .gap(16.0)
        .child(icon(&UPLOAD, 24.0).color(c.icon_muted))
        .child(
            col()
                .gap(4.0)
                .items_center()
                .child(text("Drop images here").font(type_::TITLE).color(c.text_base))
                .child(
                    text("Any image format. Other files are ignored.")
                        .font(type_::BODY)
                        .color(c.text_muted),
                ),
        )
        .child(choose)
}

pub fn drop_overlay(dark: bool) -> El {
    let kit = Kit::neutral(dark);
    let c = &kit.c;
    col()
        .key("drop-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(8.0)
        .fill(c.surface_raised.alpha(0.7))
        .justify_center()
        .items_center()
        .gap(16.0)
        .child(icon(&UPLOAD, 32.0).color(c.icon_muted))
        .child(
            col()
                .gap(4.0)
                .items_center()
                .child(text("Drop images here").font(type_::TITLE).color(c.text_base))
                .child(
                    text("Any image format. Other files are ignored.")
                        .font(type_::BODY)
                        .color(c.text_muted),
                ),
        )
}

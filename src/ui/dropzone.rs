use rune::tok::type_;
use rune::{El, Icon, Tx, col, icon, text};
use rune_kit_core::{Button, ButtonVariant, ControlSize, Kit};

static ADD_IMAGE: Icon = Icon {
    name: "optimage-add-image",
    view: 16.0,
    body: concat!(
        r#"<path d="M3.344 13.3236L8.74311 7.92356C9.43733 7.22933 10.5627 7.22933 11.2569 7.92356L13.5556 10.2222" stroke="currentColor" stroke-width="1.33333" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M8 2.44444H4.22222C3.24038 2.44444 2.44444 3.24038 2.44444 4.22222V11.7778C2.44444 12.7596 3.24038 13.5556 4.22222 13.5556H11.7778C12.7596 13.5556 13.5556 12.7596 13.5556 11.7778V10.2552" stroke="currentColor" stroke-width="1.33333" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M5.55556 7.55556C6.16921 7.55556 6.66667 7.05809 6.66667 6.44444C6.66667 5.83079 6.16921 5.33333 5.55556 5.33333C4.94191 5.33333 4.44444 5.83079 4.44444 6.44444C4.44444 7.05809 4.94191 7.55556 5.55556 7.55556Z" fill="currentColor"/>"#,
        r#"<path d="M12.6641 0.50293C13.0091 0.503144 13.2891 0.782884 13.2891 1.12793V2.72754H14.8887C15.2338 2.72754 15.5137 3.00736 15.5137 3.35254C15.5136 3.69767 15.2338 3.97754 14.8887 3.97754H13.2891V5.57715C13.2891 5.92219 13.0091 6.20193 12.6641 6.20215C12.3189 6.20215 12.0391 5.92233 12.0391 5.57715V3.97754H10.4385C10.0934 3.97744 9.81352 3.69761 9.81348 3.35254C9.81348 3.00742 10.0934 2.72764 10.4385 2.72754H12.0391V1.12793C12.0391 0.782752 12.3189 0.50293 12.6641 0.50293Z" fill="currentColor"/>"#
    ),
};

static UPLOAD: Icon = Icon {
    name: "optimage-upload",
    view: 24.0,
    body: concat!(
        r#"<path d="M12 15V4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
        r#"<path d="M7.5 8.5L12 4L16.5 8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        r#"<path d="M4 15V18C4 19.1 4.9 20 6 20H18C19.1 20 20 19.1 20 18V15" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#
    ),
};

pub fn import_button<S: 'static>(on_choose: impl Fn(&mut S, &mut Tx) + 'static, dark: bool) -> El {
    let kit = Kit::neutral(dark);
    Button::new("Add images")
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Large)
        .leading_with(|color| icon(&ADD_IMAGE, 16.0).color(color))
        .on_press(on_choose)
        .build(&kit)
        .pl(8.0)
        .pr(12.0)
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
                .child(
                    text("Drop images here")
                        .font(type_::TITLE)
                        .color(c.text_base),
                )
                .child(
                    text("Any image format. Other files are ignored.")
                        .font(type_::BODY)
                        .color(c.text_muted),
                ),
        )
}

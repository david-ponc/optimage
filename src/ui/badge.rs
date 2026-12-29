use rune::tok::type_;
use rune::{El, row, text, tok};

pub fn badge(label: &str, dark: bool) -> El {
    let t = tok::theme(dark);
    row()
        .h(18.0)
        .px(6.0)
        .radius(4.0)
        .fill(t.control_track)
        .center_y()
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
}

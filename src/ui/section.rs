use rune::tok::type_;
use rune::{El, col, text, tok};

pub fn section(title: &'static str, content: El) -> El {
    let t = tok::theme(true);
    col()
        .w_full()
        .gap(12.0)
        .child(text(title).font(type_::TITLE).color(t.text))
        .child(content)
}

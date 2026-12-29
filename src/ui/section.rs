use rune::tok::type_;
use rune::{El, col, el, row, text, tok};

pub fn section(title: &'static str, trailing: Option<El>, content: El, dark: bool) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(section_header(title, trailing, dark))
        .child(content)
}

pub fn section_header(title: &'static str, trailing: Option<El>, dark: bool) -> El {
    let t = tok::theme(dark);
    let header = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(text(title).font(type_::TITLE).color(t.text))
        .child(el().grow(1.0));
    match trailing {
        Some(trailing) => header.child(trailing),
        None => header,
    }
}

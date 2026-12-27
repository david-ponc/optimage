use rune::tok::type_;
use rune::{El, Icon, ScrollSpec, Stagger, Transition, col, icon, row, text, tok};

use crate::state::{InputImage, format_size};
use crate::ui::badge::badge;

static IMAGE: Icon = Icon {
    name: "optimage-image",
    view: 24.0,
    body: concat!(
        r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" stroke="currentColor" stroke-width="1.5"/>"#,
        r#"<circle cx="9" cy="9.5" r="1.5" fill="currentColor"/>"#,
        r#"<path d="M4 17L9.5 12L13 15.5L15.5 13L20 17" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#
    ),
};

const STAGGERED_ROWS: usize = 12;

pub fn image_list(images: &[InputImage]) -> El {
    let last = images.len().saturating_sub(1);
    let stagger = Stagger::new(0.05);
    images.iter().enumerate().fold(
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(24.0),
        |list, (index, image)| {
            let delay = stagger.delay(index.min(STAGGERED_ROWS), images.len());
            list.child(image_row(image, index < last, delay))
        },
    )
}

fn image_row(image: &InputImage, separated: bool, delay: f32) -> El {
    let t = tok::theme(true);
    let name = image
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let parent = image
        .path
        .parent()
        .and_then(|parent| parent.to_str())
        .unwrap_or_default();
    let extension = image
        .path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_uppercase();
    let title = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(text(name).font(type_::LABEL).color(t.text).truncate_fade())
        .child(badge(&extension));
    let row = row()
        .key(image.path.display().to_string())
        .w_full()
        .py(12.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
        .enter_delay(delay)
        .child(icon(&IMAGE, 24.0).color(t.text_secondary))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(title)
                .child(
                    text(parent)
                        .font(type_::BODY)
                        .color(t.text_secondary)
                        .truncate_fade(),
                )
                .child(
                    text(format_size(image.size_bytes))
                        .font(type_::BODY)
                        .color(t.text_secondary),
                ),
        );
    if separated {
        row.border_sides([0.0, 0.0, 1.0, 0.0], t.separator.alpha(0.1))
    } else {
        row
    }
}

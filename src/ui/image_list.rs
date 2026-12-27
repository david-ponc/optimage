use rune::tok::type_;
use std::path::Path;

use rune::{
    Curve, Easing, Edge, El, Icon, ScrollSpec, Stagger, SurfaceFit, Transition, Tx, col, el, icon,
    row, text, tok,
};

use crate::state::{InputImage, State, format_size, summarize_images};
use crate::ui::badge::badge;
use crate::ui::image_actions::image_actions;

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

pub fn summary(images: &[InputImage]) -> Option<El> {
    let t = tok::theme(true);
    let summary = summarize_images(images)?;
    let (size_value, size_unit) = summary.size();
    let count = summary.count.to_string();
    let noun = summary.noun();
    let segment = |key: String, label: String| {
        text(label)
            .key(key)
            .font(type_::BODY.features("'tnum' 1"))
            .color(t.text_secondary)
            .transition(Transition::roll(Edge::Bottom).combined(Transition::blur(2.0)))
    };
    Some(
        row()
            .gap(4.0)
            .center_y()
            .child(segment(format!("count:{count}"), count.clone()))
            .child(segment(format!("noun:{noun}"), noun.to_string()))
            .child(text("/").font(type_::BODY).color(t.text_secondary))
            .child(segment(format!("size:{size_value}"), size_value.clone()))
            .child(segment(format!("unit:{size_unit}"), size_unit.to_string())),
    )
}

pub fn image_list(images: &[InputImage], hovered: Option<&Path>) -> El {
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
            let is_hovered = hovered == Some(image.path.as_path());
            list.child(image_row(image, index < last, delay, is_hovered))
        },
    )
}

fn thumbnail(image: &InputImage) -> El {
    let t = tok::theme(true);
    let fade = Curve::tween(0.2, Easing::EASE_OUT);
    let placeholder_opacity = if image.revealed { 0.0 } else { 1.0 };
    let frame = col()
        .w(40.0)
        .h(40.0)
        .radius(6.0)
        .fill(t.control_track)
        .justify_center()
        .items_center()
        .child(
            icon(&IMAGE, 24.0)
                .color(t.text_secondary)
                .opacity(placeholder_opacity)
                .opacity_motion(fade),
        );
    match image.thumbnail.as_ref() {
        Some(thumbnail) => frame.child(
            el().absolute(0.0, 0.0)
                .w(40.0)
                .h(40.0)
                .radius(6.0)
                .pixels_fit(thumbnail.pixels(), SurfaceFit::Fill)
                .opacity(1.0 - placeholder_opacity)
                .opacity_motion(fade),
        ),
        None => frame,
    }
}

fn image_row(image: &InputImage, separated: bool, delay: f32, hovered: bool) -> El {
    let t = tok::theme(true);
    let hover_path = image.path.clone();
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
        .transition(Transition::asymmetric(
            Transition::offset(0.0, 12.0).combined(Transition::opacity()),
            Transition::blur(4.0),
        ))
        .enter_delay(delay)
        .on_hover_change(move |state: &mut State, inside: bool, _: &mut Tx| {
            state.set_hovered_image(inside.then(|| hover_path.clone()));
        })
        .child(thumbnail(image))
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
                        .font(type_::BODY.features("'tnum' 1"))
                        .color(t.text_secondary),
                ),
        );
    let row = if hovered {
        row.child(image_actions(
            &image.path,
            if separated { 1.0 } else { 0.0 },
        ))
    } else {
        row
    };
    if separated {
        row.border_sides([0.0, 0.0, 1.0, 0.0], t.separator.alpha(0.1))
    } else {
        row
    }
}

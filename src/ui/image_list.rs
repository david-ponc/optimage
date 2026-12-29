use rune::tok::type_;

use rune::{
    Curve, Easing, El, Icon, ScrollSpec, Stagger, SurfaceFit, Transition, col, el, icon, row, text,
    tok,
};
use rune_kit_core::{Kit, RollingText};

use crate::state::{InputImage, format_size, summarize_images};
use crate::ui::badge::{badge, outdated_label, status_indicator};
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

pub fn summary(images: &[InputImage], dark: bool) -> Option<El> {
    let t = tok::theme(dark);
    let summary = summarize_images(images)?;
    let (size_value, size_unit) = summary.size();
    let label = format!(
        "{} {} / {size_value} {size_unit}",
        summary.count,
        summary.noun()
    );
    Some(
        RollingText::new("images-summary", label)
            .font(type_::BODY.features("'tnum' 1"))
            .color(t.text_secondary)
            .build(&Kit::neutral(dark)),
    )
}

pub fn image_list(images: &[InputImage], dark: bool) -> El {
    if images.is_empty() {
        return empty_list(dark);
    }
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
            list.child(image_row(image, index < last, delay, dark))
        },
    )
}

fn empty_list(dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .w_full()
        .grow(1.0)
        .justify_center()
        .items_center()
        .child(
            text("Drop images anywhere, or use Add images.")
                .font(type_::BODY)
                .color(t.text_secondary),
        )
}

fn thumbnail(image: &InputImage, dark: bool) -> El {
    let t = tok::theme(dark);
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

fn size_line(image: &InputImage, dark: bool) -> El {
    let t = tok::theme(dark);
    let kit = Kit::neutral(dark);
    let size = |bytes: u64| {
        text(format_size(bytes))
            .font(type_::BODY.features("'tnum' 1"))
            .color(t.text_secondary)
    };
    let initial = size(image.size_bytes);
    let (Some(output), Some(percent)) = (&image.output, image.reduction_percent()) else {
        return initial;
    };
    let delta = if image.is_regression() {
        text(format!("+{} %", percent.abs().round()))
            .font(type_::BODY.features("'tnum' 1"))
            .color(kit.c.danger.icon)
            .help("El archivo procesado pesa más que el original; no es lo mejor")
    } else {
        text(format!("\u{2212}{} %", percent.round()))
            .font(type_::BODY.features("'tnum' 1"))
            .color(kit.c.success.icon)
    };
    row()
        .gap(6.0)
        .center_y()
        .child(initial)
        .child(text("\u{2192}").font(type_::BODY).color(t.text_secondary))
        .child(size(output.final_size_bytes))
        .child(delta)
}

fn image_row(image: &InputImage, separated: bool, delay: f32, dark: bool) -> El {
    let t = tok::theme(dark);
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
    let kit = Kit::neutral(dark);
    let title = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(text(name).font(type_::LABEL).color(t.text).truncate_fade())
        .child(badge(&extension, dark))
        .child(status_indicator(&image.status, dark))
        .children(image.outdated.then(|| outdated_label(dark)));
    let mut details = col()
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
        .child(size_line(image, dark));
    if let Some(error) = &image.save_error {
        details = details.child(
            text(error.clone())
                .font(type_::BODY)
                .color(kit.c.danger.icon)
                .truncate_fade(),
        );
    }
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
        .hover_group_focus()
        .child(thumbnail(image, dark))
        .child(details);
    let row = row.child(image_actions(
        image,
        if separated { 1.0 } else { 0.0 },
        dark,
    ));
    if separated {
        row.border_sides([0.0, 0.0, 1.0, 0.0], t.separator.alpha(0.1))
    } else {
        row
    }
}

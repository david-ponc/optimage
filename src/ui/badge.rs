use rune::tok::type_;
use rune::{El, Icon, icon, row, text, tok};
use rune_kit_core::{Kit, Spinner};

use crate::state::ProcessingStatus;

static CHECK: Icon = Icon {
    name: "optimage-check",
    view: 24.0,
    body: r#"<path d="M5 12.5L10 17.5L19 7.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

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

pub fn outdated_label(dark: bool) -> El {
    let t = tok::theme(dark);
    row()
        .h(18.0)
        .center_y()
        .help("Procesada con otra configuración. Reprocesa para actualizarla")
        .child(
            text("Desactualizada")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
}

pub fn status_indicator(status: &ProcessingStatus, dark: bool) -> El {
    let t = tok::theme(dark);
    let kit = Kit::neutral(dark);
    match status {
        ProcessingStatus::Pending => row()
            .h(18.0)
            .center_y()
            .child(text("Pendiente").font(type_::LABEL).color(t.text_secondary)),
        ProcessingStatus::Processing => row()
            .h(18.0)
            .center_y()
            .child(Spinner::new().size(14.0).build(&kit)),
        ProcessingStatus::Done => row()
            .h(18.0)
            .center_y()
            .help("Listo")
            .child(icon(&CHECK, 16.0).color(kit.c.success.icon)),
        ProcessingStatus::Failed(reason) => row()
            .h(18.0)
            .center_y()
            .help(reason.clone())
            .child(text("Fallido").font(type_::LABEL).color(kit.c.danger.icon)),
    }
}

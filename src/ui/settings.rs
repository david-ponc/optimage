use rune::tok::type_;
use rune::{El, Tx, col, text, tok};
use rune_kit_core::{Button, ButtonVariant, ControlSize, Kit, SegmentedControl};

use crate::settings::{OptimizationLevel, OutputFormat, ProcessingSettings};
use crate::state::State;
use crate::ui::section::section;

pub fn settings_section(
    settings: &ProcessingSettings,
    outdated_count: usize,
    width: f32,
    dark: bool,
) -> El {
    let mut kit = Kit::neutral(dark);
    kit.segments_fit_labels = true;
    let format_index = OutputFormat::ALL
        .iter()
        .position(|format| *format == settings.output_format);
    let level_index = OptimizationLevel::ALL
        .iter()
        .position(|level| *level == settings.optimization_level);
    let format = SegmentedControl::new(&OutputFormat::ALL.map(OutputFormat::label), format_index)
        .label("Formato de salida")
        .help(0, "Mantener original")
        .width(Some(width))
        .on_pick(|state: &mut State, index, _: &mut Tx| {
            state.set_output_format(OutputFormat::ALL[index]);
        })
        .build(&kit);
    let level = SegmentedControl::new(
        &OptimizationLevel::ALL.map(OptimizationLevel::label),
        level_index,
    )
    .label("Nivel de optimización")
    .width(Some(width))
    .on_pick(|state: &mut State, index, _: &mut Tx| {
        state.set_optimization_level(OptimizationLevel::ALL[index]);
    })
    .build(&kit);
    let reprocess = Button::new(format!("Reprocesar {outdated_count}"))
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::ExtraLarge)
        .disabled(outdated_count == 0)
        .rolling("reprocess-count")
        .help(reprocess_help(outdated_count))
        .on_press(|state: &mut State, _: &mut Tx| {
            state.reprocess_outdated();
        })
        .build(&kit);
    section(
        "Configuración",
        None,
        col()
            .w_full()
            .gap(16.0)
            .child(field("Formato de salida", format, dark))
            .child(field("Nivel de optimización", level, dark))
            .children(outdated_hint(outdated_count).map(|hint| {
                text(hint)
                    .font(type_::BODY)
                    .color(tok::theme(dark).text_secondary)
            }))
            .child(reprocess),
        dark,
    )
}

fn reprocess_help(outdated_count: usize) -> &'static str {
    if outdated_count == 0 {
        "No hay imágenes que reprocesar"
    } else {
        "Aplica la configuración actual a las imágenes procesadas"
    }
}

pub fn outdated_hint(outdated_count: usize) -> Option<String> {
    match outdated_count {
        0 => None,
        1 => Some("1 imagen usa una configuración anterior".to_string()),
        count => Some(format!("{count} imágenes usan una configuración anterior")),
    }
}

fn field(label: &'static str, control: El, dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .w_full()
        .gap(8.0)
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
        .child(control)
}

#[cfg(test)]
mod tests {
    use super::{outdated_hint, reprocess_help};

    #[test]
    fn no_hint_without_outdated_images() {
        assert_eq!(outdated_hint(0), None);
    }

    #[test]
    fn hint_uses_singular_for_one_image() {
        assert_eq!(
            outdated_hint(1),
            Some("1 imagen usa una configuración anterior".to_string())
        );
    }

    #[test]
    fn hint_counts_several_images() {
        assert_eq!(
            outdated_hint(3),
            Some("3 imágenes usan una configuración anterior".to_string())
        );
    }

    #[test]
    fn reprocess_help_explains_the_button_state() {
        assert_eq!(reprocess_help(0), "No hay imágenes que reprocesar");
        assert_eq!(
            reprocess_help(2),
            "Aplica la configuración actual a las imágenes procesadas"
        );
    }
}

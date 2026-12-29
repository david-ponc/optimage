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
            .child(reprocess),
        dark,
    )
}

fn field(label: &'static str, control: El, dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .w_full()
        .gap(8.0)
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
        .child(control)
}

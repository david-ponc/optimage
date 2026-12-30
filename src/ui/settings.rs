use rune::tok::type_;
use rune::{Color, El, Tx, col, text, tok};
use rune_kit_core::{
    Button, ButtonVariant, Callout, ControlSize, Kit, SegmentedControl, SegmentedLook,
    SegmentedMetrics,
};

use crate::i18n::Texts;
use crate::settings::{OptimizationLevel, OutputFormat, ProcessingSettings};
use crate::state::State;
use crate::ui::section::section;

pub fn settings_section(
    settings: &ProcessingSettings,
    outdated_count: usize,
    width: f32,
    texts: &'static Texts,
    dark: bool,
) -> El {
    let mut kit = Kit::neutral(dark);
    kit.segments_fit_labels = true;
    kit.metrics.segmented = Some(SegmentedMetrics {
        height: 34.0,
        radius: 10.0,
        inset: 4.0,
        ..SegmentedMetrics::kit(&kit)
    });
    let mut segment_kit = kit.clone();
    segment_kit.c.pressed = Color::WHITE.alpha(0.0);
    let mut callout_kit = kit.clone();
    callout_kit.c.info.bg = callout_kit.c.info.bg.alpha(0.5);
    let format_index = OutputFormat::ALL
        .iter()
        .position(|format| *format == settings.output_format);
    let level_index = OptimizationLevel::ALL
        .iter()
        .position(|level| *level == settings.optimization_level);
    let format = SegmentedControl::new(&OutputFormat::ALL.map(OutputFormat::label), format_index)
        .label(texts.output_format)
        .help(0, texts.keep_original_help)
        .width(Some(width))
        .look(segment_look(&kit))
        .on_pick(|state: &mut State, index, _: &mut Tx| {
            state.set_output_format(OutputFormat::ALL[index]);
        })
        .build(&segment_kit);
    let level = SegmentedControl::new(
        &OptimizationLevel::ALL.map(|level| level.label(texts)),
        level_index,
    )
    .label(texts.optimization_level)
    .width(Some(width))
    .look(segment_look(&kit))
    .on_pick(|state: &mut State, index, _: &mut Tx| {
        state.set_optimization_level(OptimizationLevel::ALL[index]);
    })
    .build(&segment_kit);
    let reprocess_fill = kit.c.bg_base;
    let reprocess = Button::new(texts.reprocess_button(outdated_count))
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::ExtraLarge)
        .disabled(outdated_count == 0)
        .rolling("reprocess-count")
        .help(reprocess_help(texts, outdated_count))
        .skin_with(move |skin| skin.fill(reprocess_fill))
        .on_press(|state: &mut State, _: &mut Tx| {
            state.reprocess_outdated();
        })
        .build(&kit);
    section(
        texts.settings,
        None,
        col()
            .w_full()
            .gap(16.0)
            .child(field(texts.output_format, format, dark))
            .child(field(texts.optimization_level, level, dark))
            .child(reprocess)
            .children(texts.outdated_hint(outdated_count).map(|hint| {
                Callout::info()
                    .description(hint)
                    .description_color(callout_kit.c.info.icon)
                    .build(&callout_kit)
            })),
        dark,
    )
}

fn segment_look(k: &Kit) -> SegmentedLook {
    let track_fill = if k.dark {
        Color::BLACK.alpha(0.18)
    } else {
        Color::BLACK.alpha(0.06)
    };
    SegmentedLook {
        track_fill,
        track_border_width: 0.5,
        track_border_color: k.c.border_muted,
        indicator_fill: k.c.bg_base,
        indicator_border_width: 1.0,
        indicator_border_color: Color::WHITE.alpha(0.09),
        indicator_elevated: true,
        hover_fill: Color::WHITE.alpha(0.0),
        ..SegmentedLook::kit(k)
    }
}

fn reprocess_help(texts: &Texts, outdated_count: usize) -> &'static str {
    if outdated_count == 0 {
        texts.reprocess_none_help
    } else {
        texts.reprocess_help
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
    use super::reprocess_help;
    use crate::i18n::{ENGLISH, SPANISH};

    #[test]
    fn reprocess_help_explains_the_button_state() {
        assert_eq!(
            reprocess_help(&SPANISH, 0),
            "No hay imágenes que reprocesar"
        );
        assert_eq!(
            reprocess_help(&SPANISH, 2),
            "Aplica la configuración actual a las imágenes procesadas"
        );
    }

    #[test]
    fn reprocess_help_is_translated() {
        assert_eq!(reprocess_help(&ENGLISH, 0), "No images to reprocess");
        assert_eq!(
            reprocess_help(&ENGLISH, 2),
            "Applies the current settings to the processed images"
        );
    }
}

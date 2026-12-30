use crate::i18n::Texts;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OutputFormat {
    #[default]
    Original,
    Webp,
    Avif,
    Png,
    Jpeg,
}

impl OutputFormat {
    pub const ALL: [OutputFormat; 5] = [
        OutputFormat::Original,
        OutputFormat::Webp,
        OutputFormat::Avif,
        OutputFormat::Png,
        OutputFormat::Jpeg,
    ];

    pub fn label(self) -> &'static str {
        match self {
            OutputFormat::Original => "Original",
            OutputFormat::Webp => "WebP",
            OutputFormat::Avif => "AVIF",
            OutputFormat::Png => "PNG",
            OutputFormat::Jpeg => "JPEG",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OptimizationLevel {
    Fast,
    #[default]
    Balanced,
    MaxQuality,
}

impl OptimizationLevel {
    pub const ALL: [OptimizationLevel; 3] = [
        OptimizationLevel::Fast,
        OptimizationLevel::Balanced,
        OptimizationLevel::MaxQuality,
    ];

    pub fn label(self, texts: &Texts) -> &'static str {
        match self {
            OptimizationLevel::Fast => texts.optimization_fast,
            OptimizationLevel::Balanced => texts.optimization_balanced,
            OptimizationLevel::MaxQuality => texts.optimization_max_quality,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProcessingSettings {
    pub output_format: OutputFormat,
    pub optimization_level: OptimizationLevel,
}

#[cfg(test)]
mod tests {
    use super::{OptimizationLevel, OutputFormat, ProcessingSettings};
    use crate::i18n::{ENGLISH, SPANISH};

    #[test]
    fn defaults_to_original_format_and_balanced_level() {
        let settings = ProcessingSettings::default();

        assert_eq!(settings.output_format, OutputFormat::Original);
        assert_eq!(settings.optimization_level, OptimizationLevel::Balanced);
    }

    #[test]
    fn output_formats_have_ui_labels_in_menu_order() {
        let labels = OutputFormat::ALL.map(OutputFormat::label);

        assert_eq!(labels, ["Original", "WebP", "AVIF", "PNG", "JPEG"]);
    }

    #[test]
    fn optimization_levels_have_spanish_labels_in_menu_order() {
        let labels = OptimizationLevel::ALL.map(|level| level.label(&SPANISH));

        assert_eq!(labels, ["Rápido", "Equilibrado", "Máxima calidad"]);
    }

    #[test]
    fn optimization_levels_have_english_labels_in_menu_order() {
        let labels = OptimizationLevel::ALL.map(|level| level.label(&ENGLISH));

        assert_eq!(labels, ["Fast", "Balanced", "Maximum quality"]);
    }
}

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

    pub fn label(self) -> &'static str {
        match self {
            OptimizationLevel::Fast => "Rápido",
            OptimizationLevel::Balanced => "Equilibrado",
            OptimizationLevel::MaxQuality => "Máxima calidad",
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
    fn optimization_levels_have_ui_labels_in_menu_order() {
        let labels = OptimizationLevel::ALL.map(OptimizationLevel::label);

        assert_eq!(labels, ["Rápido", "Equilibrado", "Máxima calidad"]);
    }
}

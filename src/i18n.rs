use crate::locale::Language;

pub struct Texts {
    pub input_images: &'static str,
    pub selected_images: &'static str,
    pub add_images: &'static str,
    pub settings: &'static str,
    pub output_format: &'static str,
    pub keep_original_help: &'static str,
    pub optimization_level: &'static str,
    pub optimization_fast: &'static str,
    pub optimization_balanced: &'static str,
    pub optimization_max_quality: &'static str,
    pub reprocess_template: &'static str,
    pub reprocess_help: &'static str,
    pub reprocess_none_help: &'static str,
    pub outdated_hint_one: &'static str,
    pub outdated_hint_many: &'static str,
    pub badge_pending: &'static str,
    pub badge_done_help: &'static str,
    pub badge_failed: &'static str,
    pub badge_outdated: &'static str,
    pub outdated_help: &'static str,
    pub empty_list: &'static str,
    pub drop_title: &'static str,
    pub drop_hint: &'static str,
    pub size_grew_help: &'static str,
    pub download_help: &'static str,
    pub download_images_one: &'static str,
    pub download_images_many: &'static str,
    pub remove_help: &'static str,
    pub image_one: &'static str,
    pub image_many: &'static str,
    pub read_file_template: &'static str,
    pub unsupported_format: &'static str,
    pub not_optimizable: &'static str,
    pub invalid_png_template: &'static str,
    pub invalid_jpeg_template: &'static str,
    pub invalid_webp_template: &'static str,
    pub encode_jpeg_template: &'static str,
    pub encode_webp_template: &'static str,
    pub start_failed_template: &'static str,
    pub no_result: &'static str,
    pub save_failed_template: &'static str,
    pub add_images_title: &'static str,
    pub images_filter: &'static str,
    pub save_image_title: &'static str,
    pub save_archive_title: &'static str,
    pub save_filter_template: &'static str,
    pub save_archive_filter: &'static str,
    pub save_archive_failed_template: &'static str,
}

impl Texts {
    pub fn reprocess_button(&self, count: usize) -> String {
        fill(self.reprocess_template, count)
    }

    pub fn outdated_hint(&self, count: usize) -> Option<String> {
        match count {
            0 => None,
            1 => Some(self.outdated_hint_one.to_string()),
            count => Some(fill(self.outdated_hint_many, count)),
        }
    }

    pub fn image_count(&self, count: usize) -> String {
        match count {
            1 => self.image_one.to_string(),
            count => fill(self.image_many, count),
        }
    }

    pub fn download_images(&self, count: usize) -> String {
        match count {
            1 => self.download_images_one.to_string(),
            count => fill(self.download_images_many, count),
        }
    }

    pub fn save_failed(&self, error: &str) -> String {
        fill_error(self.save_failed_template, error)
    }

    pub fn save_filter(&self, format: &str) -> String {
        self.save_filter_template.replace("{format}", format)
    }

    pub fn save_archive_failed(&self, error: &str) -> String {
        fill_error(self.save_archive_failed_template, error)
    }
}

fn fill(template: &str, count: usize) -> String {
    template.replace("{count}", &count.to_string())
}

pub fn fill_error(template: &str, error: &str) -> String {
    template.replace("{error}", error)
}

pub static SPANISH: Texts = Texts {
    input_images: "Imágenes de entrada",
    selected_images: "Imágenes seleccionadas",
    add_images: "Añadir imágenes",
    settings: "Configuración",
    output_format: "Formato de salida",
    keep_original_help: "Mantener original",
    optimization_level: "Nivel de optimización",
    optimization_fast: "Rápido",
    optimization_balanced: "Equilibrado",
    optimization_max_quality: "Máxima calidad",
    reprocess_template: "Reprocesar {count}",
    reprocess_help: "Aplica la configuración actual a las imágenes procesadas",
    reprocess_none_help: "No hay imágenes que reprocesar",
    outdated_hint_one: "1 imagen usa una configuración anterior",
    outdated_hint_many: "{count} imágenes usan una configuración anterior",
    badge_pending: "Pendiente",
    badge_done_help: "Listo",
    badge_failed: "Fallido",
    badge_outdated: "Desactualizada",
    outdated_help: "Procesada con otra configuración. Reprocesa para actualizarla",
    empty_list: "Suelta imágenes en cualquier lugar o usa Añadir imágenes.",
    drop_title: "Suelta las imágenes aquí",
    drop_hint: "Cualquier formato de imagen. Los demás archivos se ignoran.",
    size_grew_help: "El archivo procesado pesa más que el original; no es lo mejor",
    download_help: "Descargar imagen",
    download_images_one: "Descargar 1 imagen",
    download_images_many: "Descargar {count} imágenes",
    remove_help: "Quitar imagen",
    image_one: "1 imagen",
    image_many: "{count} imágenes",
    read_file_template: "no se pudo leer el archivo: {error}",
    unsupported_format: "formato no soportado",
    not_optimizable: "formato no optimizable",
    invalid_png_template: "PNG inválido: {error}",
    invalid_jpeg_template: "JPEG inválido: {error}",
    invalid_webp_template: "WebP inválido: {error}",
    encode_jpeg_template: "no se pudo codificar el JPEG: {error}",
    encode_webp_template: "no se pudo codificar el WebP: {error}",
    start_failed_template: "no se pudo iniciar el procesamiento: {error}",
    no_result: "la imagen no tiene resultado",
    save_failed_template: "No se pudo guardar: {error}",
    add_images_title: "Añadir imágenes",
    images_filter: "Imágenes",
    save_image_title: "Guardar imagen",
    save_archive_title: "Guardar imágenes procesadas",
    save_filter_template: "Imagen {format}",
    save_archive_filter: "Archivo ZIP",
    save_archive_failed_template: "No se pudo crear o guardar el archivo ZIP: {error}",
};

pub static ENGLISH: Texts = Texts {
    input_images: "Input images",
    selected_images: "Selected images",
    add_images: "Add images",
    settings: "Settings",
    output_format: "Output format",
    keep_original_help: "Keep original",
    optimization_level: "Optimization level",
    optimization_fast: "Fast",
    optimization_balanced: "Balanced",
    optimization_max_quality: "Maximum quality",
    reprocess_template: "Reprocess {count}",
    reprocess_help: "Applies the current settings to the processed images",
    reprocess_none_help: "No images to reprocess",
    outdated_hint_one: "1 image uses previous settings",
    outdated_hint_many: "{count} images use previous settings",
    badge_pending: "Pending",
    badge_done_help: "Done",
    badge_failed: "Failed",
    badge_outdated: "Outdated",
    outdated_help: "Processed with other settings. Reprocess to update it",
    empty_list: "Drop images anywhere, or use Add images.",
    drop_title: "Drop images here",
    drop_hint: "Any image format. Other files are ignored.",
    size_grew_help: "The processed file is larger than the original; this is not ideal",
    download_help: "Download image",
    download_images_one: "Download 1 image",
    download_images_many: "Download {count} images",
    remove_help: "Remove image",
    image_one: "1 image",
    image_many: "{count} images",
    read_file_template: "could not read the file: {error}",
    unsupported_format: "unsupported format",
    not_optimizable: "format cannot be optimized",
    invalid_png_template: "Invalid PNG: {error}",
    invalid_jpeg_template: "Invalid JPEG: {error}",
    invalid_webp_template: "Invalid WebP: {error}",
    encode_jpeg_template: "could not encode the JPEG: {error}",
    encode_webp_template: "could not encode the WebP: {error}",
    start_failed_template: "could not start processing: {error}",
    no_result: "the image has no result",
    save_failed_template: "Could not save: {error}",
    add_images_title: "Add images",
    images_filter: "Images",
    save_image_title: "Save image",
    save_archive_title: "Save processed images",
    save_filter_template: "{format} image",
    save_archive_filter: "ZIP archive",
    save_archive_failed_template: "Could not create or save the ZIP archive: {error}",
};

pub fn texts(language: Language) -> &'static Texts {
    match language {
        Language::Spanish => &SPANISH,
        Language::English => &ENGLISH,
    }
}

#[cfg(test)]
mod tests {
    use super::{ENGLISH, SPANISH, texts};
    use crate::locale::Language;

    #[test]
    fn selects_the_catalog_for_each_language() {
        assert_eq!(texts(Language::Spanish).add_images, SPANISH.add_images);
        assert_eq!(texts(Language::English).add_images, ENGLISH.add_images);
        assert_ne!(SPANISH.add_images, ENGLISH.add_images);
    }

    #[test]
    fn counts_images_with_singular_and_plural_copy() {
        assert_eq!(SPANISH.image_count(1), "1 imagen");
        assert_eq!(SPANISH.image_count(3), "3 imágenes");
        assert_eq!(ENGLISH.image_count(1), "1 image");
        assert_eq!(ENGLISH.image_count(3), "3 images");
    }

    #[test]
    fn outdated_hint_is_empty_without_outdated_images() {
        assert_eq!(SPANISH.outdated_hint(0), None);
        assert_eq!(ENGLISH.outdated_hint(0), None);
    }

    #[test]
    fn outdated_hint_counts_images_in_each_language() {
        assert_eq!(
            SPANISH.outdated_hint(1),
            Some("1 imagen usa una configuración anterior".to_string())
        );
        assert_eq!(
            SPANISH.outdated_hint(3),
            Some("3 imágenes usan una configuración anterior".to_string())
        );
        assert_eq!(
            ENGLISH.outdated_hint(3),
            Some("3 images use previous settings".to_string())
        );
    }

    #[test]
    fn bulk_download_button_and_archive_error_are_localized() {
        assert_eq!(SPANISH.download_images(2), "Descargar 2 imágenes");
        assert_eq!(SPANISH.download_images(1), "Descargar 1 imagen");
        assert_eq!(ENGLISH.download_images(2), "Download 2 images");
        assert_eq!(ENGLISH.download_images(1), "Download 1 image");
        assert_eq!(SPANISH.save_archive_title, "Guardar imágenes procesadas");
        assert_eq!(ENGLISH.save_archive_title, "Save processed images");
        assert_eq!(
            SPANISH.save_archive_failed("disco lleno"),
            "No se pudo crear o guardar el archivo ZIP: disco lleno"
        );
        assert_eq!(
            ENGLISH.save_archive_failed("disk full"),
            "Could not create or save the ZIP archive: disk full"
        );
    }

    #[test]
    fn reprocess_button_shows_the_count() {
        assert_eq!(SPANISH.reprocess_button(2), "Reprocesar 2");
        assert_eq!(ENGLISH.reprocess_button(2), "Reprocess 2");
    }
}

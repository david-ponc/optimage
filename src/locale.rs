#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

const SPANISH_REGIONS: &[&str] = &[
    "AR", "BO", "CL", "CO", "CR", "CU", "DO", "EC", "ES", "GT", "HN", "MX", "NI", "PA", "PE", "PR",
    "PY", "SV", "UY", "VE", "419",
];

pub fn detect_language() -> Language {
    language_from_locale(sys_locale::get_locale().as_deref())
}

pub fn language_from_locale(tag: Option<&str>) -> Language {
    let Some(tag) = tag else {
        return Language::English;
    };
    let mut subtags = tag.trim().split(['-', '_']);
    let language = subtags.next().unwrap_or_default().to_ascii_lowercase();
    let region = subtags.find(|subtag| {
        (subtag.len() == 2 && subtag.chars().all(|c| c.is_ascii_alphabetic()))
            || (subtag.len() == 3 && subtag.chars().all(|c| c.is_ascii_digit()))
    });

    match region {
        Some(region) => {
            if SPANISH_REGIONS.contains(&region.to_ascii_uppercase().as_str()) {
                Language::Spanish
            } else {
                Language::English
            }
        }
        None if language == "es" => Language::Spanish,
        None => Language::English,
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, language_from_locale};

    #[test]
    fn spanish_countries_get_spanish() {
        for tag in ["es-ES", "es-MX", "es-AR", "es-PR", "es-419", "ES_mx"] {
            assert_eq!(language_from_locale(Some(tag)), Language::Spanish, "{tag}");
        }
    }

    #[test]
    fn spanish_language_without_region_gets_spanish() {
        assert_eq!(language_from_locale(Some("es")), Language::Spanish);
    }

    #[test]
    fn other_countries_get_english() {
        for tag in ["en-US", "pt-BR", "fr-FR", "es-US", "de-DE", "en"] {
            assert_eq!(language_from_locale(Some(tag)), Language::English, "{tag}");
        }
    }

    #[test]
    fn missing_or_invalid_locale_gets_english() {
        for tag in [None, Some(""), Some("   "), Some("-")] {
            assert_eq!(language_from_locale(tag), Language::English, "{tag:?}");
        }
    }
}

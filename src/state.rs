use std::path::{Path, PathBuf};

pub const IMAGE_EXTENSIONS: &[&str] = &[
    "avif", "bmp", "dds", "exr", "gif", "hdr", "heic", "heif", "ico", "jpeg", "jpg", "jpe", "pam",
    "pbm", "pgm", "png", "pnm", "ppm", "qoi", "svg", "tga", "tif", "tiff", "webp",
];

#[derive(Default)]
pub struct State {
    pub images: Vec<InputImage>,
    pub drop_hovered: bool,
}

pub struct InputImage {
    pub path: PathBuf,
    pub size_bytes: u64,
}

impl State {
    pub fn add_images(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        for path in paths {
            if !self.images.iter().any(|image| image.path == path) {
                let size_bytes = file_size(&path);
                self.images.push(InputImage { path, size_bytes });
            }
        }
    }

    pub fn add_image_files(&mut self, paths: &[PathBuf]) {
        self.add_images(paths.iter().filter(|path| is_image_path(path)).cloned());
    }

    pub fn add_picked_files<E>(&mut self, result: Result<Option<Vec<PathBuf>>, E>) {
        if let Ok(Some(paths)) = result {
            self.add_image_files(&paths);
        }
    }
}

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |metadata| metadata.len())
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 3] = ["KB", "MB", "GB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

pub fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{State, format_size, is_image_path};

    fn paths(state: &State) -> Vec<PathBuf> {
        state
            .images
            .iter()
            .map(|image| image.path.clone())
            .collect()
    }

    fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("optimage-state-{name}"));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn starts_empty() {
        let state = State::default();

        assert!(state.images.is_empty());
        assert!(!state.drop_hovered);
    }

    #[test]
    fn adds_images_in_order() {
        let mut state = State::default();

        state.add_images([PathBuf::from("a.png"), PathBuf::from("b.jpg")]);

        assert_eq!(
            paths(&state),
            [PathBuf::from("a.png"), PathBuf::from("b.jpg")]
        );
    }

    #[test]
    fn ignores_duplicates() {
        let mut state = State::default();
        state.add_images([PathBuf::from("a.png")]);

        state.add_images([
            PathBuf::from("b.jpg"),
            PathBuf::from("a.png"),
            PathBuf::from("b.jpg"),
        ]);

        assert_eq!(
            paths(&state),
            [PathBuf::from("a.png"), PathBuf::from("b.jpg")]
        );
    }

    #[test]
    fn accepts_image_extensions_in_any_case() {
        assert!(is_image_path(Path::new("photo.PNG")));
        assert!(is_image_path(Path::new("photo.jpg")));
        assert!(is_image_path(Path::new("photo.JpEg")));
        assert!(is_image_path(Path::new("icon.svg")));
    }

    #[test]
    fn rejects_other_files() {
        assert!(!is_image_path(Path::new("notes.txt")));
        assert!(!is_image_path(Path::new("document.pdf")));
        assert!(!is_image_path(Path::new("archive.png.zip")));
        assert!(!is_image_path(Path::new("photo")));
    }

    #[test]
    fn picked_files_are_added_in_order_without_duplicates() {
        let mut state = State::default();
        state.add_images([PathBuf::from("a.png")]);

        state.add_picked_files(Ok::<_, ()>(Some(vec![
            PathBuf::from("b.jpg"),
            PathBuf::from("a.png"),
        ])));

        assert_eq!(
            paths(&state),
            [PathBuf::from("a.png"), PathBuf::from("b.jpg")]
        );
    }

    #[test]
    fn cancelled_or_failed_picks_leave_state_unchanged() {
        let mut state = State::default();
        state.add_images([PathBuf::from("a.png")]);

        state.add_picked_files(Ok::<_, ()>(None));
        state.add_picked_files(Err(()));

        assert_eq!(paths(&state), [PathBuf::from("a.png")]);
    }

    #[test]
    fn adds_images_with_their_file_size() {
        let path = temp_file("size.png", &[0; 2048]);
        let mut state = State::default();

        state.add_images([path.clone()]);

        assert_eq!(state.images[0].size_bytes, 2048);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn unreadable_images_are_added_with_zero_size() {
        let mut state = State::default();

        state.add_images([PathBuf::from("optimage-missing-file.png")]);

        assert_eq!(state.images[0].size_bytes, 0);
    }

    #[test]
    fn formats_sizes_in_bytes_kilobytes_megabytes_and_gigabytes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(2_516_582), "2.4 MB");
        assert_eq!(format_size(1024 * 1024 * 1024), "1.0 GB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3.0 GB");
    }

    #[test]
    fn image_files_keep_only_images_in_order_without_duplicates() {
        let mut state = State::default();

        state.add_image_files(&[
            PathBuf::from("a.png"),
            PathBuf::from("notes.txt"),
            PathBuf::from("b.jpg"),
            PathBuf::from("a.png"),
        ]);

        assert_eq!(
            paths(&state),
            [PathBuf::from("a.png"), PathBuf::from("b.jpg")]
        );
    }
}

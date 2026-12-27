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
}

impl State {
    pub fn add_images(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        for path in paths {
            if !self.images.iter().any(|image| image.path == path) {
                self.images.push(InputImage { path });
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

    use super::{State, is_image_path};

    fn paths(state: &State) -> Vec<PathBuf> {
        state
            .images
            .iter()
            .map(|image| image.path.clone())
            .collect()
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

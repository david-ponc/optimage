use std::path::PathBuf;

#[derive(Default)]
pub struct State {
    pub images: Vec<InputImage>,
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
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::State;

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
}

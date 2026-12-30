use std::path::{Path, PathBuf};

use rune::{Image, ImageCache};

use crate::i18n::{self, Texts};
use crate::jobs::{JobResult, Jobs};
use crate::locale::{Language, detect_language};
use crate::processing::ProcessingError;
use crate::settings::{OptimizationLevel, OutputFormat, ProcessingSettings};

pub const IMAGE_EXTENSIONS: &[&str] = &[
    "avif", "bmp", "dds", "exr", "gif", "hdr", "heic", "heif", "ico", "jpeg", "jpg", "jpe", "pam",
    "pbm", "pgm", "png", "pnm", "ppm", "qoi", "svg", "tga", "tif", "tiff", "webp",
];

const THUMBNAIL_PT: f32 = 40.0;
const THUMBNAIL_SCALE: f32 = 2.0;

pub struct State {
    pub images: Vec<InputImage>,
    pub archive_save_error: Option<String>,
    pub drop_hovered: bool,
    pub thumbnails: Option<ImageCache>,
    pub settings: ProcessingSettings,
    pub settings_generation: u64,
    pub jobs: Jobs,
    pub language: Language,
}

impl Default for State {
    fn default() -> Self {
        Self {
            images: Vec::new(),
            archive_save_error: None,
            drop_hovered: false,
            thumbnails: None,
            settings: ProcessingSettings::default(),
            settings_generation: 0,
            jobs: Jobs::default(),
            language: detect_language(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessingStatus {
    Pending,
    Processing,
    Done,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessedOutput {
    pub bytes: Vec<u8>,
    pub final_size_bytes: u64,
}

pub struct InputImage {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub thumbnail: Option<Image>,
    pub revealed: bool,
    pub status: ProcessingStatus,
    pub output: Option<ProcessedOutput>,
    pub output_settings: Option<ProcessingSettings>,
    pub outdated: bool,
    pub save_error: Option<String>,
}

impl InputImage {
    pub fn ready_thumbnail(&self) -> Option<&Image> {
        self.thumbnail
            .as_ref()
            .filter(|thumbnail| thumbnail.is_ready() && thumbnail.error().is_none())
    }

    pub fn start_processing(&mut self) {
        self.status = ProcessingStatus::Processing;
    }

    pub fn complete(&mut self, output: ProcessedOutput) {
        self.status = ProcessingStatus::Done;
        self.output = Some(output);
    }

    pub fn fail(&mut self, reason: String) {
        self.status = ProcessingStatus::Failed(reason);
        self.output = None;
    }

    pub fn can_download(&self) -> bool {
        self.status == ProcessingStatus::Done
    }

    pub fn reduction_percent(&self) -> Option<f64> {
        let output = self.output.as_ref()?;
        if self.size_bytes == 0 {
            return None;
        }
        let initial = self.size_bytes as f64;
        let final_size = output.final_size_bytes as f64;
        Some((initial - final_size) / initial * 100.0)
    }

    pub fn is_regression(&self) -> bool {
        self.reduction_percent()
            .is_some_and(|percent| percent < 0.0)
    }
}

impl State {
    pub fn reveal_ready_thumbnails(&mut self) -> bool {
        let mut changed = false;
        for image in self.images.iter_mut().filter(|image| !image.revealed) {
            if image.ready_thumbnail().is_some() {
                image.revealed = true;
                changed = true;
            }
        }
        changed
    }

    pub fn add_images(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        for path in paths {
            if !self.images.iter().any(|image| image.path == path) {
                let size_bytes = file_size(&path);
                let thumbnail = self
                    .thumbnails
                    .as_ref()
                    .map(|cache| cache.file_scaled(&path, THUMBNAIL_PT, THUMBNAIL_SCALE));
                self.images.push(InputImage {
                    path,
                    size_bytes,
                    thumbnail,
                    revealed: false,
                    status: ProcessingStatus::Pending,
                    output: None,
                    output_settings: None,
                    outdated: false,
                    save_error: None,
                });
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

    pub fn remove_image(&mut self, path: &Path) {
        self.images.retain(|image| image.path != path);
    }

    pub fn set_output_format(&mut self, format: OutputFormat) {
        if self.settings.output_format != format {
            self.settings.output_format = format;
            self.settings_changed();
        }
    }

    pub fn set_optimization_level(&mut self, level: OptimizationLevel) {
        if self.settings.optimization_level != level {
            self.settings.optimization_level = level;
            self.settings_changed();
        }
    }

    fn settings_changed(&mut self) {
        self.settings_generation += 1;
        let settings = self.settings;
        for image in &mut self.images {
            match image.status {
                ProcessingStatus::Done => image.outdated = image.output_settings != Some(settings),
                ProcessingStatus::Processing => image.status = ProcessingStatus::Pending,
                ProcessingStatus::Pending | ProcessingStatus::Failed(_) => {}
            }
        }
    }

    pub fn outdated_count(&self) -> usize {
        self.images.iter().filter(|image| image.outdated).count()
    }

    pub fn downloadable_count(&self) -> usize {
        self.images
            .iter()
            .filter(|image| image.can_download() && image.output.is_some())
            .count()
    }

    pub fn set_archive_save_result(&mut self, result: Result<(), String>) {
        let texts = i18n::texts(self.language);
        self.archive_save_error = result.err().map(|error| texts.save_archive_failed(&error));
    }

    pub fn save_archive(&mut self, bytes: &[u8], destination: &Path) {
        self.set_archive_save_result(
            std::fs::write(destination, bytes).map_err(|error| error.to_string()),
        );
    }

    pub fn reprocess_outdated(&mut self) -> usize {
        let mut count = 0;
        for image in self.images.iter_mut().filter(|image| image.outdated) {
            image.outdated = false;
            image.status = ProcessingStatus::Pending;
            image.output = None;
            count += 1;
        }
        count
    }

    pub fn take_pending(&mut self) -> Vec<PathBuf> {
        let slots = self.jobs.limit.saturating_sub(self.jobs.running);
        let paths: Vec<PathBuf> = self
            .images
            .iter_mut()
            .filter(|image| image.status == ProcessingStatus::Pending)
            .take(slots)
            .map(|image| {
                image.start_processing();
                image.path.clone()
            })
            .collect();
        self.jobs.running += paths.len();
        paths
    }

    pub fn start_pending(&mut self) -> bool {
        let paths = self.take_pending();
        for path in &paths {
            if let Err(error) =
                self.jobs
                    .spawn(path.clone(), self.settings, self.settings_generation)
            {
                self.apply_result(JobResult {
                    path: path.clone(),
                    generation: self.settings_generation,
                    result: Err(ProcessingError::StartFailed(error.to_string())),
                });
            }
        }
        !paths.is_empty()
    }

    pub fn save_output(&mut self, source: &Path, destination: &Path) {
        let texts = i18n::texts(self.language);
        let result = self
            .images
            .iter()
            .find(|image| image.path == source)
            .and_then(|image| image.output.as_ref())
            .ok_or_else(|| texts.no_result.to_string())
            .and_then(|output| {
                std::fs::write(destination, &output.bytes).map_err(|error| error.to_string())
            });
        self.set_save_result(source, result);
    }

    pub fn set_save_result(&mut self, source: &Path, result: Result<(), String>) {
        let texts = i18n::texts(self.language);
        if let Some(image) = self.images.iter_mut().find(|image| image.path == source) {
            image.save_error = result.err().map(|error| texts.save_failed(&error));
        }
    }

    pub fn receive_results(&mut self) -> bool {
        let mut changed = false;
        while let Some(job) = self.jobs.try_recv() {
            changed |= self.apply_result(job);
        }
        changed
    }

    pub fn apply_result(&mut self, job: JobResult) -> bool {
        self.jobs.running = self.jobs.running.saturating_sub(1);
        if job.generation != self.settings_generation {
            return false;
        }
        let Some(image) = self.images.iter_mut().find(|image| image.path == job.path) else {
            return false;
        };
        if image.status != ProcessingStatus::Processing {
            return false;
        }
        match job.result {
            Ok(output) => {
                image.complete(output);
                image.output_settings = Some(self.settings);
            }
            Err(error) => image.fail(error.message(i18n::texts(self.language))),
        }
        true
    }
}

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |metadata| metadata.len())
}

pub fn format_size(bytes: u64) -> String {
    let (value, unit) = size_parts(bytes);
    format!("{value} {unit}")
}

pub fn size_parts(bytes: u64) -> (String, &'static str) {
    const UNITS: [&str; 3] = ["KB", "MB", "GB"];
    if bytes < 1024 {
        return (bytes.to_string(), "B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    (format!("{value:.1}"), UNITS[unit])
}

pub struct ImagesSummary {
    pub count: usize,
    pub total_bytes: u64,
}

impl ImagesSummary {
    pub fn label(&self, texts: &Texts) -> String {
        let (value, unit) = self.size();
        format!("{} / {value} {unit}", texts.image_count(self.count))
    }

    pub fn size(&self) -> (String, &'static str) {
        size_parts(self.total_bytes)
    }
}

pub fn summarize_images(images: &[InputImage]) -> Option<ImagesSummary> {
    if images.is_empty() {
        return None;
    }
    Some(ImagesSummary {
        count: images.len(),
        total_bytes: images.iter().map(|image| image.size_bytes).sum(),
    })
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
    use std::sync::Arc;

    use rune::ImageCache;

    use super::{
        InputImage, ProcessedOutput, ProcessingStatus, State, format_size, is_image_path,
        size_parts, summarize_images,
    };
    use crate::i18n::{ENGLISH, SPANISH};
    use crate::jobs::{JobResult, Jobs};
    use crate::locale::Language;
    use crate::processing::ProcessingError;
    use crate::settings::{OptimizationLevel, OutputFormat, ProcessingSettings};

    fn paths(state: &State) -> Vec<PathBuf> {
        state
            .images
            .iter()
            .map(|image| image.path.clone())
            .collect()
    }

    fn image(size_bytes: u64) -> InputImage {
        InputImage {
            path: PathBuf::from("image.png"),
            size_bytes,
            thumbnail: None,
            revealed: false,
            status: ProcessingStatus::Pending,
            output: None,
            output_settings: None,
            outdated: false,
            save_error: None,
        }
    }

    fn output(final_size_bytes: u64) -> ProcessedOutput {
        ProcessedOutput {
            bytes: Vec::new(),
            final_size_bytes,
        }
    }

    fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("optimage-state-{name}"));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn starts_with_detected_language() {
        let state = State::default();

        assert_eq!(state.language, crate::locale::detect_language());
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
    fn starts_with_default_processing_settings() {
        let state = State::default();

        assert_eq!(state.settings, ProcessingSettings::default());
    }

    #[test]
    fn updates_output_format_and_keeps_the_level() {
        let mut state = State::default();

        state.set_output_format(OutputFormat::Jpeg);

        assert_eq!(state.settings.output_format, OutputFormat::Jpeg);
        assert_eq!(
            state.settings.optimization_level,
            OptimizationLevel::Balanced
        );
    }

    #[test]
    fn updates_optimization_level_and_keeps_the_format() {
        let mut state = State::default();

        state.set_optimization_level(OptimizationLevel::MaxQuality);

        assert_eq!(
            state.settings.optimization_level,
            OptimizationLevel::MaxQuality
        );
        assert_eq!(state.settings.output_format, OutputFormat::Original);
    }

    #[test]
    fn removes_the_matching_image_and_keeps_the_order_of_the_others() {
        let mut state = State::default();
        state.add_images([
            PathBuf::from("a.png"),
            PathBuf::from("b.jpg"),
            PathBuf::from("c.webp"),
        ]);

        state.remove_image(Path::new("b.jpg"));

        assert_eq!(
            paths(&state),
            [PathBuf::from("a.png"), PathBuf::from("c.webp")]
        );
    }

    #[test]
    fn removing_a_missing_image_leaves_the_state_unchanged() {
        let mut state = State::default();
        state.add_images([PathBuf::from("a.png")]);

        state.remove_image(Path::new("missing.png"));

        assert_eq!(paths(&state), [PathBuf::from("a.png")]);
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
    fn requests_a_thumbnail_for_each_image_when_the_cache_is_attached() {
        let path = temp_file("thumbnail.png", &[0; 16]);
        let mut state = State {
            thumbnails: Some(ImageCache::new(Arc::new(|| {}))),
            ..State::default()
        };

        state.add_images([path.clone()]);

        assert!(state.images[0].thumbnail.is_some());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn images_have_no_thumbnail_without_a_cache() {
        let mut state = State::default();

        state.add_images([PathBuf::from("optimage-missing-file.png")]);

        assert!(state.images[0].thumbnail.is_none());
        assert!(state.images[0].ready_thumbnail().is_none());
    }

    #[test]
    fn pending_thumbnails_are_not_revealed() {
        let mut state = State {
            thumbnails: Some(ImageCache::new(Arc::new(|| {}))),
            ..State::default()
        };
        state.add_images([PathBuf::from("optimage-missing-file.png")]);

        assert!(!state.reveal_ready_thumbnails());
        assert!(!state.images[0].revealed);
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
    fn size_parts_split_value_from_unit() {
        assert_eq!(size_parts(512), ("512".to_string(), "B"));
        assert_eq!(size_parts(1536), ("1.5".to_string(), "KB"));
        assert_eq!(size_parts(3 * 1024 * 1024), ("3.0".to_string(), "MB"));
    }

    #[test]
    fn summary_is_none_without_images() {
        assert!(summarize_images(&[]).is_none());
    }

    #[test]
    fn summary_counts_one_image_with_singular_label() {
        let summary = summarize_images(&[image(512)]).unwrap();

        assert_eq!(summary.count, 1);
        assert_eq!(summary.label(&SPANISH), "1 imagen / 512 B");
        assert_eq!(summary.label(&ENGLISH), "1 image / 512 B");
        assert_eq!(summary.size(), ("512".to_string(), "B"));
    }

    #[test]
    fn summary_sums_sizes_with_plural_label() {
        let images = [image(1024), image(1536), image(2048)];

        let summary = summarize_images(&images).unwrap();

        assert_eq!(summary.count, 3);
        assert_eq!(summary.total_bytes, 4608);
        assert_eq!(summary.label(&SPANISH), "3 imágenes / 4.5 KB");
        assert_eq!(summary.label(&ENGLISH), "3 images / 4.5 KB");
        assert_eq!(summary.size(), ("4.5".to_string(), "KB"));
    }

    #[test]
    fn downloadable_count_includes_done_outputs_and_outdated_results_only() {
        let mut state = State::default();
        state.add_images([
            PathBuf::from("done.png"),
            PathBuf::from("outdated.png"),
            PathBuf::from("pending.png"),
            PathBuf::from("failed.png"),
        ]);
        state.images[0].complete(output(1));
        state.images[1].complete(output(1));
        state.images[1].outdated = true;
        state.images[3].fail("unsupported".to_string());

        assert_eq!(state.downloadable_count(), 2);
    }

    #[test]
    fn downloadable_count_requires_a_processed_output() {
        let mut state = State::default();
        state.add_images([PathBuf::from("done-without-output.png")]);
        state.images[0].status = ProcessingStatus::Done;

        assert_eq!(state.downloadable_count(), 0);
    }

    #[test]
    fn new_images_start_pending_without_output() {
        let mut state = State::default();

        state.add_images([PathBuf::from("optimage-missing-file.png")]);

        assert_eq!(state.images[0].status, ProcessingStatus::Pending);
        assert!(state.images[0].output.is_none());
        assert!(!state.images[0].can_download());
    }

    #[test]
    fn processing_moves_from_pending_to_done() {
        let mut image = image(1000);

        image.start_processing();
        assert_eq!(image.status, ProcessingStatus::Processing);
        assert!(!image.can_download());

        image.complete(output(600));
        assert_eq!(image.status, ProcessingStatus::Done);
        assert_eq!(image.output, Some(output(600)));
        assert!(image.can_download());
    }

    #[test]
    fn failed_processing_keeps_the_reason_and_drops_output() {
        let mut image = image(1000);
        image.complete(output(600));

        image.fail("formato no optimizable".to_string());

        assert_eq!(
            image.status,
            ProcessingStatus::Failed("formato no optimizable".to_string())
        );
        assert!(image.output.is_none());
        assert!(!image.can_download());
    }

    #[test]
    fn reduction_percent_is_relative_to_the_original_size() {
        let mut image = image(1000);
        image.complete(output(250));

        assert_eq!(image.reduction_percent(), Some(75.0));
        assert!(!image.is_regression());
    }

    #[test]
    fn reduction_percent_is_none_without_output() {
        assert_eq!(image(1000).reduction_percent(), None);
    }

    #[test]
    fn reduction_percent_is_none_when_the_original_is_empty() {
        let mut image = image(0);
        image.complete(output(100));

        assert_eq!(image.reduction_percent(), None);
        assert!(!image.is_regression());
    }

    #[test]
    fn reduction_percent_is_zero_when_the_size_does_not_change() {
        let mut image = image(1000);
        image.complete(output(1000));

        assert_eq!(image.reduction_percent(), Some(0.0));
        assert!(!image.is_regression());
    }

    #[test]
    fn reduction_percent_is_negative_when_the_file_grows() {
        let mut image = image(1000);
        image.complete(output(1500));

        assert_eq!(image.reduction_percent(), Some(-50.0));
        assert!(image.is_regression());
        assert!(image.can_download());
    }

    fn queue_of(limit: usize, count: usize) -> State {
        let mut state = State {
            jobs: Jobs::with_limit(limit),
            ..State::default()
        };
        state.add_images((0..count).map(|index| PathBuf::from(format!("img-{index}.png"))));
        state
    }

    fn done(path: &str) -> JobResult {
        JobResult {
            path: PathBuf::from(path),
            generation: 0,
            result: Ok(output(500)),
        }
    }

    #[test]
    fn changing_a_setting_requeues_images_being_processed() {
        let mut state = queue_of(1, 2);
        state.take_pending();

        state.set_optimization_level(OptimizationLevel::Fast);

        assert_eq!(state.images[0].status, ProcessingStatus::Pending);
        assert!(state.take_pending().is_empty());
    }

    #[test]
    fn a_result_from_before_a_settings_change_is_discarded() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.set_optimization_level(OptimizationLevel::Fast);

        assert!(!state.apply_result(done("img-0.png")));

        assert_eq!(state.images[0].status, ProcessingStatus::Pending);
        assert!(state.images[0].output.is_none());
        assert_eq!(state.jobs.running, 0);
    }

    #[test]
    fn the_requeued_image_takes_the_new_result_after_its_old_job_ends() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.set_optimization_level(OptimizationLevel::Fast);
        state.apply_result(done("img-0.png"));
        assert_eq!(state.take_pending(), [PathBuf::from("img-0.png")]);

        assert!(state.apply_result(JobResult {
            path: PathBuf::from("img-0.png"),
            generation: state.settings_generation,
            result: Ok(output(300)),
        }));

        assert_eq!(state.images[0].status, ProcessingStatus::Done);
        assert_eq!(state.images[0].output, Some(output(300)));
    }

    #[test]
    fn an_old_result_does_not_finish_a_requeued_image() {
        let mut state = queue_of(2, 1);
        state.take_pending();
        state.set_optimization_level(OptimizationLevel::Fast);
        state.take_pending();

        assert!(!state.apply_result(done("img-0.png")));

        assert_eq!(state.images[0].status, ProcessingStatus::Processing);
        assert_eq!(state.jobs.running, 1);
    }

    #[test]
    fn takes_pending_images_up_to_the_concurrency_limit() {
        let mut state = queue_of(2, 5);

        let started = state.take_pending();

        assert_eq!(
            started,
            [PathBuf::from("img-0.png"), PathBuf::from("img-1.png")]
        );
        assert_eq!(state.images[0].status, ProcessingStatus::Processing);
        assert_eq!(state.images[2].status, ProcessingStatus::Pending);
        assert!(state.take_pending().is_empty());
    }

    #[test]
    fn a_finished_job_frees_a_slot_for_the_next_pending_image() {
        let mut state = queue_of(2, 3);
        state.take_pending();

        assert!(state.apply_result(done("img-0.png")));

        assert_eq!(state.images[0].status, ProcessingStatus::Done);
        assert_eq!(state.take_pending(), [PathBuf::from("img-2.png")]);
    }

    #[test]
    fn a_failed_job_marks_the_image_as_failed_and_frees_its_slot() {
        let mut state = queue_of(1, 2);
        state.language = Language::Spanish;
        state.take_pending();

        state.apply_result(JobResult {
            path: PathBuf::from("img-0.png"),
            generation: 0,
            result: Err(ProcessingError::InvalidPng("truncado".to_string())),
        });

        assert_eq!(
            state.images[0].status,
            ProcessingStatus::Failed("PNG inválido: truncado".to_string())
        );
        assert_eq!(state.take_pending(), [PathBuf::from("img-1.png")]);
    }

    #[test]
    fn the_result_of_a_removed_image_is_discarded() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.remove_image(Path::new("img-0.png"));

        assert!(!state.apply_result(done("img-0.png")));

        assert!(state.images.is_empty());
        assert_eq!(state.jobs.running, 0);
    }

    #[test]
    fn a_result_does_not_overwrite_an_image_re_added_while_it_was_processing() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.remove_image(Path::new("img-0.png"));
        state.add_images([PathBuf::from("img-0.png")]);

        assert!(!state.apply_result(done("img-0.png")));

        assert_eq!(state.images[0].status, ProcessingStatus::Pending);
        assert!(state.images[0].output.is_none());
    }

    fn done_image_with_bytes(state: &mut State, name: &str, bytes: &[u8]) {
        state.add_images([PathBuf::from(name)]);
        state.images[0].complete(ProcessedOutput {
            bytes: bytes.to_vec(),
            final_size_bytes: bytes.len() as u64,
        });
    }

    #[test]
    fn changing_a_setting_marks_only_finished_images_as_outdated() {
        let mut state = State::default();
        done_image_with_bytes(&mut state, "done.png", &[1]);
        state.add_images([
            PathBuf::from("pending.png"),
            PathBuf::from("processing.png"),
        ]);
        state.images[2].start_processing();

        state.set_optimization_level(OptimizationLevel::Fast);

        assert!(state.images[0].outdated);
        assert!(!state.images[1].outdated);
        assert!(!state.images[2].outdated);
        assert_eq!(state.outdated_count(), 1);
    }

    #[test]
    fn reselecting_the_current_settings_marks_nothing() {
        let mut state = State::default();
        done_image_with_bytes(&mut state, "done.png", &[1]);

        state.set_output_format(OutputFormat::Original);
        state.set_optimization_level(OptimizationLevel::Balanced);

        assert_eq!(state.outdated_count(), 0);
        assert!(!state.images[0].outdated);
    }

    #[test]
    fn outdated_images_keep_their_output_until_reprocessed() {
        let mut state = State::default();
        done_image_with_bytes(&mut state, "done.png", &[1, 2]);

        state.set_output_format(OutputFormat::Jpeg);

        assert!(state.images[0].outdated);
        assert!(state.images[0].can_download());
        assert_eq!(state.images[0].output.as_ref().unwrap().bytes, [1, 2]);
    }

    #[test]
    fn returning_to_the_settings_of_the_output_clears_outdated() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.apply_result(done("img-0.png"));

        state.set_optimization_level(OptimizationLevel::Fast);
        assert!(state.images[0].outdated);
        state.set_optimization_level(OptimizationLevel::Balanced);

        assert!(!state.images[0].outdated);
        assert_eq!(state.outdated_count(), 0);
        assert!(state.images[0].can_download());
    }

    #[test]
    fn returning_the_output_format_to_the_original_clears_outdated() {
        let mut state = queue_of(1, 1);
        state.take_pending();
        state.apply_result(done("img-0.png"));

        state.set_output_format(OutputFormat::Jpeg);
        state.set_output_format(OutputFormat::Original);

        assert_eq!(state.outdated_count(), 0);
    }

    #[test]
    fn reprocessing_requeues_outdated_images_and_drops_their_output() {
        let mut state = State::default();
        done_image_with_bytes(&mut state, "done.png", &[1, 2]);
        state.set_optimization_level(OptimizationLevel::Fast);

        assert_eq!(state.reprocess_outdated(), 1);

        assert_eq!(state.images[0].status, ProcessingStatus::Pending);
        assert!(state.images[0].output.is_none());
        assert!(!state.images[0].outdated);
        assert_eq!(state.outdated_count(), 0);
        assert_eq!(state.take_pending(), [PathBuf::from("done.png")]);
    }

    #[test]
    fn saving_writes_the_processed_bytes_to_the_chosen_path() {
        let destination = std::env::temp_dir().join("optimage-state-saved.png");
        let mut state = State::default();
        done_image_with_bytes(&mut state, "optimage-save-source.png", &[1, 2, 3]);

        state.save_output(Path::new("optimage-save-source.png"), &destination);

        assert_eq!(std::fs::read(&destination).unwrap(), [1, 2, 3]);
        assert!(state.images[0].save_error.is_none());
        assert_eq!(state.images[0].status, ProcessingStatus::Done);
        std::fs::remove_file(destination).unwrap();
    }

    #[test]
    fn a_failed_write_keeps_the_processing_status_and_reports_the_error() {
        let destination = std::env::temp_dir()
            .join("optimage-missing-dir")
            .join("saved.png");
        let mut state = State::default();
        done_image_with_bytes(&mut state, "optimage-save-source.png", &[1, 2, 3]);

        state.save_output(Path::new("optimage-save-source.png"), &destination);

        assert!(state.images[0].save_error.is_some());
        assert_eq!(state.images[0].status, ProcessingStatus::Done);
        assert!(state.images[0].can_download());
    }

    #[test]
    fn saving_an_image_without_output_reports_the_error() {
        let mut state = State::default();
        state.add_images([PathBuf::from("optimage-save-source.png")]);

        state.save_output(
            Path::new("optimage-save-source.png"),
            &std::env::temp_dir().join("optimage-never-written.png"),
        );

        assert!(state.images[0].save_error.is_some());
    }

    #[test]
    fn save_errors_follow_the_current_language() {
        let mut state = State {
            language: Language::English,
            ..State::default()
        };
        state.add_images([PathBuf::from("a.png")]);

        state.save_output(
            Path::new("a.png"),
            &std::env::temp_dir().join("optimage-never-written.png"),
        );
        assert_eq!(
            state.images[0].save_error.as_deref(),
            Some("Could not save: the image has no result")
        );

        state.language = Language::Spanish;
        state.set_save_result(Path::new("a.png"), Err("disco lleno".to_string()));
        assert_eq!(
            state.images[0].save_error.as_deref(),
            Some("No se pudo guardar: disco lleno")
        );
    }

    #[test]
    fn a_successful_save_clears_the_previous_error() {
        let mut state = State::default();
        state.add_images([PathBuf::from("a.png")]);
        state.set_save_result(Path::new("a.png"), Err("disco lleno".to_string()));

        state.set_save_result(Path::new("a.png"), Ok(()));

        assert!(state.images[0].save_error.is_none());
    }

    #[test]
    fn saving_an_archive_writes_bytes_and_clears_previous_error() {
        let destination = std::env::temp_dir().join("optimage-bulk-saved.zip");
        let mut state = State::default();
        state.set_archive_save_result(Err("disco lleno".to_string()));

        state.save_archive(&[1, 2, 3], &destination);

        assert_eq!(std::fs::read(&destination).unwrap(), [1, 2, 3]);
        assert!(state.archive_save_error.is_none());
        std::fs::remove_file(destination).unwrap();
    }

    #[test]
    fn a_failed_archive_write_reports_a_localized_error() {
        let destination = std::env::temp_dir();
        let mut state = State {
            language: Language::Spanish,
            ..State::default()
        };

        state.save_archive(&[1, 2, 3], &destination);

        assert!(
            state
                .archive_save_error
                .as_deref()
                .unwrap()
                .starts_with("No se pudo crear o guardar el archivo ZIP:")
        );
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

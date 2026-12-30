use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{ZipWriter, result::ZipError};

use crate::state::InputImage;

pub fn build_archive(images: &[InputImage]) -> Result<Vec<u8>, ZipError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut used_names = HashSet::new();

    for (index, image) in images
        .iter()
        .filter(|image| image.can_download() && image.output.is_some())
        .enumerate()
    {
        let Some(output) = image.output.as_ref() else {
            continue;
        };
        let file_name = image
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("image-{}.bin", index + 1));
        let file_name = unique_archive_name(file_name, &mut used_names);

        writer.start_file(file_name, SimpleFileOptions::default())?;
        writer.write_all(&output.bytes)?;
    }

    Ok(writer.finish()?.into_inner())
}

fn unique_archive_name(candidate: String, used_names: &mut HashSet<String>) -> String {
    let path = Path::new(&candidate);
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("image");
    let extension = path.extension().and_then(|extension| extension.to_str());
    let mut name = candidate.clone();
    let mut suffix = 2;

    loop {
        if used_names.insert(name.to_lowercase()) {
            return name;
        }

        name = match extension {
            Some(extension) => format!("{stem} ({suffix}).{extension}"),
            None => format!("{candidate} ({suffix})"),
        };
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};
    use std::path::PathBuf;

    use zip::ZipArchive;

    use super::build_archive;
    use crate::state::{InputImage, ProcessedOutput, ProcessingStatus};

    fn image(path: &str, status: ProcessingStatus, bytes: Option<&[u8]>) -> InputImage {
        InputImage {
            path: PathBuf::from(path),
            size_bytes: 10,
            thumbnail: None,
            revealed: false,
            status,
            output: bytes.map(|bytes| ProcessedOutput {
                bytes: bytes.to_vec(),
                final_size_bytes: bytes.len() as u64,
            }),
            output_settings: None,
            outdated: false,
            save_error: None,
        }
    }

    #[test]
    fn archive_contains_downloadable_outputs_and_omits_pending_and_failed_images() {
        let images = [
            image("processed.png", ProcessingStatus::Done, Some(&[1, 2, 3])),
            image("pending.jpg", ProcessingStatus::Pending, None),
            image(
                "failed.webp",
                ProcessingStatus::Failed("unsupported".to_string()),
                None,
            ),
        ];

        let bytes = build_archive(&images).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();

        assert_eq!(archive.len(), 1);
        let mut file = archive.by_name("processed.png").unwrap();
        let mut contents = Vec::new();
        file.read_to_end(&mut contents).unwrap();
        assert_eq!(contents, [1, 2, 3]);
    }

    #[test]
    fn archive_includes_outdated_results_that_remain_downloadable() {
        let mut outdated = image("outdated.png", ProcessingStatus::Done, Some(&[4, 5]));
        outdated.outdated = true;

        let bytes = build_archive(&[outdated]).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();

        assert_eq!(archive.len(), 1);
        assert_eq!(archive.by_name("outdated.png").unwrap().size(), 2);
    }

    #[test]
    fn duplicate_source_filenames_are_disambiguated_and_keep_extensions() {
        let images = [
            image("first/photo.png", ProcessingStatus::Done, Some(&[1])),
            image("second/photo.png", ProcessingStatus::Done, Some(&[2])),
        ];

        let bytes = build_archive(&images).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();

        assert_eq!(archive.len(), 2);
        let mut first = Vec::new();
        archive
            .by_name("photo.png")
            .unwrap()
            .read_to_end(&mut first)
            .unwrap();
        let mut second = Vec::new();
        archive
            .by_name("photo (2).png")
            .unwrap()
            .read_to_end(&mut second)
            .unwrap();
        assert_eq!(first, [1]);
        assert_eq!(second, [2]);
    }

    #[test]
    fn archive_names_are_unique_even_when_source_names_differ_only_by_case() {
        let images = [
            image("first/Photo.JPG", ProcessingStatus::Done, Some(&[1])),
            image("second/photo.jpg", ProcessingStatus::Done, Some(&[2])),
        ];

        let bytes = build_archive(&images).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();

        assert_eq!(archive.len(), 2);
        assert!(archive.by_name("Photo.JPG").is_ok());
        assert!(archive.by_name("photo (2).jpg").is_ok());
    }
}

//! Versioned native project persistence for Engineering Studio.

use anyhow::{Context, Result};
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use studio_document::Document;

const FORMAT_VERSION: u64 = 1;
static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize)]
struct ProjectFile<'a> {
    format_version: u64,
    document: &'a Document,
}

/// Encodes a validated document as a versioned native project.
pub fn encode_document(document: &Document) -> Result<Vec<u8>> {
    document.validate()?;
    serde_json::to_vec_pretty(&ProjectFile {
        format_version: FORMAT_VERSION,
        document,
    })
    .context("failed to encode project document")
}

/// Decodes a native project and validates its document before returning it.
pub fn decode_document(bytes: &[u8]) -> Result<Document> {
    let envelope: serde_json::Value =
        serde_json::from_slice(bytes).context("project file is not valid JSON")?;
    let version = envelope
        .get("format_version")
        .and_then(serde_json::Value::as_u64)
        .context("project file is missing a valid format version")?;

    if version != FORMAT_VERSION {
        anyhow::bail!("unsupported project format version: {version}");
    }

    let value = envelope
        .get("document")
        .cloned()
        .context("project file is missing its document")?;
    let document: Document =
        serde_json::from_value(value).context("project document is malformed")?;
    document.validate()?;
    Ok(document)
}

/// Saves through a temporary sibling file before replacing the target.
pub fn save_document(path: impl AsRef<Path>, document: &Document) -> Result<()> {
    let path = path.as_ref();
    let bytes = encode_document(document)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .context("project path must include a file name")?
        .to_string_lossy();
    let sequence = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        sequence
    ));

    let write_result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .context("failed to create temporary project file")?;
        file.write_all(&bytes)
            .context("failed to write temporary project file")?;
        file.sync_all()
            .context("failed to sync temporary project file")?;
        Ok(())
    })();

    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }

    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(error).context("failed to replace project file");
    }

    Ok(())
}

/// Loads a project file and validates its contents.
pub fn load_document(path: impl AsRef<Path>) -> Result<Document> {
    let bytes = fs::read(path.as_ref()).context("failed to read project file")?;
    decode_document(&bytes)
}

#[cfg(test)]
mod tests {
    use super::{decode_document, encode_document, load_document, save_document};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use studio_core::EngineeringDiscipline;
    use studio_document::{Document, DrawingEntity, Layer};
    use studio_geometry::{Geometry2, Point2, Segment2};

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn sample_document() -> anyhow::Result<Document> {
        let mut document = Document::new(
            "project-1",
            "House plan",
            EngineeringDiscipline::Architecture,
        );
        document.add_layer(Layer::new("walls", "Walls")?)?;
        let geometry = Geometry2::Segment(Segment2::new(
            Point2::new(0.0, 0.0)?,
            Point2::new(10.0, 5.0)?,
        )?);
        document.add_entity(DrawingEntity::new("wall-1", "walls", geometry)?)?;
        Ok(document)
    }

    fn temporary_path() -> PathBuf {
        let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "engineering-studio-{}-{sequence}.estudio",
            std::process::id()
        ))
    }

    #[test]
    fn round_trips_a_document() -> anyhow::Result<()> {
        let document = sample_document()?;
        let encoded = encode_document(&document)?;
        let decoded = decode_document(&encoded)?;

        assert_eq!(decoded, document);
        Ok(())
    }

    #[test]
    fn rejects_malformed_project_data() {
        assert!(decode_document(b"{").is_err());
        assert!(decode_document(br#"{"format_version":1}"#).is_err());
    }

    #[test]
    fn rejects_unsupported_format_versions() {
        let bytes = br#"{"format_version":2,"document":{}}"#;

        assert!(decode_document(bytes).is_err());
    }

    #[test]
    fn rejects_documents_with_invalid_layer_references() -> anyhow::Result<()> {
        let mut document = sample_document()?;
        document.layers.clear();

        assert!(encode_document(&document).is_err());
        Ok(())
    }

    #[test]
    fn saves_and_loads_project_files() -> anyhow::Result<()> {
        let path = temporary_path();
        let document = sample_document()?;

        save_document(&path, &document)?;
        let loaded = load_document(&path)?;
        fs::remove_file(path)?;

        assert_eq!(loaded, document);
        Ok(())
    }
}

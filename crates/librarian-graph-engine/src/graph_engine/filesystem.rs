//! File-backed evidence checks. Relative paths retain the CLI's current-directory semantics.
use librarian_core::catalog::{Id, Notice};
use super::{capture, metrics, nature, CaptureLink, Source};
use sha2::{Digest, Sha256};
use std::fs;

// The result of a local check. Not a guarantee of immutability.
pub struct CheckedCapture {
    record: serde_json::Value,
    report: String,
    output_path: std::path::PathBuf,
}

fn check_capture_document(link: &CaptureLink) -> Result<CheckedCapture, Notice> {
    let path = std::path::Path::new(&link.path);
    let bytes = fs::read(path).map_err(|e| Notice::new(Id::CaptureCheckFailed).with("check", "read").with("cause", e.to_string()))?;
    metrics::add("record_link_read", bytes.len());
    if format!("{:x}", Sha256::digest(&bytes)) != link.sha256 {
        return Err(Notice::new(Id::CaptureCheckFailed).with("check", "record_hash_differs_from_dossier"));
    }
    let record: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| Notice::new(Id::CaptureCheckFailed).with("check", "read").with("cause", e.to_string()))?;
    if record["run_id"] != link.run_id || link.run_id.trim().is_empty() {
        return Err(Notice::new(Id::CaptureCheckFailed).with("check", "run_id_differs"));
    }
    let output_path = path
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .join("saida.bin");
    let report = capture::validate(path)?;
    Ok(CheckedCapture {
        record,
        report,
        output_path,
    })
}

fn check_source_capture_output(
    source_path: &str,
    source_hash: &str,
    checked: &CheckedCapture,
) -> Result<(), Notice> {
    if fs::canonicalize(source_path).map_err(|e| Notice::new(Id::CaptureCheckFailed).with("check", "read").with("cause", e.to_string()))?
        != fs::canonicalize(&checked.output_path).map_err(|e| Notice::new(Id::CaptureCheckFailed).with("check", "read").with("cause", e.to_string()))?
        || checked.record["output"]["sha256"] != source_hash
    {
        return Err(Notice::new(Id::CaptureCheckFailed).with("check", "source_is_not_the_output"));
    }
    Ok(())
}

pub type CaptureCache =
    std::collections::HashMap<(std::path::PathBuf, String, String), CheckedCapture>;

fn capture_key(link: &CaptureLink) -> Result<(std::path::PathBuf, String, String), Notice> {
    // Not canonicalized: the declared folder decides where saida.bin is.
    let path = std::env::current_dir()
        .map_err(|e| Notice::new(Id::CaptureCheckFailed).with("check", "read").with("cause", e.to_string()))?
        .join(&link.path);
    Ok((path, link.sha256.clone(), link.run_id.clone()))
}

pub fn validate_capture_link(source: &Source) -> Result<Option<serde_json::Value>, Notice> {
    validate_capture_link_cached(source, &mut CaptureCache::new())
}

pub fn validate_capture_link_cached(
    source: &Source,
    documents: &mut CaptureCache,
) -> Result<Option<serde_json::Value>, Notice> {
    let Some(link) = &source.capture else {
        return Ok(None);
    };
    metrics::add("capture_link", 0);
    if nature::of(source)? != nature::Nature::ExecutionRecord || source.execution.is_some() {
        return Err(Notice::new(Id::CaptureCheckFailed).with("check", "capture_requires_test_run").with("source", source.id.as_str()));
    }
    validate_source_version(source)?;
    let source_path = source
        .path
        .as_ref()
        .ok_or(Notice::new(Id::CaptureCheckFailed).with("check", "capture_requires_path_and_sha256"))?;
    let source_hash = source
        .sha256
        .as_ref()
        .ok_or(Notice::new(Id::CaptureCheckFailed).with("check", "capture_requires_sha256"))?;
    let checked = match documents.entry(capture_key(link)?) {
        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::hash_map::Entry::Vacant(entry) => {
            entry.insert(check_capture_document(link)?)
        }
    };
    check_source_capture_output(source_path, source_hash, &checked)?;
    let record = &checked.record;
    let report = &checked.report;
    Ok(Some(serde_json::json!({
        "status": "capture_and_source_match",
        "record": link,
        "result": record["result"],
        "checked": ["record_sha256", "run_id", "source_output_path", "source_sha256_and_lines", "output_bytes_and_sha256", "source_comparisons_and_current_files"],
        "report": report,
        "scope": "Local check at the time of reading, without an atomic snapshot. Does not authenticate execution, does not prove compiled bytes and does not check the meaning of the card. Dates and environment get only a basic check. Unavailable sources have no current file checked."
    })))
}

pub fn validate_source_content(source: &Source, bytes: &[u8]) -> Result<(), Notice> {
    let expected = match &source.sha256 {
        Some(hash) => hash,
        None => return Err(Notice::new(Id::SourceChanged).with("check", "sha256_missing").with("source", source.id.as_str())),
    };
    let actual = format!("{:x}", Sha256::digest(bytes));
    if actual != *expected {
        return Err(Notice::new(Id::SourceChanged).with("check", "sha256_differs").with("source", source.id.as_str()));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|error| Notice::new(Id::SourceChanged).with("check", "not_utf8").with("source", source.id.as_str()).with("cause", error.to_string()))?;
    if !text.lines().eq(source.lines.iter().map(String::as_str)) {
        return Err(Notice::new(Id::SourceChanged).with("check", "lines_differ").with("source", source.id.as_str()));
    }
    Ok(())
}

// The current format separates the header from the rest by an empty line.
// Fields are not searched for in the command output, which may hold similar text.
pub fn validate_source_version(source: &Source) -> Result<(), Notice> {
    match (&source.path, &source.sha256) {
        (None, None) => Ok(()),
        (Some(path), Some(_)) => {
            let bytes = fs::read(path).map_err(|error| {
                Notice::new(Id::SourceChanged).with("check", "unreadable").with("source", source.id.as_str()).with("path", path.as_str()).with("cause", error.to_string())
            })?;
            metrics::add("source_content_read", bytes.len());
            validate_source_content(source, &bytes)
        }
        _ => Err(Notice::new(Id::DossierInvalid).with("check", "path_and_sha256_together").with("source", source.id.as_str())),
    }
}

/// Per-operation cache; never a persistent assertion that a source is unchanged.
#[derive(Default)]
pub struct SourceChecks {
    documents: CaptureCache,
}

impl SourceChecks {
    pub fn validate(&mut self, source: &Source) -> Result<Option<serde_json::Value>, Notice> {
        validate_source_version(source)?;
        validate_capture_link_cached(source, &mut self.documents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_capture_does_not_approve_an_unrelated_source() {
        let dir = std::env::temp_dir().join(format!("capture-output-link-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let output = dir.join("saida.bin");
        let other = dir.join("other.bin");
        fs::write(&output, b"same bytes").unwrap();
        fs::write(&other, b"same bytes").unwrap();
        let hash = format!("{:x}", Sha256::digest(b"same bytes"));
        let checked = CheckedCapture {
            record: serde_json::json!({"output": {"sha256": hash}}),
            report: String::new(),
            output_path: output.clone(),
        };
        check_source_capture_output(output.to_str().unwrap(), &hash, &checked).unwrap();
        assert!(check_source_capture_output(other.to_str().unwrap(), &hash, &checked).is_err());
        assert!(
            check_source_capture_output(output.to_str().unwrap(), &"0".repeat(64), &checked)
                .is_err()
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

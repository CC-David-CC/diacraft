//! Bounded scene JSON recognition, without a retained JSON value tree.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
mod error;
mod json;
mod limits;
mod setting;
pub use error::{ErrorKind, ImportError};
pub use limits::Limits;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Scene,
    Clipboard,
}

/// Recognizes the top-level discriminator, independent of field order and filename.
pub fn sniff(bytes: &[u8]) -> Option<Form> {
    let bytes = json::clean(bytes);
    // Recognition is bounded even when called before admission on an oversized input.
    let bytes = bytes.get(..bytes.len().min(64 << 20)).unwrap_or(bytes);
    let mut form = None;
    // A recognized discriminator owns a damaged tail too; inspect supplies its refusal.
    let _ = json::object(bytes, |key, range| {
        if key == "type" {
            let raw = bytes.get(range).ok_or_else(ImportError::malformed)?;
            if raw.len() <= 128 {
                let kind: String = serde_json::from_slice(raw).map_err(|_| ImportError::malformed())?;
                form = match kind.as_str() {
                    "excalidraw" => Some(Form::Scene),
                    // The second is what the source editor's programming interface writes.
                    "excalidraw/clipboard" | "excalidraw-api/clipboard" => Some(Form::Clipboard),
                    _ => form,
                };
            }
        }
        Ok(())
    });
    form
}

/// Validates bounded syntax and the supported envelope without constructing a drawing.
pub fn inspect(bytes: &[u8], limits: &Limits) -> Result<Form, ImportError> {
    inspect_counted(bytes, limits, &mut ReadWork::default())
}
fn inspect_counted(bytes: &[u8], limits: &Limits, work: &mut ReadWork) -> Result<Form, ImportError> {
    if bytes.len() > limits.max_file_bytes.min(64 << 20) {
        return Err(ImportError::new(ErrorKind::TooLarge, "scenejson_too_large", "the scene exceeds the input byte limit"));
    }
    let bytes = json::clean(bytes);
    json::preflight(bytes, limits, work)?;
    let mut seen = std::collections::BTreeSet::new();
    // `elements` may be left out or `null` (an empty drawing); the source editor reads no `version` either.
    let mut elements_ok = true;
    json::object(bytes, |key, range| {
        if !matches!(key, "type" | "elements" | "appState" | "files") {
            return Ok(());
        }
        if !seen.insert(key.to_owned()) {
            return Err(ImportError::malformed());
        }
        let raw = bytes.get(range).ok_or_else(ImportError::malformed)?;
        if key == "elements" {
            elements_ok = raw.first() == Some(&b'[') || raw == b"null";
        }
        Ok(())
    })?;
    let form =
        sniff(bytes).ok_or_else(|| ImportError::new(ErrorKind::NotMine, "scenejson_not_a_scene", "the JSON is not a supported scene envelope"))?;
    if !elements_ok {
        return Err(ImportError::malformed());
    }
    Ok(form)
}

mod geom;
mod legacy;
mod model;
mod paint;
mod report;
mod scene;
mod work;
pub use report::{Noted, Report};
pub use work::ReadWork;

#[derive(Debug)]
pub struct Read {
    pub doc: diacraft_doc::Document,
    pub report: Report,
}

pub fn read(bytes: &[u8], limits: &Limits) -> Result<Read, ImportError> {
    read_counted(bytes, limits, &mut ReadWork::default())
}

pub fn read_counted(bytes: &[u8], limits: &Limits, work: &mut ReadWork) -> Result<Read, ImportError> {
    *work = ReadWork::default();
    let mut budget = work::Budget::new(limits, Form::Scene);
    let count = u64::try_from(bytes.len()).map_err(|_| ImportError::limit())?;
    budget.report.work.bytes = count;
    let outcome = (|| {
        if bytes.len() > limits.max_file_bytes.min(64 << 20) {
            return Err(ImportError::new(ErrorKind::TooLarge, "scenejson_too_large", "the scene exceeds the input byte limit"));
        }
        budget.charge(count.checked_mul(8).ok_or_else(ImportError::limit)?, count.checked_mul(3).ok_or_else(ImportError::limit)?)?;
        budget.report.form = inspect_counted(bytes, limits, &mut budget.report.work)?;
        let scene = scene::decode(json::clean(bytes), &mut budget)?;
        work::indexes(&scene, &mut budget)?;
        let media = model::images::decode_referenced(json::clean(bytes), &scene, &mut budget)?;
        model::build(scene, media, &mut budget)
    })();
    *work = budget.report.work.clone();
    outcome.map(|doc| Read { doc, report: budget.report })
}

#[cfg(kani)]
mod kani_proofs;

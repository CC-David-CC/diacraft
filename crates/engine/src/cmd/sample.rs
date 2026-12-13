//! The sample diagrams as a command lists them: File, New and every other client read the same list, and `file.new` makes one of them.

use serde_json::{Value, json};

use super::{CommandSpec, always};
use crate::error::{Result, internal};
use crate::sample::{self, SAMPLES};
use crate::{Session, stencil};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(query "sample.list", "Sample Diagrams", ["File", "New"], None, "none", always, list)]
}

/// The name a stencil of a sample goes by: a built-in one's own, a bundled one's title.
fn stencil_name(id: &str) -> &'static str {
    stencil::builtin_stencil(id).map(|s| s.name).or_else(|| stencil::bundled_rows::find(id).map(|row| row.title)).unwrap_or_default()
}

/// → `{samples: [{id, name, description, stencils: [{id, name}]}]}`, in the order of the gallery. The scripts are not run.
fn list(_: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "sample.list";
    let entries = SAMPLES
        .iter()
        .map(|entry| {
            let header = sample::header(entry.script).map_err(|e| internal(ID, format!("the sample `{}`: {e}", entry.id)))?;
            let stencils: Vec<Value> = header.stencils.iter().map(|id| json!({ "id": id, "name": stencil_name(id) })).collect();
            Ok(json!({ "id": entry.id, "name": header.name, "description": header.description, "stencils": stencils }))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({ "samples": entries }))
}

//! Recalculate native cells without routing supplied paths.
use super::room::Room;
use diacraft_doc::Document;
use diacraft_scenejson::{ErrorKind, ImportError, Noted, Report};
fn short() -> ImportError {
    ImportError {
        kind: ErrorKind::OutOfMemory,
        class: "scenejson_out_of_memory",
        words: "there is not enough memory to finish the scene drawing".to_owned(),
    }
}
pub(super) fn finish(doc: &mut Document, report: &mut Report, available: u64) -> Result<(), ImportError> {
    let room = Room::new(doc, available).ok_or_else(short)?;
    let done = room.enter(|| diacraft_calc::commit(doc, &Default::default(), crate::measure::eval_options()));
    if done.memory_exhausted || !room.accepted(doc) {
        return Err(short());
    }
    if done.budget_exhausted || done.skipped > 0 || done.refused > 0 {
        return Err(ImportError {
            kind: ErrorKind::TooComplex,
            class: "scenejson_finish_incomplete",
            words: "the scene drawing could not be fully calculated within its work limit".to_owned(),
        });
    }
    let fonts = crate::measure::measure_fonts().unwrap_or_else(|| std::sync::Arc::new(diacraft_fonts::FontDb::bundled()));
    // At most ten built-in source font names enter the table; no scan or network fetch occurs here.
    for font in doc.fonts.iter() {
        if !fonts.has_family(&font.name_u) {
            let n = report.notes.entry("scenejson_font_substituted".to_owned()).or_insert_with(|| Noted { count: 0, cases: Vec::new() });
            let count =
                doc.pages.iter().try_fold(0u64, |total, page| count_font(&page.shapes, &font.name_u, 0).map(|count| total.saturating_add(count)))?;
            n.count = n.count.saturating_add(count);
            if n.cases.len() < 5 {
                n.cases.push(crate::shown(&font.name_u, 120));
            }
        }
    }
    Ok(())
}
// Only the reader's ten built-in named families enter the table. Its text has
// explicit Character rows, including inside groups; count each visible text once.
fn count_font(shapes: &diacraft_doc::ShapeList, name: &str, depth: usize) -> Result<u64, ImportError> {
    if depth > 64 {
        return Err(ImportError {
            kind: ErrorKind::TooComplex,
            class: "scenejson_finish_incomplete",
            words: "the scene exceeds the font inspection depth limit".to_owned(),
        });
    }
    let mut count = 0u64;
    for shape in shapes {
        if shape.text.is_some()
            && shape
                .sheet
                .sections
                .iter()
                .filter(|s| s.name.as_str() == "Character")
                .flat_map(|s| s.rows.iter())
                .any(|row| row.cells.get("Font").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text() == name))
        {
            count = count.saturating_add(1);
        }
        if !shape.children.is_empty() {
            count = count.saturating_add(count_font(&shape.children, name, depth + 1)?);
        }
    }
    Ok(count)
}
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    #[test]
    fn finish_respects_process_reservation() {
        let bytes = diacraft_testkit::scenejson::encoded(&[diacraft_testkit::scenejson::rect("a", 0., 0., 96., 48.)]);
        let mut read = diacraft_scenejson::read(&bytes, &Default::default()).unwrap();
        let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
        let e = finish(&mut read.doc, &mut read.report, model).unwrap_err();
        assert_eq!(e.class, "scenejson_out_of_memory");
        assert!(e.words.contains("memory"));
    }
    #[test]
    fn missing_font_notes_count_text_shapes_not_font_families() {
        use std::sync::Arc;
        let mut a = diacraft_testkit::scenejson::rect("a", 0., 0., 96., 96.);
        a["type"] = serde_json::json!("text");
        a["text"] = serde_json::json!("first");
        a["fontFamily"] = serde_json::json!(1);
        let mut z = a.clone();
        z["id"] = serde_json::json!("z");
        let mut r = diacraft_scenejson::read(&diacraft_testkit::scenejson::encoded(&[a, z]), &Default::default()).unwrap();
        let name = "DiaCraftTestUnavailableFamily918341";
        assert!(!diacraft_fonts::FontDb::bundled().has_family(name));
        Arc::make_mut(&mut r.doc.fonts).get_mut(0).unwrap().name_u = Arc::from(name);
        for i in 0..2 {
            let shape = Arc::make_mut(r.doc.pages.get_mut(0).unwrap()).shapes.get_mut(i).unwrap();
            let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
            let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap();
            let row = Arc::make_mut(Arc::make_mut(section).rows.get_mut(0).unwrap());
            row.cells.insert(diacraft_doc::CellName::new("Font"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(name)));
        }
        finish(&mut r.doc, &mut r.report, u64::MAX).unwrap();
        assert_eq!(r.report.notes["scenejson_font_substituted"].count, 2);
    }
}

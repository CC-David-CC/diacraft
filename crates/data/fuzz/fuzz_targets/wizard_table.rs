#![no_main]

use diacraft_data::{Encoding, Error, Format, Source, TextOptions};
use diacraft_opc::PackageWriter;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&mode, bytes)) = data.split_first() else { return };
    match mode % 7 {
        0 => inspect(Source::open(Format::Csv, bytes)),
        1 => inspect(Source::open(Format::Tsv, bytes)),
        2 => inspect(Source::open(Format::Xlsx, bytes)),
        3 => text_file(bytes),
        part if bytes.len() <= 64 * 1024 => {
            // Keep the archive and relationships valid to reach worksheet, defined-name and style parsing.
            if let Some(book) = fixture(bytes, part) {
                inspect(Source::open(Format::Xlsx, &book));
            }
        }
        _ => {}
    }
});

/// A text file with the delimiter and the encoding that the first two bytes pick, or leave to the reader.
fn text_file(bytes: &[u8]) {
    let [delimiter, choice, rest @ ..] = bytes else { return };
    let options = TextOptions {
        delimiter: (*delimiter != 0).then(|| char::from(*delimiter)),
        encoding: Encoding::ALL.get(usize::from(*choice % 4)).copied(),
        tab_separated: *choice & 4 != 0,
    };
    inspect(Source::open_text(rest, options));
}

fn inspect(source: Result<Source, Error>) {
    let Ok(source) = source else { return };
    for (i, _) in source.choices().iter().take(2).enumerate() {
        for headings in [false, true] {
            let Ok(table) = source.table(i, headings) else { continue };
            assert!(table.rows.iter().all(|r| r.len() == table.headers.len()));
            let mut names: Vec<String> = table.headers.iter().map(|h| h.to_lowercase()).collect();
            names.sort_unstable();
            names.dedup();
            assert!(names.len() == table.headers.len() && names.iter().all(|n| !n.is_empty()));
            let types = source.column_types(&table);
            assert_eq!(types.len(), table.headers.len());
            for row in table.rows.iter().take(64) {
                for (cell, &ty) in row.iter().zip(&types) {
                    // A value already in its column's type stays as it is.
                    let typed = cell.typed(ty);
                    assert_eq!(typed.typed(ty), typed);
                }
            }
        }
    }
}

/// A workbook whose defined names (`part` 4), rows (5) or styles (6) are the payload.
fn fixture(payload: &[u8], part: u8) -> Option<Vec<u8>> {
    let mut archive = PackageWriter::new(
        br#"<Types><Default Extension="rels" ContentType="application/xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#,
    )
    .ok()?;
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let root = format!(r#"<Relationships><Relationship Id="b" Type="{rel}/officeDocument" Target="w.xml"/></Relationships>"#);
    let rels = format!(
        r#"<Relationships><Relationship Id="s" Type="{rel}/worksheet" Target="s.xml"/><Relationship Id="t" Type="{rel}/styles" Target="t.xml"/></Relationships>"#
    );
    let names = if part == 4 { payload } else { b"".as_slice() };
    let rows = if part == 5 { payload } else { br#"<row><c><v>1</v></c><c s="1"><v>46085.5</v></c></row>"#.as_slice() };
    let styles = if part == 6 { payload } else { br#"<cellXfs><xf numFmtId="0"/><xf numFmtId="22"/></cellXfs>"#.as_slice() };
    let wb = [br#"<workbook><sheets><sheet name="S" id="s"/></sheets><definedNames>"#.as_slice(), names, b"</definedNames></workbook>"].concat();
    let sheet = [b"<worksheet><sheetData>".as_slice(), rows, b"</sheetData></worksheet>"].concat();
    let style = [b"<styleSheet>".as_slice(), styles, b"</styleSheet>"].concat();
    for (name, xml) in
        [("/_rels/.rels", root.as_bytes()), ("/w.xml", &wb), ("/_rels/w.xml.rels", rels.as_bytes()), ("/s.xml", &sheet), ("/t.xml", &style)]
    {
        archive.add_with(name, xml, Some(false)).ok()?;
    }
    archive.finish().ok()
}

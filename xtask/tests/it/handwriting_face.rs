//! The handwriting face DiaCraft carries is the upstream file unchanged, with its licence
//! under `docs/licenses/fonts/`, its row in `ATTRIBUTION.md` and its notice in `NOTICE`, which every download carries.

use std::path::{Path, PathBuf};

use xtask::assets::{attributed, is_asset};
use xtask::sha256;

const FACE: &str = "crates/fonts/faces/handwriting/Caveat-Regular.ttf";
/// The upstream file at `googlefonts/caveat` commit `fc2a58c4d2ec864d8a2ab7e434f427b01dbe89e5`, `fonts/ttf/Caveat-Regular.ttf`.
const FACE_BYTES: usize = 297_900;
const FACE_SHA256: &str = "7af58d70e539c9195cc328617a68c9961ed804a4404b0b818989ba7c013e8776";
/// The upstream `OFL.txt` of the same commit, kept beside the face and among the licence texts.
const LICENCE_COPIES: [&str; 2] = ["crates/fonts/faces/handwriting/OFL.txt", "docs/licenses/fonts/Caveat-OFL.txt"];
const LICENCE_BYTES: usize = 4_385;
const LICENCE_SHA256: &str = "1f9d81d094273d82f3898a1ee8b598a717d050ecbf5ff7bede105b704880157b";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(path: &str) -> String {
    String::from_utf8(bytes(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_face_and_its_licence_are_the_upstream_files_unchanged() {
    let face = bytes(FACE);
    assert_eq!((face.len(), sha256(&face).as_str()), (FACE_BYTES, FACE_SHA256), "{FACE}");
    for path in LICENCE_COPIES {
        let licence = bytes(path);
        assert_eq!((licence.len(), sha256(&licence).as_str()), (LICENCE_BYTES, LICENCE_SHA256), "{path}");
    }
}

#[test]
fn the_face_has_its_attribution_row_naming_the_source_and_the_licence() {
    assert!(is_asset(FACE), "a font is an asset that needs a row");
    let table = text("ATTRIBUTION.md");
    assert!(attributed(&table).iter().any(|p| p == FACE), "no row for {FACE}");
    let row = table.lines().find(|l| l.starts_with(&format!("| `{FACE}` |"))).unwrap_or_default();
    for needed in [
        "https://github.com/googlefonts/caveat",
        "fc2a58c4d2ec864d8a2ab7e434f427b01dbe89e5",
        "SIL Open Font License 1.1",
        "docs/licenses/fonts/Caveat-OFL.txt",
        "no Reserved Font Name",
        "Pablo Impallari",
        "Caveat Project Authors",
    ] {
        assert!(row.contains(needed), "the row lacks {needed}: {row}");
    }
}

#[test]
fn the_notice_that_every_download_carries_holds_the_copyright_line_and_the_whole_licence() {
    let notice = text("NOTICE");
    let licence = text("docs/licenses/fonts/Caveat-OFL.txt");
    // The face is inside the programs, where a person cannot read its own name table, so the licence travels with them as text.
    assert!(licence.starts_with("Copyright 2014 The Caveat Project Authors"), "{licence:.80}");
    assert!(notice.contains(&licence), "NOTICE does not hold docs/licenses/fonts/Caveat-OFL.txt whole");
    assert!(notice.contains("Caveat-Regular.ttf"), "NOTICE does not name the file");
}

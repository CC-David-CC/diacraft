//! Owner ruling of 2026-12-09: the DejaVu Sans faces every build carries are the upstream files of DejaVu fonts 2.37
//! unchanged, with the release's licence under `docs/licenses/fonts/`, a row each in `ATTRIBUTION.md`, and the licence whole in `NOTICE`
//! and in both notices files `cargo xtask licenses` makes, which the desktop downloads and the web build carry.

use std::path::{Path, PathBuf};

use xtask::assets::{attributed, is_asset};
use xtask::sha256;

/// The two faces, from `ttf/` of `dejavu-fonts-ttf-2.37.tar.bz2` (SHA-256 `fa9ca4d13871dd122f61258a80d01751d603b4d3ee14095d65453b4e846e17d7`).
const FACES: [(&str, usize, &str); 2] = [
    ("crates/fonts/faces/dejavu/DejaVuSans.ttf", 757_076, "7da195a74c55bef988d0d48f9508bd5d849425c1770dba5d7bfc6ce9ed848954"),
    ("crates/fonts/faces/dejavu/DejaVuSans-Bold.ttf", 705_684, "e6476c1b80502924294eed40894c5b18e06c181444ca953e5334262df9c27724"),
];
/// The release's `LICENSE`, kept beside the faces and among the licence texts.
const LICENCE_COPIES: [&str; 2] = ["crates/fonts/faces/dejavu/LICENSE", "docs/licenses/fonts/DejaVu-LICENSE.txt"];
const LICENCE_BYTES: usize = 8_816;
const LICENCE_SHA256: &str = "7a083b136e64d064794c3419751e5c7dd10d2f64c108fe5ba161eae5e5958a93";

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
fn the_faces_and_their_licence_are_the_upstream_files_unchanged() {
    for (face, size, digest) in FACES {
        let held = bytes(face);
        assert_eq!((held.len(), sha256(&held).as_str()), (size, digest), "{face}");
    }
    for path in LICENCE_COPIES {
        let licence = bytes(path);
        assert_eq!((licence.len(), sha256(&licence).as_str()), (LICENCE_BYTES, LICENCE_SHA256), "{path}");
    }
}

#[test]
fn each_face_has_its_attribution_row_naming_the_source_and_the_licence() {
    let table = text("ATTRIBUTION.md");
    for (face, _, digest) in FACES {
        assert!(is_asset(face), "a font is an asset that needs a row");
        assert!(attributed(&table).iter().any(|p| p == face), "no row for {face}");
        let row = table.lines().find(|l| l.starts_with(&format!("| `{face}` |"))).unwrap_or_default();
        for needed in [
            "https://github.com/dejavu-fonts/dejavu-fonts",
            "version_2_37",
            "unchanged",
            digest,
            "docs/licenses/fonts/DejaVu-LICENSE.txt",
            "Bitstream",
        ] {
            assert!(row.contains(needed), "the row lacks {needed}: {row}");
        }
    }
}

#[test]
fn the_notices_every_build_carries_hold_the_whole_licence() {
    let licence = text("docs/licenses/fonts/DejaVu-LICENSE.txt");
    assert!(licence.starts_with("Fonts are (c) Bitstream (see below). DejaVu changes are in public domain."), "{licence:.80}");
    let notice = text("NOTICE");
    assert!(notice.contains(&licence), "NOTICE does not hold docs/licenses/fonts/DejaVu-LICENSE.txt whole");
    assert!(notice.contains("DejaVuSans.ttf") && notice.contains("DejaVuSans-Bold.ttf"), "NOTICE does not name the files");
    // The web build shows its own list and no NOTICE, so the licence is in both lists the licences window shows.
    for file in ["THIRD-PARTY-LICENSES.txt", "THIRD-PARTY-LICENSES-WEB.txt"] {
        assert!(text(file).contains(licence.trim_end()), "{file} does not hold the licence of DejaVu Sans");
    }
}

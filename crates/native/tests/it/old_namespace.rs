//! The namespace that builds made before the first public release wrote, `urn:io.github.one_bit.diacraft:extension`, is **not DiaCraft's** (the owner's ruling of
//! 2026-12-05: no compatibility with older DiaCraft before 1.0.0). A package whose parts are in it is refused as damaged, as a package in any other namespace is.

use diacraft_doc::Document;

use crate::util::{NS, entries, package, refused, write_doc};
use crate::zipbuild::Item;

/// The namespace those builds wrote.
const OLD: &str = "urn:io.github.one_bit.diacraft:extension";

#[test]
fn a_package_in_the_namespace_of_the_builds_before_the_first_release_is_refused() {
    let current = write_doc(&Document::new_blank());
    let old: Vec<Item> = entries(&current)
        .into_iter()
        .map(|(name, bytes)| match name.as_str() {
            "mimetype" => Item::stored(&name, &bytes),
            _ if name.ends_with(".xml") => Item::deflated(&name, String::from_utf8(bytes).unwrap().replace(NS, OLD).as_bytes()),
            _ => Item::deflated(&name, &bytes),
        })
        .collect();
    let error = refused(&package(&old));
    assert_eq!(error.class(), "manifest_malformed", "{error}");
}

//! **Bundled stencils** (to -8): the six clip art stencil files (the crops and the electrical clipart) that a program opens by their ids, as it opens a built-in
//! stencil (`stencil.open {id}`). What More Shapes, `stencil.list`, a template and a search need before a person opens one comes from the stencil index ([`rows`]): its title, and
//! each of its masters as opening the file would list it ([`Bundled::listed`]). The file itself is read like the file of any other built-in stencil (`store.rs`), and only
//! when one of its shapes is wanted. A bundled stencil is never saved over, and it is listed as built in, so closing its title closes it as a built-in one.

use std::sync::LazyLock;

use super::icon::{IconFormat, IconInfo};
use super::index;
use super::opened::{IconState, MasterEntry};
use super::tree::{self, Folder};

/// One bundled stencil.
#[derive(Debug)]
pub struct Bundled {
    /// The id `stencil.open`, `stencil.list`, a template and a drawing name it by.
    pub id: &'static str,
    /// The title the Shapes window shows: no other stencil's.
    pub title: &'static str,
    /// The folder of More Shapes it stands in.
    pub folder: &'static Folder,
    /// How many masters its file holds, which a listing says before the file is read.
    pub masters: usize,
    /// The masters of its file, in the file's order, which a search reads while the stencil is closed.
    listed: Vec<Listed>,
}

impl Bundled {
    /// The masters of its file as opening it would list them, from the stencil index: nothing is read.
    pub(crate) fn listed(&self) -> &[Listed] {
        &self.listed
    }
}

/// A master of a bundled stencil, as the stencil index holds it.
#[derive(Debug)]
pub(crate) struct Listed {
    /// What the listing of the open file says of it.
    pub entry: MasterEntry,
    /// The texts of its `ShapeKeywords` cells.
    pub words: Vec<&'static str>,
}

/// The master the index's `master` is, at `position` of its file.
fn listed_of(position: usize, master: &'static index::FileMaster) -> Listed {
    let icon =
        master.icon.as_ref().and_then(|(kind, bytes)| Some(IconInfo { format: IconFormat::from_word(kind)?, bytes: usize::try_from(*bytes).ok()? }));
    Listed {
        entry: MasterEntry {
            position,
            id: master.number,
            name: master.name.clone(),
            width: master.size.0,
            height: master.size.1,
            connection_points: usize::try_from(master.points).unwrap_or(usize::MAX),
            one_d: master.one_d,
            hidden: master.hidden,
            // What a drop takes of a master: the listing of the open file says how many there are, and nothing else reads it here.
            top_shapes: 1,
            icon: icon.map_or(IconState::None, IconState::Listed),
            part: master.part,
        },
        words: master.words.iter().map(String::as_str).collect(),
    }
}

/// The bundled stencils, in the order a listing offers them.
pub fn rows() -> &'static [Bundled] {
    static ROWS: LazyLock<Vec<Bundled>> = LazyLock::new(|| {
        index::records()
            .unwrap_or_default()
            .iter()
            .filter(|record| record.bundled)
            .filter_map(|record| {
                Some(Bundled {
                    id: &record.id,
                    title: &record.title,
                    folder: tree::by_id(&record.folder)?,
                    masters: usize::try_from(record.shown).ok()?,
                    listed: record.entries.iter().enumerate().map(|(position, master)| listed_of(position, master)).collect(),
                })
            })
            .collect()
    });
    &ROWS
}

/// The longest id a caller's text is compared as.
const MAX_ID_BYTES: usize = 128;

/// The bundled stencil of the id `key`, in any case, with white space round it.
pub fn find(key: &str) -> Option<&'static Bundled> {
    if key.len() > MAX_ID_BYTES {
        return None;
    }
    let wanted = key.trim();
    rows().iter().find(|row| row.id.eq_ignore_ascii_case(wanted))
}

/// What a listing says of a bundled stencil whether or not it is open: `{id, name, builtin: true, bundled: true, category, category_path}`.
pub(super) fn listing_json(row: &Bundled) -> serde_json::Value {
    serde_json::json!({
        "id": row.id,
        "name": row.title,
        "builtin": true,
        "bundled": true,
        "category": row.folder.category().name,
        "category_path": tree::path_json(row.folder),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_bundled_stencils_have_their_ids_titles_and_folders() {
        let ids: Vec<&str> = rows().iter().map(|b| b.id).collect();
        assert_eq!(
            ids,
            ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", "residential-electrical-clipart"]
        );
        let titles: Vec<&str> = rows().iter().take(5).map(|b| b.title).collect();
        assert_eq!(titles, ["Flowers", "Field and Fibre Crops", "Kitchen Garden", "Vegetables", "Fruit"]);
        assert_eq!(rows().iter().take(5).map(|b| b.masters).collect::<Vec<_>>(), [13, 16, 92, 103, 26]);
        for row in rows() {
            assert_eq!(find(&format!("  {}  ", row.id.to_uppercase())).map(|b| b.id), Some(row.id));
            assert!(!super::super::stencils().iter().any(|s| s.id == row.id || s.name == row.title), "{}: its id and title are its own", row.id);
            // Nor a title a built-in family keeps for a stencil of its own.
            assert!(
                [row.id, row.title].iter().all(|key| super::super::find_stencil(key).is_none()),
                "{}: no built-in stencil is meant by it",
                row.id
            );
            assert_eq!(rows().iter().filter(|other| other.title == row.title).count(), 1, "{}", row.id);
        }
        assert!(find("no-such").is_none() && find(&"x".repeat(MAX_ID_BYTES + 1)).is_none());
    }

    #[test]
    fn every_bundled_row_is_the_file_the_generator_holds_with_the_masters_the_row_says() {
        use crate::stencil::files::BUNDLED_SOURCES;
        assert_eq!(rows().iter().map(|r| r.id).collect::<Vec<_>>(), BUNDLED_SOURCES.iter().map(|s| s.id).collect::<Vec<_>>());
        for (row, source) in rows().iter().zip(BUNDLED_SOURCES.iter()) {
            let read = crate::nativefile::read_native(source.bytes, &diacraft_native::Limits::default()).unwrap();
            assert_eq!(read.opened.kind, diacraft_native::Kind::Stencil, "{}", row.id);
            assert_eq!(read.doc.masters.len(), row.masters, "{}: the index says how many masters its file holds", row.id);
            assert_eq!((row.title, row.folder.id), (source.title, source.folder.id), "{}", row.id);
        }
    }
}

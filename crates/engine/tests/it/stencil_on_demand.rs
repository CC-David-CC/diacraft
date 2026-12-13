//! The shipped path of the built-in masters: here, as in a program, the catalogue is the stencil index's, so a master outside
//! the basic set is a descriptor with no table behind it. Reading it from the stencil files gives the master the tables build, for every master of every stencil and both units.

use std::path::PathBuf;

use diacraft_doc::Document;
use diacraft_engine::stencil::store::{Provider, with_provider};
use diacraft_engine::stencil::{self, Units, files};
use sha2::{Digest as _, Sha256};

/// The walks of every master are cut in this many tests, so that each is short.
const SHARDS: usize = 4;

/// A folder of this test's own, removed when it is dropped.
struct Folder(PathBuf);

impl Folder {
    /// The files of the stencils `ids`, as the generator writes them.
    fn with(name: &str, ids: &[&str]) -> Folder {
        let dir = std::env::temp_dir().join(format!("stencil-on-demand-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        for id in ids {
            let bytes = files::build(id).unwrap().bytes;
            let digest: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
            std::fs::write(dir.join(format!("{id}.{}.diacraft-stencil", &digest[..16])), bytes).unwrap();
        }
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// The stencils outside the basic set whose files the generator builds from tables, the shard `shard` of them.
fn shard_of(shard: usize) -> Vec<&'static str> {
    let ids: Vec<&str> = stencil::stencils().iter().map(|s| s.id).filter(|id| !stencil::store::BASIC_SET.contains(id)).collect();
    ids.into_iter().skip(shard).step_by(SHARDS).collect()
}

fn through_the_shipped_path(shard: usize) {
    let ids = shard_of(shard);
    assert!(ids.len() > 50, "{}", ids.len());
    let folder = Folder::with(&format!("equal-{shard}"), &ids);
    let provider = Provider::files(&folder.0);
    let mut compared = 0_usize;
    for id in &ids {
        for spec in stencil::builtin_stencil(id).unwrap().masters() {
            for units in [Units::Us, Units::Metric] {
                let mut by_tables = Document::new_blank();
                stencil::ensure_master_in(&mut by_tables, spec, units).unwrap_or_else(|e| panic!("{}: {units:?}: {e}", spec.id));
                let mut by_files = Document::new_blank();
                with_provider(&provider, || stencil::ensure_master_in(&mut by_files, spec, units))
                    .unwrap_or_else(|e| panic!("{}: {units:?}: {e}", spec.id));
                assert!(!by_tables.masters.is_empty(), "{}: {units:?}", spec.id);
                assert!(by_tables.masters.iter().eq(by_files.masters.iter()), "{}: {units:?}: the drawings differ", spec.id);
                compared += 1;
            }
        }
    }
    assert!(compared > 2_000, "{compared}");
}

#[test]
fn every_master_of_the_shipped_catalogue_is_read_from_its_file_as_the_tables_build_it_part_1() {
    through_the_shipped_path(0);
}

#[test]
fn every_master_of_the_shipped_catalogue_is_read_from_its_file_as_the_tables_build_it_part_2() {
    through_the_shipped_path(1);
}

#[test]
fn every_master_of_the_shipped_catalogue_is_read_from_its_file_as_the_tables_build_it_part_3() {
    through_the_shipped_path(2);
}

#[test]
fn every_master_of_the_shipped_catalogue_is_read_from_its_file_as_the_tables_build_it_part_4() {
    through_the_shipped_path(3);
}

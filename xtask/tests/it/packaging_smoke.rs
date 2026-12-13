//! `packaging/smoke.sh` and the paths the workflows hand to the packaging scripts. The workflows give relative paths (`unpacked/diacraft-<version>-linux-x86_64`), and a script
//! that changes folder before it reads one finds nothing there: the release workflow's first run stopped on it, in every job that unpacks an archive. The programs here are
//! stand-ins that say nothing a smoke test could use, so the runs stop at the programs' versions, which is after the step these tests are about.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use crate::TempDir;
use crate::packaging::say;

/// An unpacked download in `dir/unpacked/package`: the five licence files (the real ones: the script holds the third-party list to its size and words) and two stand-in
/// programs.
fn unpacked(dir: &TempDir) {
    let folder = dir.path().join("unpacked/package");
    std::fs::create_dir_all(&folder).unwrap();
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES.txt"] {
        std::fs::copy(xtask::root().join(file), folder.join(file)).unwrap();
    }
    for program in ["diacraft", "diacraft-cli"] {
        std::fs::write(folder.join(program), "#!/bin/sh\necho stand-in\n").unwrap();
        std::fs::set_permissions(folder.join(program), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Runs `bash packaging/smoke.sh BIN` from `cwd`, with `SMOKE_PACKAGE_DIR` as given, and the stencil index of a test (`cwd/index`, which `packaging::stencils` writes) for the files.
fn smoke(cwd: &Path, bin: &str, package_dir: Option<&str>) -> Output {
    let mut command = Command::new("bash");
    command
        .current_dir(cwd)
        .env("PATH", "/usr/bin:/bin")
        .env("DIACRAFT_STENCIL_INDEX", cwd.join("index"))
        .env_remove("SMOKE_PACKAGE_DIR")
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg(bin);
    if let Some(folder) = package_dir {
        command.env("SMOKE_PACKAGE_DIR", folder);
    }
    command.output().unwrap()
}

#[test]
fn a_package_folder_given_by_a_relative_path_is_found_after_the_script_has_changed_folder() {
    let dir = TempDir::new("smoke-relative");
    unpacked(&dir);
    // As the workflow runs it: from the root of the checkout, with the unpacked folder named by a path below it.
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    let said = say(&out);
    assert!(!said.contains("no such folder"), "{said}");
    assert!(said.contains("smoke: licence files in ") && said.contains("unpacked/package: ok"), "the licence files were looked at: {said}");
    // The stand-in's answer is no version: the run stops there, after the step that is tested.
    assert!(!out.status.success() && said.contains("unexpected output of diacraft-cli --version"), "{said}");
}

/// The release workflow's own call: `bash packaging/smoke.sh`, by a path relative to the root of the checkout, with no index named. The script changes folder before it looks at the stencil
/// files, and still reads the index of the checkout it is in.
#[test]
fn the_stencil_index_of_the_checkout_is_found_when_the_script_was_started_by_a_relative_path_and_has_changed_folder() {
    let dir = TempDir::new("smoke-relative-index");
    unpacked(&dir);
    crate::packaging::stencils(&dir);
    std::fs::rename(dir.path().join("bin/stencils"), dir.path().join("unpacked/package/stencils")).unwrap();
    std::fs::create_dir_all(dir.path().join("crates/engine")).unwrap();
    std::fs::rename(dir.path().join("index"), dir.path().join("crates/engine/stencil-index")).unwrap();
    std::fs::create_dir_all(dir.path().join("packaging")).unwrap();
    for script in ["smoke.sh", "stencils.sh"] {
        std::fs::copy(xtask::root().join("packaging").join(script), dir.path().join("packaging").join(script)).unwrap();
    }
    let out = Command::new("bash")
        .current_dir(dir.path())
        .env("PATH", "/usr/bin:/bin")
        .env("SMOKE_PACKAGE_DIR", "unpacked/package")
        .env_remove("DIACRAFT_STENCIL_INDEX")
        .args(["packaging/smoke.sh", "unpacked/package"])
        .output()
        .unwrap();
    let said = say(&out);
    assert!(!said.contains("there is no stencil index") && !said.contains("No such file or directory"), "{said}");
    assert!(said.contains("smoke: stencil files in ") && said.contains("unpacked/package/stencils: ok"), "the stencil files were looked at: {said}");
}

#[test]
fn an_absolute_package_folder_and_one_that_is_not_there_are_told_apart_in_the_same_words() {
    let dir = TempDir::new("smoke-absolute");
    unpacked(&dir);
    let absolute = dir.path().join("unpacked/package");
    let out = smoke(dir.path(), "unpacked/package", Some(absolute.to_str().unwrap()));
    assert!(say(&out).contains("smoke: licence files in ") && !say(&out).contains("no such folder"), "{}", say(&out));
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/missing"));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: no such folder: unpacked/missing"), "{}", say(&out));
    // No folder asked for: the licence step is left out, as on a bare build.
    let out = smoke(dir.path(), "unpacked/package", None);
    assert!(!say(&out).contains("licence files"), "{}", say(&out));
}

#[test]
fn the_stencil_files_of_an_unpacked_download_and_of_a_mounted_image_are_held_to_the_index() {
    let dir = TempDir::new("smoke-stencils");
    unpacked(&dir);
    crate::packaging::stencils(&dir);
    std::fs::rename(dir.path().join("bin/stencils"), dir.path().join("unpacked/package/stencils")).unwrap();
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    assert!(
        say(&out).contains("smoke: stencil files in ") && say(&out).contains("unpacked/package/stencils: ok"),
        "the stencil files were looked at: {}",
        say(&out)
    );
    // A file of another build in the folder stops the run before any program is started.
    std::fs::write(dir.path().join("unpacked/package/stencils").join(&crate::packaging::stencil_files()[0].0), b"changed").unwrap();
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: the download holds stencil files that are not the build's"), "{}", say(&out));
    assert!(!say(&out).contains("diacraft-cli --version"), "no program was run: {}", say(&out));
    // The licence-only mode of a mounted image looks at the app's stencil files too.
    let image = dir.path().join("image");
    std::fs::create_dir_all(&image).unwrap();
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES.txt"] {
        std::fs::copy(xtask::root().join(file), image.join(file)).unwrap();
    }
    std::fs::create_dir_all(image.join("DiaCraft.app/Contents/Resources")).unwrap();
    std::fs::rename(dir.path().join("unpacked/package/stencils"), image.join("DiaCraft.app/Contents/Resources/stencils")).unwrap();
    let out = Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg("--licences")
        .arg(&image)
        .output()
        .unwrap();
    assert!(!out.status.success() && say(&out).contains("stencil files that are not the build's"), "{}", say(&out));
    std::fs::write(
        image.join("DiaCraft.app/Contents/Resources/stencils").join(&crate::packaging::stencil_files()[0].0),
        &crate::packaging::stencil_files()[0].1,
    )
    .unwrap();
    let out = Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg("--licences")
        .arg(&image)
        .output()
        .unwrap();
    assert!(out.status.success() && say(&out).contains("DiaCraft.app/Contents/Resources/stencils: ok"), "{}", say(&out));
    // The folder of an installed package, looked at alone.
    let folder = image.join("DiaCraft.app/Contents/Resources/stencils");
    let look = |folder: &Path| {
        Command::new("bash")
            .env("PATH", "/usr/bin:/bin")
            .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
            .arg(xtask::root().join("packaging/smoke.sh"))
            .arg("--stencil-files")
            .arg(folder)
            .output()
            .unwrap()
    };
    let out = look(&folder);
    assert!(out.status.success() && say(&out).contains("smoke: stencil files in "), "{}", say(&out));
    std::fs::remove_file(folder.join(&crate::packaging::stencil_files()[1].0)).unwrap();
    let out = look(&folder);
    assert!(!out.status.success() && say(&out).contains("1 missing:") && say(&out).contains("cargo xtask stencils"), "{}", say(&out));
    let out = look(&dir.path().join("no-such-folder"));
    assert!(!out.status.success() && say(&out).contains("there is no folder"), "{}", say(&out));
}

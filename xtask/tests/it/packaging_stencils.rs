//! The stencil files in the downloads (of the stencils-on-demand design): what `packaging/stencils.sh` holds a folder of them to, what the Linux archive,
//! the Windows zip and the installers put where a program looks for them, and what the scripts that look at a package check. The index here is a small one written by
//! `packaging::stencils`; one test reads the repository's own.

use std::path::Path;
use std::process::{Command, Output};

use crate::TempDir;
use crate::packaging::{STAND_IN_RUN, elf, names, package, programs, say, stencil_files, stencils, write_script};

/// Runs the shell `script` after `packaging/stencils.sh` is read, with `die` as the scripts that read it have it, on a plain `PATH`, with the test's index (`dir/index`) when
/// `index` is given and the repository's own when it is not.
fn bash(dir: &TempDir, index: bool, script: &str) -> Output {
    let mut command = Command::new("bash");
    // A person's own setting of the folder is in the environment, and the stand-in programs refuse to be run with it: the checks leave it out.
    command.env("PATH", "/usr/bin:/bin").env("DIACRAFT_STENCILS_DIR", dir.path()).env_remove("DIACRAFT_STENCIL_INDEX").current_dir(dir.path());
    if index {
        command.env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"));
    }
    command
        .arg("-c")
        .arg(format!(
            "set -euo pipefail\ndie() {{ echo \"test: $*\" >&2; exit 1; }}\nsource {}\n{script}",
            xtask::root().join("packaging/stencils.sh").display()
        ))
        .output()
        .unwrap()
}

fn lines_of(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stdout).lines().map(str::to_owned).collect()
}

/// A scratch folder with the test index and the stencil files beside nothing: `dir/bin/stencils`.
fn build() -> TempDir {
    let dir = TempDir::new("stencils-check");
    stencils(&dir);
    dir
}

#[test]
fn the_index_of_the_repository_names_every_stencil_file_by_its_name_size_and_digest() {
    let dir = TempDir::new("stencils-real-index");
    let out = bash(&dir, false, "stencil_index_files");
    assert!(out.status.success(), "{}", say(&out));
    let listed = lines_of(&out);
    // The same count as the `file` lines of the index, read here.
    let mut held = 0;
    for entry in std::fs::read_dir(xtask::root().join("crates/engine/stencil-index")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "tsv") {
            held += std::fs::read_to_string(&path).unwrap().lines().filter(|l| l.starts_with("file\t")).count();
        }
    }
    assert!(held > 250, "the repository's index names {held} stencil files");
    assert_eq!(listed.len(), held, "a line for each file of the index");
    for line in &listed {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 3, "{line}");
        let (name, size, digest) = (fields[0], fields[1], fields[2]);
        assert!(size.parse::<u64>().is_ok_and(|s| s > 0), "{line}");
        assert_eq!(digest.len(), 64, "{line}");
        // A generated name is the id and the first 16 digits of the file's SHA-256.
        let stem = name.strip_suffix(".diacraft-stencil").unwrap_or_else(|| panic!("{name}"));
        assert!(stem.ends_with(&format!(".{}", &digest[..16])), "{name} is not named by its digest {digest}");
    }
    let mut sorted = listed.clone();
    sorted.sort();
    assert_eq!(listed, sorted, "the lines are sorted");
}

#[test]
fn the_index_is_found_from_any_folder_when_the_file_was_read_by_a_relative_path() {
    let dir = TempDir::new("stencils-relative");
    let out = Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DIACRAFT_STENCIL_INDEX")
        .current_dir(xtask::root())
        .arg("-c")
        .arg(format!(
            "set -euo pipefail\ndie() {{ echo \"test: $*\" >&2; exit 1; }}\nsource packaging/stencils.sh\ncd {}\nstencil_index_dir\nstencil_index_files",
            dir.path().display()
        ))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", say(&out));
    let lines = lines_of(&out);
    let named = std::fs::canonicalize(&lines[0]).unwrap();
    assert_eq!(named, std::fs::canonicalize(xtask::root().join("crates/engine/stencil-index")).unwrap());
    assert!(lines.len() > 250, "the index names its files: {}", lines.len());
}

#[test]
fn a_folder_that_holds_exactly_the_files_of_the_index_passes() {
    let dir = build();
    let out = bash(&dir, true, &format!("check_stencils {} 'the test'", dir.path().join("bin/stencils").display()));
    assert!(out.status.success(), "{}", say(&out));
}

#[test]
fn a_folder_that_is_missing_empty_or_not_the_builds_is_refused_naming_each_file_and_the_command_that_writes_them() {
    let (first, second) = (stencil_files()[0].0.clone(), stencil_files()[1].0.clone());
    // One case each: a folder that is not there; a folder with no stencil file (and a file that is none); a file gone; a file of another build (another name); a file whose
    // bytes changed under its name (another size, and the same size); a file the index does not name.
    for (case, said) in [
        ("no folder", vec!["has no stencil files: there is no folder".to_owned(), "cargo xtask stencils".to_owned()]),
        ("empty", vec!["has no stencil file".to_owned(), "holds none".to_owned()]),
        ("gone", vec!["1 missing:".to_owned(), second.clone()]),
        (
            "older",
            vec!["1 missing:".to_owned(), first.clone(), "1 that the index does not name: arrows.0000000000000000.diacraft-stencil".to_owned()],
        ),
        ("grown", vec!["1 with another size or SHA-256 than the index says:".to_owned(), first.clone()]),
        ("flipped", vec!["1 with another size or SHA-256 than the index says:".to_owned(), first.clone()]),
        ("extra", vec!["1 that the index does not name: other.1111111111111111.diacraft-stencil".to_owned()]),
    ] {
        let dir = build();
        let folder = dir.path().join("bin/stencils");
        match case {
            "no folder" => std::fs::remove_dir_all(&folder).unwrap(),
            "empty" => {
                std::fs::remove_dir_all(&folder).unwrap();
                dir.write("bin/stencils/readme.txt", "not a stencil file");
            }
            "gone" => std::fs::remove_file(folder.join(&second)).unwrap(),
            "older" => std::fs::rename(folder.join(&first), folder.join("arrows.0000000000000000.diacraft-stencil")).unwrap(),
            "grown" => std::fs::write(folder.join(&first), b"the stencil file of arrows, and more").unwrap(),
            "flipped" => {
                let mut bytes = std::fs::read(folder.join(&first)).unwrap();
                bytes[0] ^= 1;
                std::fs::write(folder.join(&first), bytes).unwrap();
            }
            _ => std::fs::write(folder.join("other.1111111111111111.diacraft-stencil"), b"x").unwrap(),
        }
        let out = bash(&dir, true, &format!("check_stencils {} 'the package'", folder.display()));
        assert!(!out.status.success(), "{case}: {}", say(&out));
        for word in said {
            assert!(say(&out).contains(&word), "{case}: {word}: {}", say(&out));
        }
        assert!(say(&out).contains("the package"), "{case}: what the folder is, is said: {}", say(&out));
    }
}

#[test]
fn an_index_that_is_no_index_stops_the_script() {
    let digest = "a".repeat(64);
    for (case, text) in [
        ("no file line", "stencil\tarrows\ttitle=A\n".to_owned()),
        ("short line", "file\tarrows.1111111111111111.diacraft-stencil\t10\n".to_owned()),
        ("a digest of the wrong length", "file\tarrows.1111111111111111.diacraft-stencil\t10\tabc\n".to_owned()),
        ("a size that is no number", format!("file\tarrows.1111111111111111.diacraft-stencil\tten\t{digest}\n")),
        ("a name that is no stencil file", format!("file\t../arrows.diacraft-stencil.txt\t10\t{digest}\n")),
    ] {
        let dir = TempDir::new("stencils-bad-index");
        dir.write("index/arrows.tsv", &text);
        let out = bash(&dir, true, "stencil_index_files");
        assert!(!out.status.success(), "{case}: {}", say(&out));
        assert!(say(&out).contains("stencil index"), "{case}: {}", say(&out));
    }
    let dir = TempDir::new("stencils-no-index");
    let out = bash(&dir, true, "stencil_index_files");
    assert!(!out.status.success() && say(&out).contains("there is no stencil index"), "{}", say(&out));
}

#[test]
fn the_files_are_added_to_a_package_folder_and_looked_at_again_there() {
    let dir = build();
    let (from, into) = (dir.path().join("bin/stencils"), dir.path().join("package/share/stencils"));
    let out = bash(&dir, true, &format!("add_stencils {} {}", from.display(), into.display()));
    assert!(out.status.success(), "{}", say(&out));
    assert_eq!(names(&into), stencil_files().iter().map(|(name, _)| name.clone()).collect::<Vec<_>>());
    for (name, bytes) in stencil_files() {
        assert_eq!(std::fs::read(into.join(name)).unwrap(), bytes);
    }
    // Files of the wrong build are not added: nothing is made.
    std::fs::write(from.join(&stencil_files()[0].0), b"changed").unwrap();
    let other = dir.path().join("package/other");
    let out = bash(&dir, true, &format!("add_stencils {} {}", from.display(), other.display()));
    assert!(!out.status.success() && say(&out).contains("the folder of the programs holds stencil files that are not the build's"), "{}", say(&out));
    assert!(!other.exists(), "a refused folder makes no package folder");
}

/// A command line stand-in that answers `--version` and, for `run`, what a program does that finds the stencil files by its own place (or one that holds the tables, and needs none).
/// It stops when the person's own `DIACRAFT_STENCILS_DIR` reaches it.
fn stand_in_program(dir: &TempDir, rel: &str, holds_the_tables: bool) -> std::path::PathBuf {
    let tables = "run)\n    echo '{\"command\":\"shape.drop\",\"result\":{\"id\":1},\"step\":1}'\n    echo '{\"command\":\"stencil.open\",\"result\":{\"id\":\"crops-flowers\"},\"step\":2}'\n    ;;\n";
    let run = if holds_the_tables { tables.to_owned() } else { STAND_IN_RUN.to_owned() };
    let guard = "[ -z \"${DIACRAFT_STENCILS_DIR:-}\" ] || { echo \"the person's own variable reached the program\" >&2; exit 1; }\n";
    write_script(dir, rel, &format!("#!/bin/sh\n{guard}case \"$1\" in\n--version) echo 'diacraft-cli 0.0.0' ;;\n{run}esac\n"));
    dir.path().join(rel)
}

#[test]
fn a_command_line_that_drops_from_the_files_beside_it_passes_and_one_that_needs_no_file_is_refused() {
    let dir = TempDir::new("stencils-cli");
    // The files are beside the program: it drops a master of Arrow Shapes, and the same program where no file is says `stencil_unavailable`.
    let cli = stand_in_program(&dir, "package/diacraft-cli", false);
    stencils(&dir);
    std::fs::rename(dir.path().join("bin/stencils"), dir.path().join("package/stencils")).unwrap();
    let work = dir.path().join("work");
    let out = bash(&dir, true, &format!("check_cli_stencils {} {}", cli.display(), work.display()));
    assert!(out.status.success(), "{}", say(&out));
    assert!(!work.join("lone-cli").exists(), "the copy of the program is taken away");
    // No file beside the program: the first drop is refused.
    std::fs::remove_dir_all(dir.path().join("package/stencils")).unwrap();
    let out = bash(&dir, true, &format!("check_cli_stencils {} {}", cli.display(), work.display()));
    assert!(
        !out.status.success() && say(&out).contains("did not drop a master of Arrow Shapes and open Flowers from the stencil files"),
        "{}",
        say(&out)
    );
    // A program that drops with no file anywhere holds the tables, which the release leaves out.
    let tables = stand_in_program(&dir, "tables/diacraft-cli", true);
    let out = bash(&dir, true, &format!("check_cli_stencils {} {}", tables.display(), work.display()));
    assert!(!out.status.success() && say(&out).contains("it holds the tables of the stencils, which a release leaves out"), "{}", say(&out));
}

#[test]
fn every_script_that_looks_at_a_package_holds_its_stencil_files_to_the_index() {
    // What a script does is run by the jobs that have the system (`rpm`, Windows, a Mac); here each is held to read the shared check, which the tests above run.
    for (script, wants, reads) in [
        ("packaging/smoke.sh", &["check_cli_stencils \"$cli\" \"$work\"", "--stencils"][..], "stencils.sh"),
        ("packaging/linux/check-rpm.sh", &["check_stencils /usr/share/diacraft/stencils", "packaging/smoke.sh"], "common.sh"),
        ("packaging/windows/check-msi.sh", &["check_stencils \"$install_dir/stencils\"", "packaging/smoke.sh"], "common.sh"),
        ("packaging/mcp-bundle-check.sh", &["check_stencils \"$unpacked/server/stencils\"", "check_cli_stencils \"$program\""], "stencils.sh"),
        (
            "packaging/macos/make-image.sh",
            &["check_stencils \"$mount/DiaCraft.app/Contents/Resources/stencils\"", "check_cli_stencils \"$mount/diacraft-cli\""],
            "stencils.sh",
        ),
    ] {
        let text = std::fs::read_to_string(xtask::root().join(script)).unwrap();
        for want in wants {
            assert!(text.contains(want), "{script} does not say `{want}`");
        }
        assert!(text.contains(reads), "{script} does not read {reads}");
    }
}

/// `tar -tzf` of the archive: the names of its entries.
fn tar_names(archive: &Path) -> Vec<String> {
    let out = Command::new("tar").arg("-tzf").arg(archive).output().unwrap();
    assert!(out.status.success(), "{}", say(&out));
    String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect()
}

#[test]
fn a_linux_download_holds_the_stencil_files_beside_the_programs_and_the_installer_puts_them_where_the_installed_program_looks() {
    let dir = TempDir::new("stencils-linux");
    programs(&dir, &elf(0x3e), &elf(0x3e), "");
    let out_dir = dir.path().join("out");
    let made = package("linux", &out_dir, &dir.path().join("bin"));
    assert!(made.status.success(), "{}", say(&made));
    let base = "diacraft-dev-test-linux-x86_64";
    let archive = out_dir.join(format!("{base}.tar.gz"));
    let entries = tar_names(&archive);
    for (name, _) in stencil_files() {
        assert!(entries.iter().any(|e| e == &format!("{base}/stencils/{name}")), "{name} is not in the archive: {entries:?}");
    }
    assert!(Command::new("tar").arg("-xzf").arg(&archive).arg("-C").arg(&out_dir).output().unwrap().status.success());
    // Run in place, from the folder, the program finds `stencils` beside it; installed under a prefix it finds `../share/diacraft/stencils` (the second and third folders).
    let prefix = dir.path().join("prefix");
    let script = out_dir.join(base).join("install.sh");
    let install = |args: &[&str]| {
        let result = Command::new(&script).args(args).env("PREFIX", &prefix).env("XDG_DATA_HOME", prefix.join("share")).output().unwrap();
        assert!(result.status.success(), "{}", say(&result));
        result
    };
    // An older download's file (another name) is in the folder already, and so is a file that is not ours.
    let installed = prefix.join("share/diacraft/stencils");
    dir.write("prefix/share/diacraft/stencils/arrows.0000000000000000.diacraft-stencil", "an older build's file");
    dir.write("prefix/share/diacraft/stencils/notes.txt", "not ours");
    install(&[]);
    for (name, bytes) in stencil_files() {
        assert_eq!(std::fs::read(installed.join(&name)).unwrap(), bytes, "{name}");
    }
    assert!(
        !installed.join("arrows.0000000000000000.diacraft-stencil").exists(),
        "the older build's file is taken away: the files change names with the build"
    );
    assert!(installed.join("notes.txt").exists(), "a file that is not ours stays");
    assert!(prefix.join("bin").join("../share/diacraft/stencils").is_dir(), "the folder is the one beside bin/ that a program of bin/ looks in");
    install(&["--uninstall"]);
    for (name, _) in stencil_files() {
        assert!(!installed.join(&name).exists(), "{name} is removed");
    }
    assert!(installed.join("notes.txt").exists() && installed.is_dir(), "the folder with a file that is not ours stays");
    std::fs::remove_file(installed.join("notes.txt")).unwrap();
    install(&[]);
    install(&["--uninstall"]);
    assert!(!installed.exists(), "the folder goes with its last file: {:?}", prefix.join("share/diacraft"));
}

#[test]
fn the_installer_stops_for_a_download_with_no_stencil_files() {
    let dir = TempDir::new("stencils-install-none");
    programs(&dir, &elf(0x3e), &elf(0x3e), "");
    let out_dir = dir.path().join("out");
    assert!(package("linux", &out_dir, &dir.path().join("bin")).status.success());
    let base = "diacraft-dev-test-linux-x86_64";
    assert!(Command::new("tar").arg("-xzf").arg(out_dir.join(format!("{base}.tar.gz"))).arg("-C").arg(&out_dir).output().unwrap().status.success());
    std::fs::remove_dir_all(out_dir.join(base).join("stencils")).unwrap();
    let prefix = dir.path().join("prefix");
    let result = Command::new(out_dir.join(base).join("install.sh")).env("PREFIX", &prefix).output().unwrap();
    assert!(!result.status.success() && say(&result).contains("stencils is missing: run this script from the unpacked folder"), "{}", say(&result));
    assert!(!prefix.join("bin").exists(), "nothing is installed by a download that is not whole");
}

#[test]
fn a_download_is_not_made_of_stencil_files_that_are_not_the_builds() {
    for platform in ["linux", "windows"] {
        let (machine, exe) = if platform == "linux" { (elf(0x3e), "") } else { (crate::packaging::pe(0x8664), ".exe") };
        for case in ["no folder", "a file changed", "an extra file"] {
            let dir = TempDir::new("stencils-refused");
            programs(&dir, &machine, &machine, exe);
            let folder = dir.path().join("bin/stencils");
            match case {
                "no folder" => std::fs::remove_dir_all(&folder).unwrap(),
                "a file changed" => std::fs::write(folder.join(&stencil_files()[0].0), b"changed").unwrap(),
                _ => std::fs::write(folder.join("other.2222222222222222.diacraft-stencil"), b"x").unwrap(),
            }
            let out_dir = dir.path().join("out");
            let made = package(platform, &out_dir, &dir.path().join("bin"));
            assert!(!made.status.success(), "{platform} {case}: {}", say(&made));
            assert!(say(&made).contains("cargo xtask stencils"), "{platform} {case}: the script says what writes the files: {}", say(&made));
            assert!(!out_dir.exists() || names(&out_dir).is_empty(), "{platform} {case}: nothing is written for a refused download");
        }
    }
}

#[test]
fn a_windows_zip_holds_the_stencil_files_beside_the_programs() {
    if Command::new("zip").arg("-v").output().is_err() || Command::new("unzip").arg("-v").output().is_err() {
        eprintln!("zip or unzip is not here: the Windows archive is not made or read");
        return;
    }
    let dir = TempDir::new("stencils-windows");
    programs(&dir, &crate::packaging::pe(0x8664), &crate::packaging::pe(0x8664), ".exe");
    let made = package("windows", &dir.path().join("out"), &dir.path().join("bin"));
    assert!(made.status.success(), "{}", say(&made));
    let archive = dir.path().join("out/diacraft-dev-test-windows-x64-portable.zip");
    for (name, bytes) in stencil_files() {
        let read = Command::new("unzip").arg("-p").arg(&archive).arg(format!("diacraft-dev-test-windows-x64/stencils/{name}")).output().unwrap();
        assert!(read.status.success(), "{name} is not in the zip: {}", say(&read));
        assert_eq!(read.stdout, bytes, "{name}");
    }
}

/// A copy of the packaging files `package.sh macos` reads, in `dir/root`, with stand-ins for the macOS tools in `dir/tools`: none of them is here, so each does what the script reads of it
/// (`lipo -archs` says arm64, `codesign` writes what it signs and how many stencil files the app held then, `ditto -c` keeps a copy of what it archives), and the script that makes the
/// disk image writes a file. A real run, with the real tools on a Mac, is the task's own check.
fn macos_root(dir: &TempDir) -> std::path::PathBuf {
    let real = xtask::root();
    let root = dir.path().join("root");
    for file in ["package.sh", "common.sh", "stencils.sh", "macos/README.txt", "macos/Info.plist"] {
        let target = root.join("packaging").join(file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(real.join("packaging").join(file), &target).unwrap();
    }
    for licence in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES.txt"] {
        dir.write(&format!("root/{licence}"), &format!("the text of {licence}\n"));
    }
    dir.write("root/Cargo.toml", "[workspace.package]\nversion = \"0.2.7\"\n");
    dir.write_bytes("root/assets/branding/diacraft-icon-master.png", b"\x89PNG\r\n\x1a\n");
    for icon in ["diacraft", "vsdx", "vssx", "vstx", "odg"] {
        dir.write(&format!("root/packaging/macos/icons/{icon}.icns"), "an icon\n");
    }
    write_script(dir, "root/packaging/macos/make-image.sh", "#!/bin/sh\necho an image >\"$3\"\n");
    for (name, text) in [
        ("lipo", "#!/bin/sh\necho arm64\n"),
        (
            "codesign",
            "#!/bin/sh\nfor last; do :; done\necho \"$*\" >>\"$(dirname \"$0\")/codesign.log\"\nif [ -d \"$last/Contents/Resources/stencils\" ]; then ls \"$last/Contents/Resources/stencils\" | wc -l | tr -d ' ' >\"$(dirname \"$0\")/signed-with\"; fi\n",
        ),
        ("sips", "#!/bin/sh\nwhile [ $# -gt 0 ]; do if [ \"$1\" = --out ]; then echo png >\"$2\"; fi; shift; done\n"),
        ("iconutil", "#!/bin/sh\necho icns >\"$5\"\n"),
        (
            "ditto",
            "#!/bin/sh\nif [ \"$1\" = -c ]; then rm -rf \"$(dirname \"$0\")/staged\"; mkdir \"$(dirname \"$0\")/staged\"; cp -R \"$4\" \"$(dirname \"$0\")/staged/\"; echo a zip >\"$5\"; else cp -R \"$1/.\" \"$2/\"; fi\n",
        ),
    ] {
        write_script(dir, &format!("tools/{name}"), text);
    }
    root
}

#[test]
fn a_macos_download_holds_the_stencil_files_in_the_apps_resources_before_the_app_is_signed() {
    let dir = TempDir::new("stencils-macos");
    let root = macos_root(&dir);
    for program in ["diacraft", "diacraft-cli"] {
        dir.write(&format!("bin/{program}"), "arm64\nthe program\n");
    }
    stencils(&dir);
    let run = |dir: &TempDir| {
        Command::new("bash")
            .env("PATH", format!("{}:/usr/bin:/bin", dir.path().join("tools").display()))
            .env("TMPDIR", dir.path())
            .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
            .env_remove("MACOS_SIGN_IDENTITY")
            .arg(root.join("packaging/package.sh"))
            .args(["macos", "0.2.7"])
            .arg(dir.path().join("out"))
            .arg(dir.path().join("bin"))
            .output()
            .unwrap()
    };
    let out = run(&dir);
    assert!(out.status.success(), "{}", say(&out));
    // The files are in the app's Resources, the one place for the app and for the command line beside it, and in the folder that was archived.
    for (name, bytes) in stencil_files() {
        let kept = dir
            .path()
            .join("tools/staged")
            .read_dir()
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path()
            .join("DiaCraft.app/Contents/Resources/stencils")
            .join(&name);
        assert_eq!(std::fs::read(&kept).unwrap(), bytes, "{name} is not in the app: {}", kept.display());
    }
    // The command line is beside the app and holds none of its own: it finds the app's (the fifth folder).
    let folder = dir.path().join("tools/staged").read_dir().unwrap().next().unwrap().unwrap().path();
    assert!(folder.join("diacraft-cli").is_file() && !folder.join("stencils").exists(), "one copy of the files, inside the signed app");
    // The app was signed with the files in it: the signature covers the resources.
    assert_eq!(std::fs::read_to_string(dir.path().join("tools/signed-with")).unwrap().trim(), stencil_files().len().to_string());
    // Files that are not the build's are no download.
    std::fs::write(dir.path().join("bin/stencils").join(&stencil_files()[0].0), b"changed").unwrap();
    let out = run(&dir);
    assert!(!out.status.success() && say(&out).contains("another size or SHA-256 than the index says"), "{}", say(&out));
}

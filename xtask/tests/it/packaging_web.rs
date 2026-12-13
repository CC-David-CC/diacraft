//! The web download: `packaging/package.sh web NAME OUT APP` makes `diacraft-NAME-web.zip` from the folder `cargo xtask site --web` makes for the app, for a person who puts the web
//! version on a server of their own. The app here is not the app: each file is a few bytes with the name of the real one, which is all the script looks at.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Output};

use crate::TempDir;

use super::packaging::{names, say, stencil_files};

/// The files of the app's folder that belong to the app (what a person who hosts it needs), by their paths from the folder.
const APP_FILES: [&str; 13] = [
    "index.html",
    "start.js",
    "manifest.json",
    "diacraft.webmanifest",
    "diacraft-web-0123456789abcdef.js",
    "page-0123456789abcdef.css",
    "diacraft-icon-256-0123456789abcdef.png",
    "icon-192.png",
    "icon-512.png",
    "parts/diacraft-web-1-0123456789abcdef.wasm",
    "assets/diacraft-splash-0123456789abcdef.png",
    "assets/help-en-0123456789abcdef.md",
    "snippets/eframe-0123456789abcdef/inline0.js",
];

/// The files the folder holds for the Pages project of `https://diacraft.app` and nobody else's server: the headers of the Pages project, the registry's proof of the domain, and the files
/// a search engine and a social card ask that site for. None is in the download.
const HOST_FILES: [&str; 5] = ["_headers", ".well-known/mcp-registry-auth", "robots.txt", "sitemap.xml", "social.jpg"];

/// What the download adds to the app: the README of a server's owner and the licences (the web version's list of libraries, not the desktop's).
const ADDED: [&str; 6] = ["README.txt", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES-WEB.txt"];

/// The stencil files the page fetches, by their paths from the app's folder: the test's two, which the test's index (`index/` beside `app/`) names.
fn stencil_paths() -> Vec<String> {
    stencil_files().into_iter().map(|(name, _)| format!("stencils/{name}")).collect()
}

fn app_folder(dir: &TempDir) {
    for file in APP_FILES.iter().chain(HOST_FILES.iter()) {
        dir.write(&format!("app/{file}"), &format!("the bytes of {file}\n"));
    }
    dir.write("app/index.html", "<!DOCTYPE html>\n<script type=\"module\" src=\"./start.js\"></script>\n");
    // The stencil files `cargo xtask site --web` puts in the app's folder, and the index that names them (`DIACRAFT_STENCIL_INDEX`), titled as the repository's are.
    for (name, bytes) in stencil_files() {
        dir.write_bytes(&format!("app/stencils/{name}"), &bytes);
        let id = name.split('.').next().unwrap();
        dir.write(
            &format!("index/{id}.tsv"),
            &format!("# a test index\nstencil\t{id}\ttitle=The {id} stencil\nfile\t{name}\t{}\t{}\n", bytes.len(), xtask::sha256(&bytes)),
        );
    }
    dir.write("index/_catalogue.tsv", "# a test index\narrows\ncrops-flowers\n");
}

/// The test's stencil index: `index/` beside the app's folder.
fn index_beside(app: &Path) -> std::path::PathBuf {
    app.with_file_name("index")
}

fn package(name: &str, out: &Path, app: &Path) -> Output {
    Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .env("DIACRAFT_STENCIL_INDEX", index_beside(app))
        .args([xtask::root().join("packaging/package.sh").to_str().unwrap(), "web", name])
        .arg(out)
        .arg(app)
        .output()
        .unwrap()
}

/// The names in a zip, as `unzip -Z1` lists them, or `None` where there is no zip or no unzip here (a runner has both; a machine of the project may not).
fn listing(archive: &Path) -> Option<BTreeSet<String>> {
    if Command::new("zip").arg("-v").output().is_err() {
        eprintln!("zip is not here: the web archive is not made");
        return None;
    }
    let out = match Command::new("unzip").arg("-Z1").arg(archive).output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("unzip is not here: the web archive is not read: {e}");
            return None;
        }
    };
    assert!(out.status.success(), "{}", say(&out));
    Some(String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect())
}

#[test]
fn the_web_download_is_a_zip_of_the_app_and_its_licences_without_the_files_of_the_sites_own_host() {
    if Command::new("zip").arg("-v").output().is_err() {
        eprintln!("zip is not here: the web archive is not made");
        return;
    }
    let dir = TempDir::new("package-web");
    app_folder(&dir);
    let out = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
    assert!(out.status.success(), "{}", say(&out));
    // One file, named as the other downloads are and without a system or a CPU: it runs in any browser. The last line is its path.
    let archive = "diacraft-dev-test-web.zip";
    assert_eq!(names(&dir.path().join("out")), [archive], "{}", say(&out));
    assert!(String::from_utf8_lossy(&out.stdout).trim_end().ends_with(archive), "the last line is the archive: {}", say(&out));
    // A folder, as the other zips hold one, with the app's files in it as they are, and the README and the licences beside them; and nothing of the host's.
    let Some(files) = listing(&dir.path().join("out").join(archive)) else { return };
    let wanted: BTreeSet<String> = APP_FILES
        .iter()
        .map(|file| (*file).to_owned())
        .chain(stencil_paths())
        .chain(ADDED.iter().map(|file| (*file).to_owned()))
        .map(|file| format!("diacraft-dev-test-web/{file}"))
        .collect();
    assert_eq!(files, wanted, "the files of the web download, the stencil files among them");
    for host in HOST_FILES {
        assert!(!files.iter().any(|f| f.ends_with(host)), "{host} is in the download");
    }
    // The page is at the top of the folder, so that the folder is what a server serves, and it is the page as the build made it.
    let page = Command::new("unzip").arg("-p").arg(dir.path().join("out").join(archive)).arg("diacraft-dev-test-web/index.html").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&page.stdout), "<!DOCTYPE html>\n<script type=\"module\" src=\"./start.js\"></script>\n");
}

#[test]
fn the_readme_of_the_web_download_says_how_to_serve_it_and_what_it_sends() {
    if Command::new("zip").arg("-v").output().is_err() {
        return;
    }
    let dir = TempDir::new("package-web-readme");
    app_folder(&dir);
    let out = package("0.2.6", &dir.path().join("out"), &dir.path().join("app"));
    assert!(out.status.success(), "{}", say(&out));
    let archive = dir.path().join("out/diacraft-0.2.6-web.zip");
    let Some(_) = listing(&archive) else { return };
    let readme = Command::new("unzip").arg("-p").arg(&archive).arg("diacraft-0.2.6-web/README.txt").output().unwrap();
    let readme = String::from_utf8(readme.stdout).unwrap();
    // The version is in it, no placeholder is left, and it says what a server's owner has to do and know.
    assert!(readme.contains("DiaCraft 0.2.6 for your own web server") && !readme.contains('@'), "{readme}");
    for needed in [
        "Any folder works",
        "/tools/diacraft/",
        "with a slash at the end",
        "application/wasm",
        "text/javascript",
        "HTTPS",
        "no cross-origin isolation headers",
        "No drawing and no usage data, to any address",
        "SHA256SUMS.txt",
        "stencils/",
        "must be served with the app",
        "the first time a stencil",
    ] {
        assert!(readme.contains(needed), "the README does not say `{needed}`: {readme}");
    }
    // The licences are the ones of the web version.
    let notice = Command::new("unzip").arg("-p").arg(&archive).arg("diacraft-0.2.6-web/THIRD-PARTY-LICENSES-WEB.txt").output().unwrap();
    assert_eq!(
        notice.stdout,
        std::fs::read(xtask::root().join("THIRD-PARTY-LICENSES-WEB.txt")).unwrap(),
        "the list of libraries is the repository's"
    );
}

#[test]
fn the_v_of_a_tag_is_in_no_name_of_the_web_download() {
    if Command::new("zip").arg("-v").output().is_err() {
        return;
    }
    let dir = TempDir::new("package-web-tag");
    app_folder(&dir);
    let out = package("v0.2.6", &dir.path().join("out"), &dir.path().join("app"));
    assert!(out.status.success(), "{}", say(&out));
    assert_eq!(names(&dir.path().join("out")), ["diacraft-0.2.6-web.zip"]);
    let Some(files) = listing(&dir.path().join("out/diacraft-0.2.6-web.zip")) else { return };
    assert!(files.iter().all(|f| f.starts_with("diacraft-0.2.6-web/")), "{files:?}");
}

#[test]
fn a_folder_that_is_not_the_app_as_the_site_command_makes_it_is_refused_in_words() {
    let dir = TempDir::new("package-web-refuse");
    app_folder(&dir);
    let refused = |dir: &TempDir, wanted: &str| {
        let out = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
        assert!(!out.status.success(), "{wanted}: the script made a download from it: {}", say(&out));
        assert!(say(&out).contains(wanted), "{wanted}: {}", say(&out));
        assert!(!dir.path().join("out").join("diacraft-dev-test-web.zip").exists(), "{wanted}: an archive was left");
    };
    // What trunk makes alone has no loader (`start.js`) and no list of the parts (`manifest.json`): it is not the app of `cargo xtask site --web`, and would start nothing.
    std::fs::remove_file(dir.path().join("app/start.js")).unwrap();
    refused(&dir, "start.js");
    dir.write("app/start.js", "the loader\n");
    std::fs::remove_file(dir.path().join("app/manifest.json")).unwrap();
    refused(&dir, "manifest.json");
    dir.write("app/manifest.json", "the list of parts\n");
    // No module.
    std::fs::remove_file(dir.path().join("app/parts/diacraft-web-1-0123456789abcdef.wasm")).unwrap();
    refused(&dir, "parts/");
    dir.write("app/parts/diacraft-web-1-0123456789abcdef.wasm", "the program\n");
    // An empty file is no file of the app.
    dir.write("app/index.html", "");
    refused(&dir, "index.html");
    dir.write("app/index.html", "<script type=\"module\" src=\"./start.js\"></script>\n");
    // A link could point out of the folder, and a hidden file is not the app's.
    std::os::unix::fs::symlink("/etc/hostname", dir.path().join("app/link.txt")).unwrap();
    refused(&dir, "link");
    std::fs::remove_file(dir.path().join("app/link.txt")).unwrap();
    dir.write("app/.trunk-lock", "x");
    refused(&dir, "hidden");
    std::fs::remove_file(dir.path().join("app/.trunk-lock")).unwrap();
    // A folder that is not there.
    let out = package("dev-test", &dir.path().join("out"), &dir.path().join("nothing"));
    assert!(!out.status.success() && say(&out).contains("no such folder"), "{}", say(&out));
}

#[test]
fn a_web_app_folder_whose_stencil_files_are_not_the_indexs_is_refused_naming_them() {
    let dir = TempDir::new("package-web-stencils");
    app_folder(&dir);
    let (first, _) = stencil_files().remove(0);
    let refused = |dir: &TempDir, wanted: &[&str]| {
        let out = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
        assert!(!out.status.success(), "the script made a download: {}", say(&out));
        for word in wanted {
            assert!(say(&out).contains(word), "{word}: {}", say(&out));
        }
        assert!(!dir.path().join("out").join("diacraft-dev-test-web.zip").exists(), "an archive was left");
    };
    // A file of the index is missing; a file the index does not name is there; a file has other bytes; no folder at all.
    std::fs::remove_file(dir.path().join("app/stencils").join(&first)).unwrap();
    refused(
        &dir,
        &["the web app's folder holds stencil files that are not the build's", "1 missing", first.as_str(), "cargo xtask site --web puts them"],
    );
    dir.write(&format!("app/stencils/{first}"), "other bytes");
    refused(&dir, &["with another size or SHA-256 than the index says", first.as_str()]);
    app_folder(&dir);
    dir.write("app/stencils/other.0123456789abcdef.diacraft-stencil", "x");
    refused(&dir, &["that the index does not name", "other.0123456789abcdef.diacraft-stencil"]);
    std::fs::remove_dir_all(dir.path().join("app/stencils")).unwrap();
    refused(&dir, &["the web app's folder has no stencil files"]);
}

#[test]
fn the_web_download_takes_one_folder_and_a_name_that_is_a_file_name() {
    let dir = TempDir::new("package-web-args");
    app_folder(&dir);
    dir.write("other/index.html", "x");
    let out = Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .args([xtask::root().join("packaging/package.sh").to_str().unwrap(), "web", "dev-test"])
        .arg(dir.path().join("out"))
        .arg(dir.path().join("app"))
        .arg(dir.path().join("other"))
        .output()
        .unwrap();
    assert!(!out.status.success() && say(&out).contains("web takes one APP_DIR"), "{}", say(&out));
    let out = package("a b/c", &dir.path().join("out"), &dir.path().join("app"));
    assert!(!out.status.success() && say(&out).contains("NAME must be letters, digits"), "{}", say(&out));
}

#[test]
fn the_script_names_the_web_platform_in_its_usage_and_in_its_refusal_of_others() {
    let script = std::fs::read_to_string(xtask::root().join("packaging/package.sh")).unwrap();
    assert!(script.contains("PLATFORM  linux, windows, macos or web."), "the header names the platform");
    assert!(script.contains("web      diacraft-NAME-web.zip"), "the header names the file");
    let dir = TempDir::new("package-web-platform");
    let out = package("dev-test", &dir.path().join("out"), &dir.path().join("none"));
    assert!(!out.status.success());
    let other = Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .args([xtask::root().join("packaging/package.sh").to_str().unwrap(), "plan9", "dev-test"])
        .arg(dir.path().join("out"))
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(say(&other).contains("PLATFORM must be linux, windows, macos or web: 'plan9'"), "{}", say(&other));
}

// ------------------------------------------------------------------------------------------------------------------------- the smoke test of the zip

/// Whether the tools `web-smoke.sh` runs are here: the machines of the project have them and so does a runner; one that has not skips the tests that run the script.
fn smoke_tools() -> bool {
    ["zip", "unzip", "python3", "curl"].iter().all(|tool| {
        let here = Command::new(tool).arg("--version").output().is_ok() || Command::new(tool).arg("-v").output().is_ok();
        if !here {
            eprintln!("{tool} is not here: the web smoke test is not run");
        }
        here
    })
}

/// A folder of an app that the smoke test can serve: the loader's list of files names files that are there, and the web app manifest is the repository's own.
fn served_app(dir: &TempDir) {
    app_folder(dir);
    dir.write(
        "app/manifest.json",
        r#"{"version":1,"glue":"diacraft-web-0123456789abcdef.js","module":{"bytes":40,"parts":[{"file":"parts/diacraft-web-1-0123456789abcdef.wasm","bytes":40,"sha256":"00"}]},"assets":{"splash":{"file":"assets/diacraft-splash-0123456789abcdef.png","bytes":5,"sha256":"00"},"help-en":{"file":"assets/help-en-0123456789abcdef.md","bytes":5,"sha256":"00"}}}"#,
    );
    dir.write_bytes("app/diacraft.webmanifest", &std::fs::read(xtask::root().join("apps/diacraft-web/diacraft.webmanifest")).unwrap());
}

fn smoke(dir: &TempDir, wasm_type: &str) -> Output {
    let archive = dir.path().join("out/diacraft-dev-test-web.zip");
    Command::new("bash")
        .env("PATH", "/usr/bin:/bin")
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .args([xtask::root().join("packaging/web-smoke.sh").to_str().unwrap(), "--no-browser", "--wasm-type", wasm_type])
        .arg(&archive)
        .arg(dir.path().join("work"))
        .output()
        .unwrap()
}

#[test]
fn the_smoke_test_serves_the_zip_from_a_folder_and_finds_every_file_the_loader_names() {
    if !smoke_tools() {
        return;
    }
    let dir = TempDir::new("web-smoke");
    served_app(&dir);
    let made = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
    assert!(made.status.success(), "{}", say(&made));
    let out = smoke(&dir, "application/wasm");
    let text = say(&out);
    assert!(out.status.success(), "{text}");
    for said in [
        "web-smoke: every check passed",
        "/tools/diacraft/ answered 200, text/html",
        "/tools/diacraft/start.js answered 200, text/javascript",
        "/tools/diacraft/parts/diacraft-web-1-0123456789abcdef.wasm answered 200, application/wasm",
        "/tools/diacraft/assets/diacraft-splash-0123456789abcdef.png answered 200, image/png",
        "/tools/diacraft/assets/help-en-0123456789abcdef.md answered 200, text/markdown",
        "the root of the site holds nothing",
        "the web app manifest starts at ./ and has the scope ./ and no id",
        "no _headers in the zip",
        "stencils/ holds the 2 files the stencil index names, each of its size and SHA-256",
    ] {
        assert!(text.contains(said), "the smoke test did not say `{said}`: {text}");
    }
    // The smallest stencil file answers 200 with the index's bytes, and the next, taken off the server, 404, which the app tells in words with the stencil's title.
    let mut by_size = stencil_files();
    by_size.sort_by(|a, b| (a.1.len(), &a.0).cmp(&(b.1.len(), &b.0)));
    let (asked, asked_bytes) = &by_size[0];
    let (gone, _) = &by_size[1];
    let gone_id = gone.split('.').next().unwrap();
    assert!(
        text.contains(&format!(
            "/tools/diacraft/stencils/{asked} answered 200 with the {} bytes and the SHA-256 the stencil index gives",
            asked_bytes.len()
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "/tools/diacraft/stencils/{gone}, not on the server, answered 404, which the app tells as \"The {gone_id} stencil could not be loaded: the server answered 404.\""
        )),
        "{text}"
    );
    assert!(dir.path().join("work/site/tools/diacraft/stencils").join(gone).is_file(), "the file taken off the server is put back");
    // The server is the script's own, on the loopback address, and it is stopped when the script ends: the work folder holds its logs and the unpacked folder.
    assert!(dir.path().join("work/site/tools/diacraft/index.html").is_file());
    assert!(text.contains("serving ") && text.contains("http://127.0.0.1:"), "{text}");
    // A server that sends `.wasm` as another type is what the `--wasm-type` option says: the page does not depend on it, and the check is of what the server sent.
    let again = {
        std::fs::remove_dir_all(dir.path().join("work")).unwrap();
        smoke(&dir, "application/octet-stream")
    };
    assert!(again.status.success() && say(&again).contains("answered 200, application/octet-stream"), "{}", say(&again));
}

/// One case of the next test: what is wrong, the change that makes it so in the app's folder, and the words the script must say.
type Case<'a> = (&'a str, &'a dyn Fn(&TempDir), &'a str);

#[test]
fn the_smoke_test_fails_in_words_for_an_app_that_is_tied_to_the_root_of_a_site_or_misses_a_file() {
    if !smoke_tools() {
        return;
    }
    // Each change is made in the app's folder, and the zip is made again: what the script is shown is what a release would hold.
    let cases: [Case; 4] = [
        (
            "a web app manifest that starts at the root of the site",
            &|dir: &TempDir| dir.write("app/diacraft.webmanifest", "{\n  \"start_url\": \"/\",\n  \"scope\": \"/\"\n}\n"),
            "the web app manifest does not start at ./ with the scope ./ and no id",
        ),
        (
            "a web app manifest with an id",
            &|dir: &TempDir| dir.write("app/diacraft.webmanifest", "{\n  \"id\": \"/\",\n  \"start_url\": \"./\",\n  \"scope\": \"./\"\n}\n"),
            "the web app manifest does not start at ./ with the scope ./ and no id",
        ),
        (
            "a page that names a file from the root",
            &|dir: &TempDir| {
                dir.write("app/index.html", "<link rel=\"stylesheet\" href=\"/page.css\">\n<script type=\"module\" src=\"./start.js\"></script>\n")
            },
            "index.html names a file by a path from the root of the site",
        ),
        (
            "a part the manifest names and the zip does not hold",
            &|dir: &TempDir| {
                dir.write("app/manifest.json", r#"{"version":1,"glue":"diacraft-web-0123456789abcdef.js","module":{"bytes":40,"parts":[{"file":"parts/gone.wasm","bytes":40,"sha256":"00"}]}}"#)
            },
            "/tools/diacraft/parts/gone.wasm answered 404",
        ),
    ];
    for (what, change, wanted) in cases {
        let dir = TempDir::new("web-smoke-fails");
        served_app(&dir);
        change(&dir);
        let made = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
        assert!(made.status.success(), "{what}: {}", say(&made));
        let out = smoke(&dir, "application/wasm");
        assert!(!out.status.success(), "{what}: the smoke test passed: {}", say(&out));
        assert!(say(&out).contains(wanted), "{what}: the smoke test did not say `{wanted}`: {}", say(&out));
    }
}

#[test]
fn the_smoke_test_refuses_a_zip_that_holds_a_file_of_the_projects_own_host() {
    if !smoke_tools() {
        return;
    }
    let dir = TempDir::new("web-smoke-host");
    served_app(&dir);
    let made = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
    assert!(made.status.success(), "{}", say(&made));
    // A zip made some other way, with the headers of the project's own site in the folder.
    let work = dir.path().join("rebuild");
    std::fs::create_dir_all(&work).unwrap();
    assert!(Command::new("unzip").arg("-q").arg(dir.path().join("out/diacraft-dev-test-web.zip")).arg("-d").arg(&work).status().unwrap().success());
    std::fs::write(work.join("diacraft-dev-test-web/_headers"), "/*\n  X-Test: 1\n").unwrap();
    std::fs::remove_file(dir.path().join("out/diacraft-dev-test-web.zip")).unwrap();
    assert!(
        Command::new("zip")
            .current_dir(&work)
            .args(["-q", "-r", "-X"])
            .arg(dir.path().join("out/diacraft-dev-test-web.zip"))
            .arg("diacraft-dev-test-web")
            .status()
            .unwrap()
            .success()
    );
    let out = smoke(&dir, "application/wasm");
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("_headers is in the zip: it is a file of the project's own site"), "{}", say(&out));
}

/// Makes the zip of `dir` again with `change` made to its unpacked folder: a zip that `package.sh` would not make, as a broken release step or a hand-made copy would be.
fn rezip(dir: &TempDir, change: impl Fn(&Path)) {
    let work = dir.path().join("rebuild");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let archive = dir.path().join("out/diacraft-dev-test-web.zip");
    assert!(Command::new("unzip").arg("-q").arg(&archive).arg("-d").arg(&work).status().unwrap().success());
    change(&work.join("diacraft-dev-test-web"));
    std::fs::remove_file(&archive).unwrap();
    assert!(Command::new("zip").current_dir(&work).args(["-q", "-r", "-X"]).arg(&archive).arg("diacraft-dev-test-web").status().unwrap().success());
}

/// One case of the next test: what is wrong, the change to the unpacked zip that makes it so, and the words the smoke test must say.
type StencilCase<'a> = (&'a str, &'a dyn Fn(&Path), &'a [&'a str]);

#[test]
fn the_smoke_test_fails_in_words_for_a_zip_whose_stencil_files_are_not_the_indexs() {
    if !smoke_tools() {
        return;
    }
    let mut by_size = stencil_files();
    by_size.sort_by(|a, b| (a.1.len(), &a.0).cmp(&(b.1.len(), &b.0)));
    let smallest = by_size[0].0.clone();
    let not_served = format!("/tools/diacraft/stencils/{smallest} answered 404 (wanted 200)");
    let cases: [StencilCase; 3] = [
        (
            "a stencil file left out",
            &|app: &Path| std::fs::remove_file(app.join("stencils").join(&smallest)).unwrap(),
            &["holds stencil files that are not the build's", "1 missing", not_served.as_str()],
        ),
        (
            "a stencil file of other bytes",
            &|app: &Path| std::fs::write(app.join("stencils").join(&smallest), "the stencil file of another release").unwrap(),
            &["with another size or SHA-256 than the index says", "with bytes that are not the ones the stencil index gives"],
        ),
        ("no stencils/ at all", &|app: &Path| std::fs::remove_dir_all(app.join("stencils")).unwrap(), &["the zip has no stencil files"]),
    ];
    for (what, change, wanted) in cases {
        let dir = TempDir::new("web-smoke-stencils");
        served_app(&dir);
        let made = package("dev-test", &dir.path().join("out"), &dir.path().join("app"));
        assert!(made.status.success(), "{what}: {}", say(&made));
        rezip(&dir, change);
        let out = smoke(&dir, "application/wasm");
        assert!(!out.status.success(), "{what}: the smoke test passed: {}", say(&out));
        for word in wanted {
            assert!(say(&out).contains(word), "{what}: the smoke test did not say `{word}`: {}", say(&out));
        }
    }
}

/// The words the smoke test says the app tells a person for a stencil file answered 404 are the engine's for that answer (`stencil::store`, `Why::Server`), which the window shows.
#[test]
fn the_smoke_tests_words_for_a_missing_stencil_file_are_the_engines() {
    let engine = std::fs::read_to_string(xtask::root().join("crates/engine/src/stencil/store.rs")).unwrap();
    assert!(
        engine.contains("Why::Server(status) => return write!(f, \"{} could not be loaded: the server answered {status}.\", self.title)"),
        "the engine's words changed"
    );
    let script = std::fs::read_to_string(xtask::root().join("packaging/web-smoke.sh")).unwrap();
    assert!(script.contains("$(stencil_title \"$gone_name\") could not be loaded: the server answered 404."), "the script's words");
    // The page fetches the files from `stencils/` beside it: the folder the zip holds and the script asks.
    let page = std::fs::read_to_string(xtask::root().join("apps/diacraft-web/src/stencils.rs")).unwrap();
    assert!(page.contains("pub const STENCIL_DIR: &str = \"stencils/\";"), "the page's folder");
    assert!(script.contains("/tools/diacraft/stencils/$asked_name"), "the script's folder");
}

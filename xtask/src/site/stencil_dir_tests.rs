//! Tests of the stencil files of the web app (`stencil_dir.rs`): the copy from the generator's folder, the check of `stencils/` against the stencil index
//! (each point broken by a fixture of its own), the list of the builders' modules, and the check of the module's function names.

use super::app;
use super::app_tests::{Dir, out_dir_with};
use super::stencil_dir;
use xtask::stencils::IndexFile;

/// A file of the stencil index for `bytes`, named as the generator names it.
pub(super) fn index_file(id: &str, bytes: &[u8]) -> IndexFile {
    let sha256 = xtask::sha256(bytes);
    IndexFile {
        stencil: id.to_owned(),
        title: format!("The {id} stencil"),
        name: format!("{id}.{}.diacraft-stencil", &sha256[..16]),
        bytes: bytes.len() as u64,
        sha256,
    }
}

/// The two stencil files of the tests: their bytes, and the index's lines for them.
pub(super) const STENCILS: [(&str, &[u8]); 2] = [("arrows", b"PK the arrows file"), ("crops-flowers", b"PK the flowers file")];

pub(super) fn wanted() -> Vec<IndexFile> {
    let mut files: Vec<IndexFile> = STENCILS.iter().map(|(id, bytes)| index_file(id, bytes)).collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

/// Writes the generator's folder of the tests into `dir/<folder>`: the two stencil files, its table and index (which are no stencil files) and the list of the builders' modules.
pub(super) fn generator_folder(dir: &Dir, folder: &str) {
    for (id, bytes) in STENCILS {
        dir.write(&format!("{folder}/{}", index_file(id, bytes).name), bytes);
    }
    dir.write(&format!("{folder}/files.tsv"), "id\tfile\tbytes\tsha256\n");
    dir.write(&format!("{folder}/index/arrows.tsv"), "stencil\tarrows\n");
    dir.write(&format!("{folder}/builders.txt"), "# the modules\ndiacraft_engine::stencil::family_garden\ndiacraft_engine::stencil::arrows\n");
}

/// The stencil index of the tests, as `crates/engine/stencil-index` holds it, in `dir/<folder>`.
pub(super) fn index_folder(dir: &Dir, folder: &str) {
    for (id, bytes) in STENCILS {
        let file = index_file(id, bytes);
        dir.write(
            &format!("{folder}/{id}.tsv"),
            format!("# a test index\nstencil\t{id}\ttitle={}\nfile\t{}\t{}\t{}\n", file.title, file.name, file.bytes, file.sha256),
        );
    }
    dir.write(&format!("{folder}/basic.tsv"), "# a test index\nstencil\tbasic\ttitle=Basic Shapes\n");
}

/// An unsigned LEB128 number.
fn leb(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

/// A WebAssembly module whose only section is a `name` section with these function names (subsection 1), as the linker writes it.
pub(super) fn named_module(names: &[&str]) -> Vec<u8> {
    let mut functions = Vec::new();
    leb(names.len() as u64, &mut functions);
    for (index, name) in names.iter().enumerate() {
        leb(index as u64, &mut functions);
        leb(name.len() as u64, &mut functions);
        functions.extend(name.as_bytes());
    }
    let mut payload = Vec::new();
    leb(4, &mut payload);
    payload.extend(b"name");
    // A module name first (subsection 0), which is read past.
    payload.extend([0, 4, 3]);
    payload.extend(b"web");
    payload.push(1);
    leb(functions.len() as u64, &mut payload);
    payload.extend(functions);
    let mut module = b"\0asm\x01\0\0\0".to_vec();
    // A type section first: a section of another kind is read past.
    module.extend([1, 1, 0]);
    module.push(0);
    leb(payload.len() as u64, &mut module);
    module.extend(payload);
    module
}

/// Names of functions of the web module as the linker writes them (Rust's v0 mangling): none of a builders' module.
pub(super) const KEPT_NAMES: [&str; 4] = [
    "_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil5hooks4find",
    "_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil5basic6master",
    "_RNvNtNtCs1abcdEFGH_15diacraft_ui_egui8stencils13family_garden4draw",
    "_RNvMNtCszmZzrkA6DC_4core5sliceSj8containsCs4eoCVUFgYvk_15diacraft_engine",
];

// ------------------------------------------------------------------------------------------------------------------------------ the copy

#[test]
fn the_files_the_index_names_are_copied_from_the_generators_folder_and_nothing_else() {
    let dir = Dir::new("stencil-copy");
    generator_folder(&dir, "gen");
    dir.write("gen/other.0123456789abcdef.diacraft-stencil", "a file of another build");
    std::fs::create_dir_all(dir.path().join("app")).unwrap();
    stencil_dir::copy(&dir.path().join("gen"), &dir.path().join("app"), &wanted()).unwrap();
    let mut copied: Vec<String> =
        std::fs::read_dir(dir.path().join("app/stencils")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    copied.sort();
    assert_eq!(
        copied,
        wanted().iter().map(|f| f.name.clone()).collect::<Vec<_>>(),
        "the index's files and no other: not the table, the index or another build's file"
    );
    assert_eq!(std::fs::read(dir.path().join("app/stencils").join(&wanted()[0].name)).unwrap(), STENCILS[0].1);
    // A second copy into the same folder: the build already has `stencils/`.
    let error = stencil_dir::copy(&dir.path().join("gen"), &dir.path().join("app"), &wanted()).unwrap_err();
    assert!(error.contains("already has a file or folder of that name"), "{error}");
}

#[test]
fn a_generators_folder_that_lacks_a_file_of_the_index_or_is_not_there_is_refused_with_the_command_that_fixes_it() {
    let dir = Dir::new("stencil-copy-missing");
    generator_folder(&dir, "gen");
    std::fs::remove_file(dir.path().join("gen").join(&wanted()[1].name)).unwrap();
    std::fs::create_dir_all(dir.path().join("app")).unwrap();
    let error = stencil_dir::copy(&dir.path().join("gen"), &dir.path().join("app"), &wanted()).unwrap_err();
    assert!(error.contains(&wanted()[1].name) && error.contains("the folder does not hold it") && error.contains("cargo xtask stencils"), "{error}");
    std::fs::create_dir_all(dir.path().join("app2")).unwrap();
    let error = stencil_dir::copy(&dir.path().join("none"), &dir.path().join("app2"), &wanted()).unwrap_err();
    assert!(error.contains("no folder of stencil files there"), "{error}");
}

// ------------------------------------------------------------------------------------------------------------------------- the check of the folder

/// A finished app folder with the stencil files of [`wanted`] in `stencils/`, as `cargo xtask site --web` makes it.
fn app_with_stencils() -> Dir {
    let out = out_dir_with(super::app_tests::EMPTY_WASM);
    for (id, bytes) in STENCILS {
        out.write(&format!("stencils/{}", index_file(id, bytes).name), bytes);
    }
    out
}

#[test]
fn an_app_folder_with_exactly_the_files_of_the_index_passes_and_says_them_in_one_line() {
    let out = app_with_stencils();
    let report = app::check_with(out.path(), &wanted()).unwrap();
    let bytes: u64 = STENCILS.iter().map(|(_, b)| b.len() as u64).sum();
    assert_eq!(report.stencils, stencil_dir::Summary { files: 2, bytes, largest: STENCILS[1].1.len() as u64 });
    let lines = report.lines();
    assert!(!lines.iter().any(|l| l.starts_with("site: app/stencils/")), "no line for each stencil file: {lines:?}");
    assert!(
        lines.iter().any(|l| l.starts_with("site: app: stencils/ holds the 2 stencil files the stencil index names")
            && l.contains("each of the size and the SHA-256 the index gives")),
        "{lines:?}"
    );
    // `_headers` keeps them for a year (the rule for `/stencils/*`), by the rule of a name that is the hash of its own bytes.
    assert_eq!(
        report.caching.kept,
        2 + app::check(app_with_stencils_removed().path()).unwrap().caching.kept,
        "the two stencil files are kept for a year"
    );
}

/// An app folder with no `stencils/`.
fn app_with_stencils_removed() -> Dir {
    out_dir_with(super::app_tests::EMPTY_WASM)
}

/// One case of the next test: what is wrong, the change to the app's folder that makes it so, and the words of the refusal.
type Case<'a> = (&'a str, &'a dyn Fn(&Dir), &'a str);

#[test]
fn the_check_refuses_a_stencil_folder_that_breaks_one_point_of_the_rule_in_words() {
    let first = wanted()[0].name.clone();
    let second = wanted()[1].name.clone();
    let cases: [Case; 6] = [
        (
            "a file of the index is missing",
            &|out: &Dir| std::fs::remove_file(out.path().join("stencils").join(&second)).unwrap(),
            "the app's folder does not hold it",
        ),
        (
            "a file the index does not name",
            &|out: &Dir| out.write("stencils/extra.0123456789abcdef.diacraft-stencil", "PK"),
            "stencils/extra.0123456789abcdef.diacraft-stencil: in the app's folder, and the stencil index does not name it",
        ),
        ("a file of another size", &|out: &Dir| out.write(&format!("stencils/{first}"), b"PK"), "bytes, and the stencil index says"),
        (
            "a file of the same size and other bytes",
            &|out: &Dir| {
                let mut bytes = STENCILS.iter().find(|(id, _)| first.starts_with(id)).unwrap().1.to_vec();
                bytes[3] ^= 1;
                out.write(&format!("stencils/{first}"), bytes);
            },
            "do not have the SHA-256 the stencil index gives",
        ),
        (
            "a file in a folder of its own",
            &|out: &Dir| out.write("stencils/more/x.0123456789abcdef.diacraft-stencil", "PK"),
            "the stencil index does not name it",
        ),
        ("a file of another kind", &|out: &Dir| out.write("stencils/readme.txt", "hello"), "a file of a kind the app does not use"),
    ];
    for (what, change, wanted_words) in cases {
        let out = app_with_stencils();
        change(&out);
        let error = app::check_with(out.path(), &wanted()).map(|_| ()).unwrap_err();
        assert!(error.contains(wanted_words), "{what}: {error}");
    }
    // A stencil file is a file of the app: over the budget of one (4 MiB), it is refused in the words of the budget, which say where to read what to do.
    let large = vec![b'x'; (app::FILE_BUDGET + 1) as usize];
    let big = index_file("big", &large);
    let out = app_with_stencils();
    out.write(&format!("stencils/{}", big.name), &large);
    let mut files = wanted();
    files.push(big.clone());
    let error = app::check_with(out.path(), &files).map(|_| ()).unwrap_err();
    assert!(error.contains(&big.name) && error.contains("is over the budget") && error.contains("docs/website.md"), "{error}");
    // With no index, the folder holds no stencil file: what the check of an app without stencils says.
    let error = app::check(app_with_stencils().path()).map(|_| ()).unwrap_err();
    assert!(error.contains("the stencil index does not name it"), "{error}");
}

#[test]
fn the_check_of_the_folder_alone_holds_each_point_for_files_it_is_given() {
    let out = app_with_stencils();
    let mut files: Vec<(String, u64)> = wanted().iter().map(|f| (format!("stencils/{}", f.name), f.bytes)).collect();
    files.push(("index.html".to_owned(), 10));
    let summary = stencil_dir::check(out.path(), &files, &wanted()).unwrap();
    assert_eq!(summary.files, 2);
    // The size the folder says is held to the index's before a byte is read.
    files[0].1 += 1;
    assert!(stencil_dir::check(out.path(), &files, &wanted()).unwrap_err().contains("the stencil index says"));
    // A file the index names that the list lacks.
    files.remove(0);
    assert!(stencil_dir::check(out.path(), &files, &wanted()).unwrap_err().contains("does not hold it"));
    // No index: no file may be there; and none there passes.
    assert!(stencil_dir::check(out.path(), &files, &[]).unwrap_err().contains("does not name it"));
    assert_eq!(stencil_dir::check(out.path(), &[("index.html".to_owned(), 10)], &[]).unwrap(), stencil_dir::Summary::default());
}

// -------------------------------------------------------------------------------------------------------------------- the builders' modules

#[test]
fn the_list_of_the_builders_modules_is_read_and_one_that_names_nothing_or_another_path_is_refused() {
    let dir = Dir::new("builders");
    dir.write("good.txt", "# the modules\n\ndiacraft_engine::stencil::family_garden\n  diacraft_engine::stencil::uml_class  \n");
    assert_eq!(stencil_dir::read_builders(&dir.path().join("good.txt")).unwrap(), ["family_garden", "uml_class"]);
    for (text, said) in [
        ("# nothing\n", "names no module"),
        ("diacraft_engine::stencil::\n", "is not a module of diacraft_engine::stencil"),
        ("diacraft_engine::stencil::Family\n", "is not a module"),
        ("diacraft_engine::stencil::a::b\n", "is not a module"),
        ("diacraft_ui_egui::stencils::x\n", "is not a module"),
        ("diacraft_engine::stencil::9x\n", "is not a module"),
    ] {
        dir.write("bad.txt", text);
        let error = stencil_dir::read_builders(&dir.path().join("bad.txt")).unwrap_err();
        assert!(error.contains(said), "{text:?}: {error}");
    }
    let many: String = (0..300).map(|n| format!("diacraft_engine::stencil::m{n}\n")).collect();
    dir.write("many.txt", many);
    assert!(stencil_dir::read_builders(&dir.path().join("many.txt")).unwrap_err().contains("more than 256 modules"));
    let error = stencil_dir::read_builders(&dir.path().join("none.txt")).unwrap_err();
    assert!(error.contains("the list of the builders' modules"), "{error}");
}

#[test]
fn a_function_is_of_a_module_by_its_mangled_or_demangled_path_and_of_no_other() {
    for name in [
        "_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil13family_garden6finish",
        "_RNvNtNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil13family_garden3bed4held",
        "_ZN15diacraft_engine7stencil13family_garden6finish17h0123456789abcdefE",
        "diacraft_engine::stencil::family_garden::finish",
        "diacraft_engine[4e0c]::stencil::family_garden::bed::held",
        "<diacraft_engine::stencil::family_garden::Bed as core::fmt::Debug>::fmt",
    ] {
        assert!(stencil_dir::is_of(name, "family_garden"), "{name}");
    }
    for name in [
        "_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil15family_garden_x6finish",
        "_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil5hooks6garden",
        "_RNvNtNtCs1abcdEFGH_15diacraft_ui_egui8stencils13family_garden4draw",
        "diacraft_engine::stencil::family_garden_x::finish",
        "diacraft_engine::stencil::hooks::family_garden",
        "my_diacraft_engine::stencil::family_garden::finish",
        "diacraft_ui_egui::stencil::family_garden::finish",
        "family_garden",
    ] {
        assert!(!stencil_dir::is_of(name, "family_garden"), "{name}");
    }
}

#[test]
fn a_module_with_a_function_of_a_builders_module_is_refused_naming_it_and_one_with_none_passes() {
    let builders = vec!["family_garden".to_owned(), "arrows".to_owned()];
    assert_eq!(stencil_dir::check_builders(&named_module(&KEPT_NAMES), &builders), Ok(KEPT_NAMES.len()));
    let mut names = KEPT_NAMES.to_vec();
    names.push("_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil13family_garden6finish");
    names.push("_RNvNtNtCs4eoCVUFgYvk_15diacraft_engine7stencil6arrows5table");
    let error = stencil_dir::check_builders(&named_module(&names), &builders).unwrap_err();
    assert!(error.contains("the module holds 2 functions of the modules that build the stencils outside the basic set"), "{error}");
    assert!(error.contains("family_garden6finish") && error.contains("6arrows5table") && error.contains("stencil-tables"), "{error}");
    // Many are said by their count, and a few by name.
    let many: Vec<String> = (0..20).map(|n| format!("_RNvNtNtCs4e_15diacraft_engine7stencil6arrows{}f{n}", 1 + n.to_string().len())).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let error = stencil_dir::check_builders(&named_module(&many), &builders).unwrap_err();
    assert!(error.contains("holds 20 functions") && error.matches("_RNv").count() == 5, "{error}");
    // An empty list would let any module pass.
    assert!(stencil_dir::check_builders(&named_module(&names), &[]).unwrap_err().contains("empty"));
}

#[test]
fn a_module_with_no_name_section_or_one_that_is_cut_off_is_an_error_and_not_a_panic() {
    let builders = vec!["arrows".to_owned()];
    let error = stencil_dir::check_builders(super::app_tests::EMPTY_WASM, &builders).unwrap_err();
    assert!(error.contains("no `name` section"), "{error}");
    assert!(stencil_dir::check_builders(b"<!DOCTYPE html>", &builders).unwrap_err().contains("not a WebAssembly module"));
    let whole = named_module(&KEPT_NAMES);
    for cut in 9..whole.len() {
        // Every shorter module is refused in words (a few cuts end between sections and read as a module with no names).
        assert!(stencil_dir::check_builders(&whole[..cut], &builders).is_err(), "cut at {cut}");
    }
    // A section that says it is larger than the module, a name that says it is longer than its section, and a count past the limit.
    let mut long = whole.clone();
    long[9] = 0xff;
    assert!(stencil_dir::check_builders(&long, &builders).is_err());
    let huge = {
        let mut payload = vec![4];
        payload.extend(b"name");
        payload.extend([1, 6, 0xff, 0xff, 0xff, 0xff, 0x7f, 0]);
        let mut module = b"\0asm\x01\0\0\0".to_vec();
        module.push(0);
        leb(payload.len() as u64, &mut module);
        module.extend(payload);
        module
    };
    assert!(stencil_dir::check_builders(&huge, &builders).unwrap_err().contains("at most"));
}

#[test]
fn the_module_and_the_list_are_read_from_their_files_and_each_is_named_when_it_is_not_there() {
    let dir = Dir::new("named-module");
    generator_folder(&dir, "gen");
    dir.write("web.wasm", named_module(&KEPT_NAMES));
    assert_eq!(stencil_dir::check_module(&dir.path().join("web.wasm"), &dir.path().join("gen/builders.txt")), Ok((2, KEPT_NAMES.len())));
    let error = stencil_dir::check_module(&dir.path().join("none.wasm"), &dir.path().join("gen/builders.txt")).unwrap_err();
    assert!(error.contains("none.wasm") && error.contains("--module FILE"), "{error}");
    let error = stencil_dir::check_module(&dir.path().join("web.wasm"), &dir.path().join("gen/none.txt")).unwrap_err();
    assert!(error.contains("none.txt") && error.contains("--stencils"), "{error}");
    dir.write("bad.wasm", named_module(&["_RNvNtNtCs4e_15diacraft_engine7stencil13family_garden6finish"]));
    let error = stencil_dir::check_module(&dir.path().join("bad.wasm"), &dir.path().join("gen/builders.txt")).unwrap_err();
    assert!(error.contains("bad.wasm: the module holds 1 functions"), "{error}");
}

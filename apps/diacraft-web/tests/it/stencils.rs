//! The stencil files the web build fetches (of the stencils-on-demand design): what the page decides without a browser (the address, the queue of at most four
//! fetches, the check against the engine's index), and what the browser shell is held to (relative addresses, the fetch's bounds, the hosts of the window).

use diacraft_browser::stencils::{self, MOST_AT_ONCE, Queue, STENCIL_DIR, address, is_stencil_file, verdict};
use diacraft_engine::stencil::store::{self, Provider, Want, Why, with_provider};

use crate::read;

fn want(id: &'static str) -> Want {
    Want {
        id,
        title: "A Stencil",
        name: "a-stencil.0123456789abcdef.diacraft-stencil",
        bytes: 10,
        sha256: "0000000000000000000000000000000000000000000000000000000000000001",
    }
}

fn digest(last: u8) -> [u8; 32] {
    let mut d = [0u8; 32];
    d[31] = last;
    d
}

#[test]
fn the_address_is_the_stencils_folder_beside_the_app_and_names_no_domain() {
    assert_eq!(STENCIL_DIR, "stencils/");
    assert_eq!(address(&want("a")).as_deref(), Some("stencils/a-stencil.0123456789abcdef.diacraft-stencil"));
    for name in [
        "",
        ".diacraft-stencil",
        "a.diacraft-stencil/../x.diacraft-stencil",
        "../a.diacraft-stencil",
        "a/b.diacraft-stencil",
        "a b.diacraft-stencil",
        "a?x=1.diacraft-stencil",
        "a#b.diacraft-stencil",
        ".hidden.diacraft-stencil",
        "a..b.diacraft-stencil",
        "https://example.com/a.diacraft-stencil",
        "//example.com/a.diacraft-stencil",
        "a.vssx",
        "a.png",
        "a\\b.diacraft-stencil",
    ] {
        assert!(!is_stencil_file(name), "{name:?}");
        let got = Want { name, ..want("a") };
        assert_eq!(address(&got), None, "{name:?}");
    }
    assert!(!is_stencil_file(&format!("{}.diacraft-stencil", "a".repeat(128))));
}

/// The page never asks for more than four files at once, takes the others in the order they were asked for, and never asks for one twice.
#[test]
fn at_most_four_fetches_run_and_the_others_wait_in_order() {
    let ids = ["a", "b", "c", "d", "e", "f", "g"];
    let mut queue = Queue::default();
    for id in ids {
        assert!(queue.want(want(id)));
    }
    assert!(!queue.want(want("b")), "a file that waits is not asked for twice");
    assert_eq!(MOST_AT_ONCE, 4);
    let mut started = Vec::new();
    while let Some(next) = queue.start() {
        started.push(next.id);
    }
    assert_eq!(started, ["a", "b", "c", "d"]);
    assert_eq!((queue.running(), queue.waiting()), (4, 3));
    assert!(!queue.want(want("c")), "a file that runs is not asked for twice");
    // A place that is free goes to the oldest that waits.
    queue.done("b");
    assert_eq!(queue.start().map(|w| w.id), Some("e"));
    assert!(queue.start().is_none());
    queue.done("a");
    queue.done("c");
    assert_eq!((queue.start().map(|w| w.id), queue.start().map(|w| w.id), queue.start().map(|w| w.id)), (Some("f"), Some("g"), None));
    // A file that ended, well or not, may be asked for again.
    queue.done("d");
    assert!(queue.want(want("d")));
    assert_eq!(queue.start().map(|w| w.id), Some("d"));
    // Ending a file that is not there changes nothing.
    queue.done("nothing");
    assert_eq!(queue.running(), 4);
}

/// A download is held to the index's size and SHA-256, and any difference is the same failure, "from another version of DiaCraft, or damaged".
#[test]
fn a_download_that_is_not_the_indexs_file_is_one_failure_in_words() {
    let file = want("a");
    assert_eq!(verdict(&file, 10, Some(digest(1))), Ok(()));
    assert_eq!(
        verdict(&file, 10, None),
        Ok(()),
        "where the browser has no crypto.subtle the size alone is checked here (the engine checks the digest again)"
    );
    for (what, got, found) in [
        ("shorter", 9, Some(digest(1))),
        ("longer", 11, Some(digest(1))),
        ("empty", 0, Some(digest(1))),
        ("another digest", 10, Some(digest(2))),
        ("another size and digest", 12, Some(digest(2))),
    ] {
        assert_eq!(verdict(&file, got, found), Err(Why::OtherVersion), "{what}");
    }
    // An index entry whose digest is no digest is not a file that can be vouched for.
    let broken = Want { sha256: "xyz", ..file };
    assert_eq!(verdict(&broken, 10, Some(digest(1))), Err(Why::OtherVersion));
    let words = store::Unavailable { stencil: "arrows", title: "Arrow Shapes", why: Why::OtherVersion }.to_string();
    assert_eq!(
        words,
        "Arrow Shapes could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft."
    );
}

/// Every stencil file the index names has an address the page can fetch, a digest the check can read, and a size within what the page reserves for a fetch.
#[test]
fn every_stencil_file_the_index_names_can_be_fetched_by_the_page() {
    let mut ids: Vec<&'static str> = diacraft_engine::stencil::stencils().iter().map(|s| s.id).collect();
    ids.extend(diacraft_engine::stencil::bundled_rows::rows().iter().map(|row| row.id));
    let wants = with_provider(&Provider::fetched(), || {
        for id in &ids {
            store::request(id);
        }
        store::take_wanted()
    });
    // Everything but the basic set is a file: the index of 0.2.7 holds some 270 of them.
    assert!(wants.len() > 250, "{}", wants.len());
    for want in &wants {
        assert!(!store::BASIC_SET.contains(&want.id), "{}: the basic set is built in", want.id);
        assert!(address(want).is_some(), "{}: {}", want.id, want.name);
        assert!(stencils::verdict(want, usize::try_from(want.bytes).unwrap(), None).is_ok());
        assert!(diacraft_browser::assets::hex32(want.sha256).is_some(), "{}: a digest", want.id);
        assert!(want.bytes > 0 && want.bytes < (4 << 20), "{}: {} bytes", want.id, want.bytes);
        assert!(want.name.starts_with(&format!("{}.", want.id)), "{}: {}", want.id, want.name);
    }
    let names: std::collections::HashSet<&str> = wants.iter().map(|want| want.name).collect();
    assert_eq!(names.len(), wants.len(), "no two stencils share a file");
}

/// The browser's fetch of a stencil never leaves the page's folder, fetches nothing from any other site, and is read in bounded pieces: what the source of `web_stencils.rs` says.
#[test]
fn the_browsers_fetch_is_relative_to_the_page_and_bounded() {
    let source = read("src/web_stencils.rs");
    assert!(source.contains("fetch_with_str(&format!(\"./{address}\"))"), "the address is relative to the page's folder");
    for forbidden in ["http://", "https://", "//example", "no-cors", "mode:", "credentials"] {
        assert!(!source.contains(forbidden), "web_stencils.rs holds {forbidden:?}");
    }
    // Room asked for before the first byte, one more byte than the index says refused, the size and the digest held to the index, at most four at once.
    for needed in ["try_reserve_exact(expected)", ".filter(|to| *to <= expected)", "stencils::verdict(want, bytes.len(), digest)", "start_what_may()"]
    {
        assert!(source.contains(needed), "web_stencils.rs has no `{needed}`");
    }
    // Every failure is the engine's words, never a panic: the shell may not unwrap.
    assert!(!source.contains(".unwrap(") && !source.contains(".expect(") && !source.contains("panic!"));
    // The page makes the window with its stencil host.
    assert!(read("src/web.rs").contains("crate::web_stencils::WebStencils"), "the shell gives the window the page's stencil host");
    assert!(read("src/page.rs").contains("with_stencil_host(stencils)"));
    // The page's content security policy keeps fetching from its own site only.
    assert!(read("_headers").contains("connect-src 'self';"));
}

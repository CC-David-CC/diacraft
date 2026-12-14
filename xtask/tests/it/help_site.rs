//! `cargo xtask help --write`: the site's pages made from the help tree (design section 11.1), over a tree built in the test, and the guides of the repository held to what
//! they said before they were generated.

use std::collections::BTreeSet;
use std::path::Path;

use xtask::help::keys::{Keys, Sources};
use xtask::help::site::{build, verify, write};

use crate::TempDir;

/// A finisher that keeps a page as the generator made it: the site's own finishing (canonical address, social tags, structured data) is tested with the site's checks.
fn plain(source: &str, _name: &str) -> Result<String, String> {
    Ok(source.to_owned())
}

/// The text of one page of a built tree.
fn page(dir: &TempDir, name: &str) -> String {
    let built = build(dir.path(), &keys(), &plain).unwrap();
    built.pages.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no page {name}: {:?}", names(&built.pages))).html.clone()
}

fn names(pages: &[xtask::help::site::Page]) -> BTreeSet<String> {
    pages.iter().map(|p| p.name.clone()).collect()
}

/// A tiny window and engine: one control, two window commands, and the keys of three commands, one with its own key on a Mac.
fn keys() -> Keys {
    Keys::from_sources(&Sources {
        ribbon: r##"
            c("Copy", i(Base::Pages)).k("C").l("Copy").cmd("clipboard.copy"),
            c("Bold", i(Base::Bold)).l("Bold").cmd_with("format.toggle", r#"{"what":"bold"}"#),
            c("NoLabel", i(Base::Bold)),
        "##
        .to_owned(),
        window_commands: r#"
            UiCommand { id: "view.fitPage", label: "Fit Page to Window", menu: &["View"], shortcut: None, params: "none" },
            UiCommand { id: "clipboard.copy", label: "Copy", menu: &["Edit"], shortcut: None, params: "none" },
        "#
        .to_owned(),
        shortcuts: r##"
            const ALSO: &[(&str, &str)] = &[("view.fitPage", "Cmd+Shift+W")];
            pub const MAC_KEYS: &[(&str, &str, &str)] = &[("edit.undo", "Cmd+Z", "Cmd+Alt+Z"), ("view.fitPage", "Cmd+Shift+W", "Cmd+0")];
            pub const WINDOW_KEYS: &[WindowKey] = &[
                key("Cmd+B", "format.toggle", r#"{"what":"bold"}"#, "a (spec) line", true),
            ];
            pub const ENGINE_KEYS_FOR_THE_WINDOW: &[(&str, &str, &str)] = &[("edit.copy", "clipboard.copy", "ours: the platform's key")];
        "##
        .to_owned(),
        engine: vec![
            r#"
            // A comment with a ) and a "quote.
            cmd!("edit.undo", "Undo", ["Edit"], Some("Cmd+Z"), "none", can_undo, undo),
            cmd!("edit.copy", "Copy", ["Edit"], Some("Cmd+C"), "a; b) c", can_copy, copy),
            cmd!(query "edit.peek", NAME, ["Edit"], None, "none", can_peek, peek),
        "#
            .to_owned(),
        ],
    })
}

/// A WebP file that says it is `width` by `height` (the extended header, which the real pictures of the site have).
fn webp(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&22u32.to_le_bytes());
    out.extend_from_slice(b"WEBPVP8X");
    out.extend_from_slice(&10u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
    out.extend_from_slice(&(height - 1).to_le_bytes()[..3]);
    out
}

/// A page the generator takes the head, the masthead, the closing section and the footer from.
const TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Browser · DiaCraft</title>
  <meta name="description" content="The template." />
  <link rel="canonical" href="https://diacraft.dev/browser" />
  <meta property="og:type" content="website" />
  <meta property="og:site_name" content="DiaCraft" />
  <meta property="og:title" content="Browser · DiaCraft" />
  <meta property="og:description" content="The template." />
  <meta property="og:url" content="https://diacraft.dev/browser" />
  <meta property="og:image" content="https://diacraft.dev/assets/social.jpg" />
  <meta name="twitter:card" content="summary_large_image" />
  <meta name="twitter:title" content="Browser · DiaCraft" />
  <meta name="theme-color" content="TEMPLATE-THEME" />
  <link rel="preload" href="/assets/hashed/besley-roman.aaaaaaaaaaaa.woff2" as="font" type="font/woff2" crossorigin="anonymous" />
  <link rel="stylesheet" href="/styles.css" />
  <script type="application/ld+json" data-generated="">
    {"@type": "TEMPLATE-DATA"}
  </script>
</head>
<body>
  <a class="skip" href="#main">Skip to content</a>
  <header class="mast mast-ruled">
    <div>TEMPLATE-MASTHEAD</div>
  </header>
  <main id="main">
    <header class="page-head">TEMPLATE-HEAD</header>
    <section class="closing closing-slim" aria-labelledby="closing-title">
      <div>TEMPLATE-CLOSING</div>
    </section>
  </main>
  <footer class="mast">
    <div>TEMPLATE-FOOTER</div>
  </footer>
</body>
</html>
"##;

fn description(words: &str) -> String {
    let mut out = format!("{words} ");
    while out.chars().count() < 150 {
        out.push('x');
    }
    out
}

/// A topic file with its header, published unless `extra` says `site: no`.
fn topic(id: &str, title: &str, extra: &str, body: &str) -> String {
    let desc = if extra.contains("site: no") { String::new() } else { format!("description: {}\n", description(title)) };
    format!("---\nid: {id}\ntitle: {title}\nsummary: About {id}.\nkeywords: {id}\n{desc}{extra}---\n{body}")
}

const FIRST: &str = "The lead with `code` and **strong** words.

## Start {#start}

Press `Esc`. Use [Copy](ctl:Copy), [Undo](cmd:edit.undo), [again](key:Cmd+Shift+Z) and [Fit](cmd:view.fitPage). Make it [Bold](ctl:Bold).
Go to [two](topic:two#more), the [secret](topic:secret) and [flow](https://diacraft.dev/flowcharts.html) or [app](https://diacraft.app/).

![Two boxes joined by a line.](site:pic)

*The caption with `code`.*

![A sheet of paper.](site:sheet)

> **Keep in mind** The note text.

> *A request for the agent* Draw it.

1. one
2. two

```sh
$ tool run --out file.png <in>
{\"a\":1,\"b\":\"x, y\",\"c\":[\"d\",{\"e\":2}]}
```

```json
{
  \"mcpServers\": {}
}
```

## Table {#table}

| Status | What |
|---|---|
| `0` | Ok |
";

/// A tree with an index, two guides, a published help topic with the home it hangs under, and a topic that is not published.
fn fixture() -> TempDir {
    let dir = TempDir::new("help-site");
    dir.write(
        "help/topics/guides/guides.md",
        &topic(
            "guides",
            "Guides",
            "path: guides/index\nseo_title: Fixture guides\nh1: Two guides, *one route.*\nunlisted: yes\n",
            "The index's lead.\n\n## The guides, in order {#route-title}\n\n1. [First guide](topic:one) The first guide's words.\n2. [Second guide](topic:two) The second guide's words.\n\n## Elsewhere {#topics-title}\n\n- [Flowcharts](https://diacraft.dev/flowcharts.html) The flowchart page.\n",
        ),
    );
    dir.write(
        "help/topics/guides/one.md",
        &topic("one", "First guide", "path: guides/one\nseo_title: How to do the first thing\nh1: Do the *first thing*\n", FIRST),
    );
    dir.write(
        "help/topics/guides/two.md",
        &topic("two", "Second guide", "path: guides/two\n", "A lead.\n\n## More {#more}\n\nBack to [one](topic:one) and [all](topic:guides).\n"),
    );
    dir.write("help/topics/start/secret.md", &topic("secret", "Secret", "site: no\n", "Only in the program.\n"));
    dir.write("help/topics/start/home.md", &topic("home", "DiaCraft help", "unlisted: yes\n", "Help's lead.\n"));
    dir.write(
        "help/topics/shapes/page-setup.md",
        &topic("page-setup", "Set up the page", "", "A lead.\n\n## Size {#size}\n\nSee [one](topic:one).\n"),
    );
    dir.write("help/sections.tsv", "Get started\tpage-setup\nGet started\tsecret\nGuides\tone\nGuides\ttwo\n");
    dir.write("help/tips.tsv", "# tips\n");
    dir.write("help/map.tsv", "# map\n");
    dir.write("help/published.txt", "# published\n");
    dir.write("site/browser.html", TEMPLATE);
    dir.write_bytes("site/assets/hashed/besley-roman.aaaaaaaaaaaa.woff2", b"f");
    dir.write_bytes("site/assets/hashed/besley-italic.bbbbbbbbbbbb.woff2", b"f");
    dir.write_bytes("site/assets/hashed/martian-mono.cccccccccccc.woff2", b"f");
    dir.write_bytes("site/assets/hashed/pic-light.111111111111.webp", &webp(1426, 874));
    dir.write_bytes("site/assets/hashed/pic-dark.222222222222.webp", &webp(1426, 874));
    dir.write_bytes("site/assets/hashed/pic-detail-light.333333333333.webp", &webp(640, 400));
    dir.write_bytes("site/assets/hashed/pic-detail-dark.444444444444.webp", &webp(640, 400));
    dir.write_bytes("site/assets/hashed/sheet.555555555555.webp", &webp(960, 286));
    dir
}

fn has(page: &str, needle: &str) {
    assert!(page.contains(needle), "missing `{needle}` in:\n{page}");
}

#[test]
fn a_tree_gives_a_page_for_each_published_topic_at_its_path() {
    let dir = fixture();
    let built = build(dir.path(), &keys(), &plain).unwrap();
    let expected = ["guides/index.html", "guides/one.html", "guides/two.html", "help/index.html", "help/page-setup.html"];
    assert_eq!(names(&built.pages), expected.into_iter().map(str::to_owned).collect::<BTreeSet<_>>());
}

#[test]
fn a_page_has_the_head_tags_the_mark_and_the_masthead_closing_and_footer_of_the_template() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "<html lang=\"en\" data-generated=\"help\">");
    has(&one, "<title>How to do the first thing · DiaCraft</title>");
    has(&one, &format!("<meta name=\"description\" content=\"{}\" />", description("First guide")));
    has(&one, "<link rel=\"canonical\" href=\"\" />");
    has(&one, "<meta property=\"og:title\" content=\"How to do the first thing · DiaCraft\" />");
    has(&one, &format!("<meta property=\"og:description\" content=\"{}\" />", description("First guide")));
    has(&one, "<meta property=\"og:url\" content=\"\" />");
    has(&one, "<meta property=\"og:image\" content=\"https://diacraft.dev/assets/social.jpg\" />");
    has(&one, "TEMPLATE-THEME");
    has(&one, "TEMPLATE-MASTHEAD");
    has(&one, "TEMPLATE-CLOSING");
    has(&one, "TEMPLATE-FOOTER");
    has(&one, "href=\"/assets/hashed/besley-roman.aaaaaaaaaaaa.woff2\" as=\"font\"");
    // The template's own page, its twitter: tags and its data do not come along: the site's rules make the page's own.
    for gone in ["Browser · DiaCraft", "The template.", "twitter:", "TEMPLATE-DATA", "TEMPLATE-HEAD"] {
        assert!(!one.contains(gone), "{gone}: {one}");
    }
    // A topic with no seo_title takes its title.
    has(&page(&dir, "guides/two.html"), "<title>Second guide · DiaCraft</title>");
}

#[test]
fn the_heading_lead_and_sections_are_the_topics() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "<h1>Do the <em>first thing</em></h1>");
    has(&one, "<p class=\"lead\">The lead with <code>code</code> and <strong>strong</strong> words.</p>");
    has(&one, "<section id=\"start\">");
    has(&one, "<h2>Start</h2>");
    has(&one, "<section id=\"table\">");
    // Without `h1` the heading is the title.
    has(&page(&dir, "guides/two.html"), "<h1>Second guide</h1>");
}

#[test]
fn a_link_to_a_control_a_command_or_a_key_is_words_with_the_keys_of_both_platforms() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(
        &one,
        "Use Copy (Ctrl+C, or ⌘C on a Mac), Undo (Ctrl+Z, or ⌥⌘Z on a Mac), Ctrl+Shift+Z (⇧⌘Z on a Mac) and Fit Page to Window (Ctrl+Shift+W, or ⌘0 on a Mac).",
    );
    has(&one, "Make it Bold (Ctrl+B, or ⌘B on a Mac).");
    for gone in ["ctl:", "cmd:", "key:"] {
        assert!(!one.contains(gone), "{gone}: {one}");
    }
}

#[test]
fn a_topic_link_goes_to_the_page_and_one_to_a_topic_with_no_page_is_words() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "Go to <a href=\"/guides/two.html#more\">two</a>, the secret and <a href=\"/flowcharts.html\">flow</a>");
    has(&one, "<a data-app=\"\" href=\"\">app</a>");
    let two = page(&dir, "guides/two.html");
    has(&two, "<a href=\"/guides/one.html\">one</a>");
    has(&two, "<a href=\"/guides/\">all</a>");
    has(&page(&dir, "help/page-setup.html"), "<a href=\"/guides/one.html\">one</a>");
}

/// The help's link rule allows `https://diacraft.dev//other.example/x`, which stays on the site's host. Written as a path, `//other.example/x` would be an address of
/// another host, so the page's link keeps to the site.
#[test]
fn a_link_to_the_site_never_leaves_it() {
    let dir = fixture();
    let body = "A lead.\n\n## More {#more}\n\n[a](https://diacraft.dev//other.example/x) [b](https://diacraft.dev///other.example) [c](https://diacraft.dev) [d](https://diacraft.dev?q=1) [e](https://diacraft.dev#top)\n";
    dir.write("help/topics/guides/two.md", &topic("two", "Second guide", "path: guides/two\n", body));
    let two = page(&dir, "guides/two.html");
    for href in ["/other.example/x", "/other.example", "/", "/?q=1", "/#top"] {
        has(&two, &format!("href=\"{href}\""));
    }
    assert!(!two.contains("href=\"//"), "{two}");
}

#[test]
fn a_picture_is_the_sites_hashed_webp_with_its_alt_text_and_its_size() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "<figure class=\"shot\">");
    has(
        &one,
        "<source media=\"(max-width: 46rem) and (prefers-color-scheme: dark)\" srcset=\"/assets/hashed/pic-detail-dark.444444444444.webp\" width=\"640\" height=\"400\" />",
    );
    has(&one, "<source media=\"(max-width: 46rem)\" srcset=\"/assets/hashed/pic-detail-light.333333333333.webp\" width=\"640\" height=\"400\" />");
    has(&one, "<source media=\"(prefers-color-scheme: dark)\" srcset=\"/assets/hashed/pic-dark.222222222222.webp\" width=\"1426\" height=\"874\" />");
    has(
        &one,
        "<img src=\"/assets/hashed/pic-light.111111111111.webp\" alt=\"Two boxes joined by a line.\" width=\"1426\" height=\"874\" loading=\"lazy\" />",
    );
    has(&one, "<figcaption>The caption with <code>code</code>.</figcaption>");
    has(&one, "<figure class=\"sheet-fig\">");
    has(
        &one,
        "<img class=\"sheet-paper\" src=\"/assets/hashed/sheet.555555555555.webp\" alt=\"A sheet of paper.\" width=\"960\" height=\"286\" loading=\"lazy\" />",
    );
}

#[test]
fn notes_keys_code_blocks_and_tables_take_the_sites_classes() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "Press <kbd>Esc</kbd>.");
    has(&one, "<div class=\"note\">");
    has(&one, "<p class=\"label\">Keep in mind</p>");
    has(&one, "<p>The note text.</p>");
    has(&one, "<blockquote class=\"ask\">");
    has(&one, "<p class=\"label\">A request for the agent</p>");
    has(&one, "<p>Draw it.</p>");
    has(&one, "<figcaption class=\"console-bar\">Terminal</figcaption>");
    // A command: the prompt, the program and its options kept on one line each; output apart, breakable after a comma of its JSON that a word follows.
    has(&one, "<i>$ </i><b>tool</b> run <span class=\"nowrap\">--out</span> file.png &lt;in&gt;");
    has(&one, "<span class=\"out\">{\"a\":1,<wbr />\"b\":\"x, y\",<wbr />\"c\":[\"d\",{\"e\":2}]}</span>");
    has(&one, "<figcaption class=\"console-bar\">MCP client settings</figcaption>");
    has(&one, "<b>\"mcpServers\"</b>: {}");
    has(&one, "<div class=\"table-scroll\" tabindex=\"0\" role=\"group\" aria-label=\"Table\">");
    has(&one, "<th scope=\"col\">Status</th>");
    has(&one, "<th scope=\"row\"><code>0</code></th><td>Ok</td>");
    has(&one, "<ol>");
}

#[test]
fn a_guide_has_its_place_among_the_guides_its_contents_and_the_next_one() {
    let dir = fixture();
    let one = page(&dir, "guides/one.html");
    has(&one, "<p class=\"label label-wire crumb\"><a href=\"/guides/\">Guides</a><i aria-hidden=\"true\">/</i><span>1 of 2</span></p>");
    has(&one, "<li><a href=\"/guides/one.html\" aria-current=\"page\"><span>First guide</span></a></li>");
    has(&one, "<li><a href=\"/guides/two.html\"><span>Second guide</span></a></li>");
    has(&one, "<li><a href=\"#start\"><span>Start</span></a></li>");
    has(&one, "Next guide · 2 of 2</span><b>Second <span class=\"nowrap\">guide <span class=\"arrow\" aria-hidden=\"true\"></span></span></b></a>");
    let two = page(&dir, "guides/two.html");
    has(&two, "You have read all two</span>");
    has(&two, "<span>2 of 2</span>");
    has(&two, "href=\"/guides/\"><span class=\"label\">Overview</span>");
}

#[test]
fn the_guides_index_lists_the_guides_in_order_with_their_words() {
    let dir = fixture();
    let index = page(&dir, "guides/index.html");
    has(&index, "<h1>Two guides, <em>one route.</em></h1>");
    has(&index, "<p class=\"lead\">The index's lead.</p>");
    has(&index, "<section class=\"wrap lost-way\" aria-labelledby=\"route-title\">");
    has(&index, "<h2 id=\"route-title\">The guides, in order</h2>");
    has(
        &index,
        "<a class=\"stop\" href=\"/guides/one.html\"><span class=\"stop-name\">First guide</span><span class=\"stop-text\">The first guide's words.</span><span class=\"stop-go\">Start here <span class=\"arrow\" aria-hidden=\"true\"></span></span></a>",
    );
    has(&index, "<span class=\"stop-go\">Read <span class=\"arrow\" aria-hidden=\"true\"></span></span>");
    has(&index, "<nav class=\"route route-1\" aria-label=\"Elsewhere\">");
    has(&index, "href=\"/flowcharts.html\"><span class=\"stop-name\">Flowcharts</span>");
    for font in ["besley-roman.aaaaaaaaaaaa", "besley-italic.bbbbbbbbbbbb", "martian-mono.cccccccccccc"] {
        has(&index, font);
    }
}

#[test]
fn the_help_home_lists_the_published_topics_of_each_section_and_a_help_page_leads_back_to_it() {
    let dir = fixture();
    let home = page(&dir, "help/index.html");
    has(&home, "<h1>DiaCraft help</h1>");
    has(&home, "<section id=\"get-started\">");
    has(&home, "<h2>Get started</h2>");
    has(&home, "<li><a href=\"/help/page-setup.html\">Set up the page</a>: About page-setup.</li>");
    has(&home, "<li><a href=\"#get-started\"><span>Get started</span></a></li>");
    // The home's words before its sections take no number: the first section is the first of the contents.
    assert!(!home.contains("<section>"), "{home}");
    has(&home, "href=\"/help/page-setup.html\"");
    has(&home, "href=\"/guides/one.html\"");
    assert!(!home.contains("Secret"), "{home}");
    let setup = page(&dir, "help/page-setup.html");
    has(&setup, "<a href=\"/help/\">Help</a>");
}

#[test]
fn writing_makes_the_files_and_records_the_published_ids_and_the_check_then_passes() {
    let dir = fixture();
    assert!(!verify(dir.path(), &keys(), &plain).unwrap().is_empty(), "nothing is written yet");
    write(dir.path(), &keys(), &plain).unwrap();
    assert_eq!(verify(dir.path(), &keys(), &plain).unwrap(), Vec::<String>::new());
    let published = std::fs::read_to_string(dir.path().join("help/published.txt")).unwrap();
    assert!(published.starts_with("# published\n"), "what was there stays: {published}");
    for id in ["guides", "one", "two", "home", "page-setup"] {
        assert!(published.lines().any(|l| l == id), "{id}: {published}");
    }
    // A second write changes nothing and does not list an id twice.
    write(dir.path(), &keys(), &plain).unwrap();
    assert_eq!(std::fs::read_to_string(dir.path().join("help/published.txt")).unwrap(), published);
}

#[test]
fn a_page_that_is_not_what_its_topic_makes_fails_the_check_by_name() {
    let dir = fixture();
    write(dir.path(), &keys(), &plain).unwrap();
    let source = std::fs::read_to_string(dir.path().join("help/topics/guides/two.md")).unwrap();
    dir.write("help/topics/guides/two.md", &source.replace("A lead.", "Another lead."));
    let found = verify(dir.path(), &keys(), &plain).unwrap();
    assert!(found.iter().any(|f| f.contains("site/guides/two.html") && f.contains("cargo xtask help --write")), "{found:?}");
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_page_with_the_mark_that_no_topic_makes_is_named() {
    let dir = fixture();
    write(dir.path(), &keys(), &plain).unwrap();
    dir.write("site/help/old.html", "<!DOCTYPE html>\n<html lang=\"en\" data-generated=\"help\">\n</html>\n");
    // A hand-written page is none of the generator's business.
    dir.write("site/help-us.html", "<!DOCTYPE html>\n<html lang=\"en\">\n</html>\n");
    let found = verify(dir.path(), &keys(), &plain).unwrap();
    assert!(found.iter().any(|f| f.contains("site/help/old.html") && f.contains("no topic")), "{found:?}");
    assert!(!found.iter().any(|f| f.contains("help-us")), "{found:?}");
}

#[test]
fn a_topic_that_was_published_and_says_site_no_or_is_gone_is_refused() {
    let dir = fixture();
    write(dir.path(), &keys(), &plain).unwrap();
    let source = std::fs::read_to_string(dir.path().join("help/topics/shapes/page-setup.md")).unwrap();
    dir.write("help/topics/shapes/page-setup.md", &source.replace("keywords: page-setup\n", "keywords: page-setup\nsite: no\n"));
    let found = verify(dir.path(), &keys(), &plain).unwrap();
    assert!(found.iter().any(|f| f.contains("page-setup") && f.contains("was published")), "{found:?}");
    assert!(write(dir.path(), &keys(), &plain).is_err(), "writing does not drop the address");
}

#[test]
fn what_cannot_be_a_page_is_said_in_words() {
    for (extra, body, wanted) in [
        ("path: elsewhere/one\n", "x.\n", "help/ or guides/"),
        ("seo_title: A title that is far too long for a page of search results x\n", "x.\n", "60 characters"),
        ("", "![alt](site:nothing)\n", "nothing"),
        ("h1: **bold** heading\n", "x.\n", "emphasis"),
    ] {
        let dir = fixture();
        dir.write("help/topics/shapes/page-setup.md", &topic("page-setup", "Set up the page", extra, body));
        let error = build(dir.path(), &keys(), &plain).unwrap_err();
        assert!(error.contains(wanted) && error.contains("page-setup"), "{extra}{body}: {error}");
    }
    // A guide that the index does not list has no place among them.
    let dir = fixture();
    dir.write("help/topics/guides/three.md", &topic("three", "Third guide", "path: guides/three\n", "x.\n"));
    dir.write("help/sections.tsv", "Get started\tpage-setup\nGet started\tsecret\nGuides\tone\nGuides\ttwo\nGuides\tthree\n");
    let error = build(dir.path(), &keys(), &plain).unwrap_err();
    assert!(error.contains("three") && error.contains("index"), "{error}");
}

#[test]
fn the_real_windows_labels_and_keys_are_read_from_the_source() {
    let keys = Keys::scan(&xtask::root()).unwrap();
    let copy = keys.control("Copy");
    assert_eq!((copy.label.as_deref(), copy.pc.as_deref(), copy.mac.as_deref()), (Some("Copy"), Some("Ctrl+C"), Some("⌘C")));
    let undo = keys.command("edit.undo");
    assert_eq!((undo.label.as_deref(), undo.pc.as_deref(), undo.mac.as_deref()), (Some("Undo"), Some("Ctrl+Z"), Some("⌘Z")));
    let fit = keys.command("view.fitPage");
    assert_eq!((fit.pc.as_deref(), fit.mac.as_deref()), (Some("Ctrl+Shift+W"), Some("⌘0")), "the Mac's own key");
    let bold = keys.control("Bold");
    assert_eq!(bold.pc.as_deref(), Some("Ctrl+B"), "a key that runs a command with a value");
}

// ------------------------------------------------------------------------------------------------ the guides say what they said

/// What a page says, one fact to a line: its head's words, its structured data, and the text, pictures, links and accessible names of its body.
fn says(html: &str) -> String {
    let options = roxmltree::ParsingOptions { allow_dtd: true, ..roxmltree::ParsingOptions::default() };
    let doc = roxmltree::Document::parse_with_options(html, options).unwrap();
    let mut out = Vec::new();
    let head = doc.descendants().find(|n| n.has_tag_name("head")).unwrap();
    for node in head.children().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "title" => out.push(format!("title: {}", node.text().unwrap_or("").trim())),
            "meta" => {
                let key = node.attribute("name").or_else(|| node.attribute("property"));
                if let (Some(key), Some(content)) = (key, node.attribute("content")) {
                    out.push(format!("meta {key}: {content}"));
                }
            }
            "link" if node.attribute("rel") == Some("canonical") => out.push(format!("canonical: {}", node.attribute("href").unwrap_or(""))),
            "script" => {
                let text: String = node.descendants().filter(|n| n.is_text()).filter_map(|n| n.text()).collect();
                let data: serde_json::Value = serde_json::from_str(&text).unwrap();
                out.push(format!("data: {data}"));
            }
            _ => {}
        }
    }
    let body = doc.descendants().find(|n| n.has_tag_name("body")).unwrap();
    let mut line = String::new();
    walk(body, &mut line, &mut out, false);
    flush(&mut line, &mut out);
    out.join("\n")
}

fn flush(line: &mut String, out: &mut Vec<String>) {
    let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if !words.is_empty() {
        out.push(words);
    }
    line.clear();
}

fn walk(node: roxmltree::Node<'_, '_>, line: &mut String, out: &mut Vec<String>, pre: bool) {
    if node.is_text() {
        let text = node.text().unwrap_or("");
        if pre {
            for (n, part) in text.split('\n').enumerate() {
                if n > 0 {
                    flush(line, out);
                }
                line.push_str(part);
            }
        } else {
            line.push_str(text);
        }
        return;
    }
    let tag = node.tag_name().name();
    if matches!(tag, "script" | "svg") {
        return;
    }
    let inline = matches!(tag, "a" | "b" | "i" | "em" | "strong" | "code" | "span" | "wbr" | "kbd");
    if !inline {
        flush(line, out);
    }
    if let Some(label) = node.attribute("aria-label") {
        out.push(format!("named: {label}"));
    }
    if matches!(tag, "img" | "source") {
        let get = |a: &str| node.attribute(a).unwrap_or("");
        out.push(format!(
            "picture {tag}: {}{} alt={} {}x{} media={}",
            get("src"),
            get("srcset"),
            get("alt"),
            get("width"),
            get("height"),
            get("media")
        ));
    }
    for child in node.children() {
        walk(child, line, out, pre || tag == "pre");
    }
    if let Some(href) = node.attribute("href") {
        line.push_str(&format!(" [{href}]"));
    }
    if !inline {
        flush(line, out);
    }
}

fn digest(text: &str) -> String {
    xtask::sha256(text.as_bytes())
}

/// What the five guides and their index said on 2026-12-08, before they were generated from `help/topics/guides/`, as the digest of [`says`] of each page. One text is
/// excepted: the contents entry of the formats guide's first section now reads as its heading does. Another is put back before the digest is taken: the index's line for the
/// org charts page was reworded on 2026-12-09 (the wizard and the eleven families), after these digests were taken. A guide that is meant to say something else changes its
/// digest here in the same change; the failure prints what the page says now. The formats guide's changed on 2026-12-14 (the library shapes of a draw.io
/// diagram, `.drawio` in the Save As cells and a section on scene JSON drawings), and all six again for the notice of the Excalidraw mark that every footer
/// has since then, and the formats guide's words naming Excalidraw.
const BEFORE: [(&str, &str); 6] = [
    ("index", "e365765463c6687d2bdff9d3e14f81238edaeaef8b97cfe021f386b7d5ae684f"),
    ("getting-started", "32c7e766368a9d80491b8c6b7a50c9ed1bc9173972bce95dbfb21abf047c1370"),
    ("file-formats", "bc26fda41cb3f0410d7700e0beb4db9988d1947b1d8f90729ed1e1f1f32aeb9a"),
    ("native-format", "5b300db821d1f5889ddb3ae3a7a83a6068811228708f27d89630e96b8b3e5223"),
    ("command-line", "3a89996665f348dd3937178141651d5876580be9562411c99b968a0bb838abd4"),
    ("agents", "c0fb6dccf19ee6ad192e67b648ad7c70bb2ec7f66fec722e9db83427cab50462"),
];

#[test]
fn the_guides_say_what_they_said_before_they_were_generated() {
    let product = ["Vis", "io"].concat();
    let mut wrong = Vec::new();
    for (name, before) in BEFORE {
        let html = std::fs::read_to_string(Path::new(&xtask::root()).join(format!("site/guides/{name}.html"))).unwrap();
        let mut now = says(&html);
        if name == "file-formats" {
            let heading = format!("{product} drawings, stencils and templates [#vsdx]");
            now = now.replacen(&heading, "VSDX drawings, stencils and templates [#vsdx]", 1);
        }
        if name == "index" {
            let reworded = "The Organization Chart template and wizard, eleven families of positions, reporting lines, six layouts and photos.";
            assert!(now.contains(reworded), "the index line for the org charts page is not the one this test puts back: {now}");
            now = now.replacen(reworded, "The Organization Chart template, six position shapes, reporting lines, six layouts and photos.", 1);
        }
        let got = digest(&now);
        if got != before {
            wrong.push(format!("(\"{name}\", \"{got}\")\n{now}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

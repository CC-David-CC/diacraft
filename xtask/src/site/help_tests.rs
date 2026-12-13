//! The site's checks over the pages `cargo xtask help --write` makes: the committed pages are what the help tree makes, and a tree with help topics beside the
//! guides makes pages that pass every check a page passes, with their structured data and their place in the sitemap.

use std::fs;
use std::path::Path;

use xtask::help::keys::Keys;
use xtask::help::site::{MARK, verify, write};

use super::app_tests::Dir;
use super::links::Origins;
use super::settings::{self, DateSource};
use super::{finisher, inspect, inventory, workspace_licences, workspace_version};

/// Copies the folder `from` to `to`.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Publishes the topic in `file` with a page description of 150 characters where it says `site: no`; a topic that is published already stays as it is.
fn publish(file: &Path) {
    let text = fs::read_to_string(file).unwrap();
    let description = format!("A page of the help for {} ", file.file_stem().unwrap().to_str().unwrap());
    let description = format!("{description}{}", "x".repeat(150 - description.len()));
    fs::write(file, text.replacen("site: no\n", &format!("description: {description}\n"), 1)).unwrap();
}

#[test]
fn the_committed_pages_are_what_the_help_tree_makes() {
    let root = xtask::root();
    let finish = finisher(&root).unwrap();
    let keys = Keys::scan(&root).unwrap();
    assert_eq!(verify(&root, &keys, &*finish).unwrap(), Vec::<String>::new());
}

#[test]
fn pages_made_from_help_topics_pass_the_checks_of_the_site_and_are_in_its_sitemap() {
    let real = xtask::root();
    let temp = Dir::new("help-pages");
    let root = temp.path();
    for folder in ["site", "help"] {
        copy(&real.join(folder), &root.join(folder));
    }
    for file in ["Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE"] {
        fs::copy(real.join(file), root.join(file)).unwrap();
    }
    publish(&root.join("help/topics/start/home.md"));
    publish(&root.join("help/topics/design/page-setup.md"));
    let finish = finisher(root).unwrap();
    let keys = Keys::scan(&real).unwrap();
    write(root, &keys, &*finish).unwrap();
    assert_eq!(verify(root, &keys, &*finish).unwrap(), Vec::<String>::new());

    let site = root.join("site");
    let mut configured = settings::load(&site, &workspace_version(root).unwrap()).unwrap();
    configured.licences = workspace_licences(root).unwrap();
    settings::apply_with(&site, &configured, true, &DateSource::Keep).unwrap();
    inspect(&site, &Origins::new(&configured.domain, &configured.app_url), inventory(&site).unwrap()).unwrap();
    settings::apply(&site, &configured, false).unwrap();

    let sitemap = fs::read_to_string(site.join("sitemap.xml")).unwrap();
    for address in ["https://diacraft.dev/help/</loc>", "https://diacraft.dev/help/page-setup</loc>", "https://diacraft.dev/guides/agents</loc>"] {
        assert!(sitemap.contains(address), "{address}: {sitemap}");
    }
    let topic = fs::read_to_string(site.join("help/page-setup.html")).unwrap();
    assert!(topic.contains(MARK) && topic.contains("\"@type\": \"TechArticle\"") && topic.contains("\"inLanguage\": \"en\""), "{topic}");
    assert!(topic.contains("<link rel=\"canonical\" href=\"https://diacraft.dev/help/page-setup\" />"), "{topic}");
    assert!(topic.contains("Page Setup"), "{topic}");
    let home = fs::read_to_string(site.join("help/index.html")).unwrap();
    assert!(home.contains("\"@type\": \"CollectionPage\"") && home.contains("href=\"/help/page-setup.html\""), "{home}");
}

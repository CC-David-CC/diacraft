//! `cargo xtask help`: the checks of the help tree (`help/`), and what is generated from it.
//!
//! * `cargo xtask help check` (a step of `cargo xtask ci`) holds every file of `help/` to the rules of the format, with the same parser the program reads the topics with
//!   (`diacraft-help`): [`check`]. It then holds the website's help pages and guides to the topics they are made from: [`site`], and the topic What's New to the
//!   changelog it is made from: [`whatsnew`].
//! * `cargo xtask help --write` writes what is generated from the help tree: the topic What's New, made from the site's changelog ([`whatsnew`]), and, after the check of
//!   the tree (so that nothing is generated from a tree that fails), the website's pages and `help/published.txt` ([`site`]).

pub mod check;
pub mod keys;
pub mod site;
mod site_html;
pub mod whatsnew;

use std::path::Path;

/// What `cargo xtask help` says when it is given nothing it knows.
const USAGE: &str = "usage: cargo xtask help check | cargo xtask help --write";

/// Runs `cargo xtask help <rest>` in the repository `root`. `finish` makes a page of the website as the site's own generator keeps it.
pub fn run(root: &Path, rest: &[&str], finish: &site::Finish<'_>) -> Result<(), String> {
    match rest {
        ["check"] => {
            check::run(root)?;
            let found = site::verify(root, &keys::Keys::scan(root)?, finish)?;
            if !found.is_empty() {
                return Err(format!("help: {} problem(s) with the website's help pages:\n  {}", found.len(), found.join("\n  ")));
            }
            println!("help: the website's help pages are what the topics make");
            Ok(())
        }
        ["--write"] => {
            let wrote = whatsnew::write(root)?;
            println!("help --write: {} {}", whatsnew::WHATS_NEW, if wrote { "written" } else { "is up to date" });
            check::run(root)?;
            site::write(root, &keys::Keys::scan(root)?, finish)
        }
        _ => Err(USAGE.into()),
    }
}

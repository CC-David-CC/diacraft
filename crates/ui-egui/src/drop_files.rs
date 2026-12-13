//! A file dropped on the window or the browser page (the owner's ruling of 2026-12-05), and the control channel's
//! `window.dropFiles`, which does what a drop does.
//!
//! **The bytes decide** (`diacraft_engine::drop_kind`): a file `file.open` opens as a drawing opens, with its unsaved-changes question; a picture `insert.picture` takes is placed on the page in view,
//! selected, one undo step, and asks nothing; any other file is refused in `file.open`'s words. A drop on the browser page puts the picture's middle at the point it was let go, held to the page; a drop
//! on the desktop gives the program no point, and the picture goes to the middle of the part of the page the window shows. Every picture of a drop of several files is placed, and a drawing among them
//! opens in its turn. A drop with no drawing open is an open, as before.

use std::path::{Path, PathBuf};

use diacraft_engine::{DropKind, EngineError, Result, drop_kind};
use egui::{Context, Pos2, Rect};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::canvas::view::View;
use crate::save::Then;

/// The most files one `window.dropFiles` takes, and one drop on the browser page.
pub const MAX_DROP_FILES: usize = 8;

/// Where a drop puts a picture on a page of `size` paper inches that the drawing area `area` shows as `view`: the point under `at` (the window's logical pixels), held to the page, or, with no point,
/// the middle of the part of the page shown. A number that is none gives the middle of the page.
pub fn drop_place(view: &View, area: Rect, size: (f64, f64), at: Option<Pos2>) -> (f64, f64) {
    let held = |v: f64, most: f64| if v.is_finite() { v.clamp(0.0, most.max(0.0)) } else { most / 2.0 };
    match at {
        Some(at) => {
            let p = view.to_page(area, at);
            (held(p.0, size.0), held(p.1, size.1))
        }
        None => {
            let ((x0, y0), (x1, y1)) = view.visible(area);
            // The middle of what is shown of the page along one side; of what is shown, held to the page, when none of the page is in sight along it.
            let middle = |low: f64, high: f64, most: f64| {
                let (a, b) = (low.max(0.0), high.min(most));
                held(if a <= b { f64::midpoint(a, b) } else { f64::midpoint(low, high) }, most)
            };
            (middle(x0, x1, size.0), middle(y0, y1, size.1))
        }
    }
}

/// What became of one dropped file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Dropped {
    /// A picture on a page, the shape selected.
    Placed { page: u32, id: u32 },
    /// A drawing that is opened or, for a person's drop with unsaved changes, asked about.
    Opened,
    /// Left, with the words of why.
    Refused(String),
}

impl DiacraftApp {
    /// The part of the page in view that the drawing area shows (lower left, then upper right, paper inches), for what places something there; `None` before it has been drawn.
    pub fn visible_page_part(&mut self) -> Option<((f64, f64), (f64, f64))> {
        let page = self.current_page()?;
        let cx = self.cx_of(page)?;
        let ((x0, y0), (x1, y1)) = cx.view.visible(cx.area);
        Some(((x0.max(0.0), y0.max(0.0)), (x1.min(cx.settings.size.0), y1.min(cx.settings.size.1))))
    }

    /// The place on the page in view a drop at `at` goes to; `None` before the drawing area has been drawn.
    fn drop_centre(&self, page: u32, at: Option<Pos2>) -> Option<(f64, f64)> {
        let cx = self.cx_of(page)?;
        Some(drop_place(&cx.view, cx.area, cx.settings.size, at))
    }

    /// Places the picture at `path` on the page in view, selected, as `insert.picture` places it.
    fn place_dropped(&mut self, path: &Path, at: Option<Pos2>) -> Result<(u32, u32)> {
        const ID: &str = "window.dropFiles";
        let page = self.current_page().ok_or_else(|| EngineError::BadParams { cmd: ID.to_owned(), msg: "no page is open".to_owned() })?;
        let centre = self.drop_centre(page, at);
        // The page is in view: the File view over it is put away.
        self.ui.backstage = None;
        let answer = self.insert_picture_at(path, centre)?;
        let id = answer.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or_default();
        Ok((page, id))
    }

    /// Takes one dropped file. With a `ctx` it is a person's drop, asked about unsaved changes before a drawing replaces theirs; without one it is a program's, which opens no dialog.
    pub(crate) fn drop_file(&mut self, ctx: Option<&Context>, path: &Path, at: Option<Pos2>) -> Dropped {
        let kind = if self.session().document().is_none() { Ok(DropKind::Open) } else { drop_kind(path) };
        match kind {
            Ok(DropKind::Picture) => match self.place_dropped(path, at) {
                Ok((page, id)) => Dropped::Placed { page, id },
                Err(e) => Dropped::Refused(e.to_string()),
            },
            // The open says what is wrong with a file that is none: a person's drop goes to it (with its question about unsaved changes), and a file that could not be looked at too.
            other => match (ctx, other) {
                (Some(ctx), _) => {
                    self.ask_then(ctx, Then::Open(path.to_path_buf()));
                    Dropped::Opened
                }
                // A program's drop opens no dialog.
                (None, Ok(_)) => match path.to_str() {
                    Some(path) => match self.execute("file.open", &json!({ "path": path })) {
                        Ok(_) => Dropped::Opened,
                        Err(e) => Dropped::Refused(e.to_string()),
                    },
                    None => Dropped::Refused("the name of the file is not text".to_owned()),
                },
                (None, Err(e)) => Dropped::Refused(e.to_string()),
            },
        }
    }

    /// A person's drop of one file: placed or opened, and a picture that was refused said in the status bar.
    pub(crate) fn drop_for_person(&mut self, ctx: &Context, path: &Path, at: Option<Pos2>) -> Dropped {
        let done = self.drop_file(Some(ctx), path, at);
        match &done {
            Dropped::Placed { .. } => self.say_picture_note(),
            Dropped::Refused(words) => self.set_notice(words),
            Dropped::Opened => {}
        }
        done
    }

    /// `window.dropFiles {paths, x?, y?}`: does what a drop of those files does, in their order, at the window point `x`, `y` or with none as the desktop's drop does → `{placed: [{path, page, id}],
    /// opened: [path], refused: [{path, says}]}`. At most [`MAX_DROP_FILES`] are taken; each path is read under the automation roots, as `file.open` reads it.
    pub(crate) fn command_drop_files(&mut self, p: &Map<String, Value>) -> Result<Value> {
        const ID: &str = "window.dropFiles";
        let bad = |msg: &str| EngineError::BadParams { cmd: ID.to_owned(), msg: msg.to_owned() };
        let Some(Value::Array(paths)) = p.get("paths") else { return Err(bad("`paths` must be an array of files")) };
        let number = |key: &str| match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(v) => v.as_f64().filter(|n| n.is_finite()).map(Some).ok_or_else(|| bad("`x` and `y` must be numbers")),
        };
        let at = match (number("x")?, number("y")?) {
            (Some(x), Some(y)) => Some(Pos2::new(x as f32, y as f32)),
            (None, None) => None,
            _ => return Err(bad("`x` and `y` go together: give both or neither")),
        };
        let mut files: Vec<PathBuf> = Vec::with_capacity(paths.len().min(MAX_DROP_FILES));
        for path in paths {
            let Some(path) = path.as_str().filter(|p| !p.is_empty()) else { return Err(bad("every entry of `paths` must name a file")) };
            files.push(PathBuf::from(path));
        }
        if files.is_empty() {
            return Err(bad("`paths` must name a file at least"));
        }
        let (mut placed, mut opened, mut refused) = (Vec::new(), Vec::new(), Vec::new());
        for (n, path) in files.iter().enumerate() {
            let name = path.to_string_lossy().into_owned();
            if n >= MAX_DROP_FILES {
                refused.push(json!({ "path": name, "says": format!("at most {MAX_DROP_FILES} files are taken at once") }));
                continue;
            }
            match self.drop_file(None, path, at) {
                // What a picture says of itself (a placeholder) is said by the window once the command has ended, which would take a notice made inside it away (`app.rs`).
                Dropped::Placed { page, id } => {
                    placed.push(json!({ "path": name, "page": page, "id": id }));
                }
                Dropped::Opened => opened.push(json!(name)),
                Dropped::Refused(says) => refused.push(json!({ "path": name, "says": says })),
            }
        }
        Ok(json!({ "placed": placed, "opened": opened, "refused": refused }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Rect, pos2, vec2};

    fn near(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
    }

    /// A drop at a window point goes to the page point under it, held to the page; with none, to the middle of what the window shows of the page.
    #[test]
    fn a_drop_goes_under_the_pointer_or_to_the_middle_of_what_is_shown_held_to_the_page() {
        let page = (11.0, 8.5);
        // 96 points to the inch at 100%: the area's middle shows the page point (2, 3).
        let area = Rect::from_min_size(pos2(100.0, 50.0), vec2(960.0, 960.0));
        let view = View { zoom: 1.0, center: (2.0, 3.0), fitted: false, top: 10.0 };
        let middle = area.center();
        assert!(near(drop_place(&view, area, page, Some(middle)), (2.0, 3.0)));
        assert!(near(drop_place(&view, area, page, Some(pos2(middle.x + 96.0, middle.y - 192.0))), (3.0, 5.0)), "right and up");
        assert!(near(drop_place(&view, area, page, Some(pos2(-10_000.0, 10_000.0))), (0.0, 0.0)), "held to the page");
        // The area shows x from -3 to 7 and y from -2 to 8: of the page, x from 0 to 7 and y from 0 to 8.
        assert!(near(drop_place(&view, area, page, None), (3.5, 4.0)));
        // A view that shows none of the page along a side goes to the nearest edge.
        let away = View { center: (40.0, 3.0), ..view };
        assert!(near(drop_place(&away, area, page, None), (11.0, 4.0)));
        let hostile = View { center: (f64::NAN, 3.0), ..view };
        assert!(near(drop_place(&hostile, area, page, None), (5.5, 4.0)));
    }
}

#[cfg(kani)]
mod kani_k23;

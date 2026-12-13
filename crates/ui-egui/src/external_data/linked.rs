//! Show Linked Row: from a shape to the row of a data set it is linked to. The window shows, that data set's tab comes to the front, and the row is
//! selected alone and brought into view.
//!
//! **A shape linked to rows of several data sets** has them listed by its menu (`ribbon/linked_rows.rs`), in the order of the tabs, and the one chosen is gone to (census,
//! 2026-12-13). The command names the data set with `set`, and without it takes the first of them, which is ours.

use super::tabs_of;
use crate::app::DiacraftApp;

/// A row a shape is linked to: the data set, its name and the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkedRow {
    pub set: u32,
    pub name: String,
    pub row: u32,
}

impl DiacraftApp {
    /// The rows the shape `shape` of page `page` is linked to (with none, the one shape selected, and the page on view), one a data set at most, in the order of the tabs; or why there
    /// are none. A data set with no tab is not looked at.
    pub(crate) fn linked_rows_of(&self, shape: Option<u32>, page: Option<u32>) -> Result<Vec<LinkedRow>, String> {
        let doc = self.session().document().ok_or_else(|| "no document open".to_owned())?;
        let shape = match shape {
            Some(shape) => shape,
            None => match self.ui.edit.selection() {
                [one] => *one,
                [] => return Err("nothing is selected".to_owned()),
                _ => return Err("more than one shape is selected".to_owned()),
            },
        };
        let page = page
            .or_else(|| self.ui.page.filter(|p| doc.page(*p).is_some()))
            .or_else(|| doc.first_foreground_page().map(|p| p.id))
            .ok_or_else(|| "the drawing has no page".to_owned())?;
        let found: Vec<LinkedRow> = tabs_of(doc)
            .0
            .iter()
            .filter_map(|set| set.row_of_shape(page, shape).map(|row| LinkedRow { set: set.id(), name: set.name().to_owned(), row }))
            .collect();
        if found.is_empty() { Err("the shape is not linked to a row of a data set".to_owned()) } else { Ok(found) }
    }

    /// `window.showLinkedRow {id?, page?, set?}`: goes to the row of the data set `set`, or of the first the shape is linked to.
    pub(crate) fn show_linked_row(&mut self, shape: Option<u32>, page: Option<u32>, set: Option<u32>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.showLinkedRow";
        let off = |reason: String| diacraft_engine::EngineError::Disabled { cmd: ID.to_owned(), reason };
        let found = self.linked_rows_of(shape, page).map_err(off)?;
        let to = found.into_iter().find(|linked| set.is_none_or(|set| linked.set == set)).ok_or_else(|| {
            let which = set.map_or_else(|| "a data set".to_owned(), |set| format!("data set {set}"));
            off(format!("the shape is not linked to a row of {which}"))
        })?;
        self.external_data_bring(to.set)?;
        self.ui.external_data.grid.go_to(to.set, to.row);
        Ok(())
    }
}

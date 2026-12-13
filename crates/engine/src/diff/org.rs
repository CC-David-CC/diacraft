//! The organization chart's compare (`Org Chart > Organization Data > Compare`): only the **positions** of an org chart are compared, with the kinds `position_added`,
//! `position_removed`, `name` (a position's shown name), `title`, `data` (another Shape Data row), `reports_to` (the manager the position is connected to) and `position_type` (its
//! kind: Manager, Vacancy, ...). The connectors between positions are no items; a manager that changed is the report's.
//!
//! Positions are paired as shapes are: by `ID`, then by `UniqueID`.

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, SheetRef};
use diacraft_units::Unit;

use super::sheets::{Mode, SheetCtx, gather};
use super::show::{VALUE_CHARS, label, plain, sentence};
use super::walk::{Node, PageCx};
use super::{Item, Kind, MarkStyle, OtherAt, PageRef, Walk};
use crate::check::meter::Stop;
use crate::draw::relayout::org::{self, Chart};

/// The text of the Shape Data row `row` of a position, of its own or through its master.
fn data_of(doc: &Document, chart: &Chart, id: u32, row: &str) -> Option<String> {
    let at = chart.position(id)?.at.clone();
    let found = diacraft_doc::Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &diacraft_doc::CellAddr::in_row("Property", None, diacraft_doc::RowKey::name(row), "Value"))?;
    let text = found.value.cell?.value.as_ref()?.text().to_owned();
    (!text.is_empty()).then_some(text)
}

impl<'d> Walk<'d> {
    /// The positions of two drawings compared: the pages in this drawing's order, then the pages only the other holds.
    pub(crate) fn run_org(&self) -> Result<(), Stop> {
        let (old, new) = (self.old.doc, self.new.doc);
        self.step(old.pages.len().saturating_add(new.pages.len()))?;
        let (old_to_new, new_to_old) = self.pair_pages();
        let (this_pages, other_pages) = if self.req.this_is_newer { (&new.pages, &old.pages) } else { (&old.pages, &new.pages) };
        let (this_map, other_map) = if self.req.this_is_newer { (&new_to_old, &old_to_new) } else { (&old_to_new, &new_to_old) };
        let wanted: Option<HashSet<u32>> = self.req.pages.as_ref().map(|pages| pages.iter().copied().collect());
        let asked = |id: u32| wanted.as_ref().is_none_or(|set| set.contains(&id));
        for (at, page) in this_pages.iter().enumerate() {
            if !asked(page.id) {
                continue;
            }
            match this_map.get(at).copied().flatten() {
                Some(partner) => {
                    let (oi, ni) = if self.req.this_is_newer { (partner, at) } else { (at, partner) };
                    self.org_page(oi, ni)?;
                }
                None => self.org_lone_page(page, true)?,
            }
        }
        if self.req.pages.is_none() {
            for (at, page) in other_pages.iter().enumerate() {
                if other_map.get(at).copied().flatten().is_none() {
                    self.org_lone_page(page, false)?;
                }
            }
        }
        Ok(())
    }

    /// The chart of a page of a drawing, or none (and a note) for a page whose chart cannot be read.
    fn chart_of(&self, doc: &Document, page: u32) -> Chart {
        match org::chart(doc, page) {
            Ok(chart) => chart,
            Err(_) => {
                self.note("A page was too large to read as an organization chart and was left out.");
                Chart::default()
            }
        }
    }

    /// A page only one drawing holds: each of its positions is added or removed.
    fn org_lone_page(&self, page: &diacraft_doc::Page, in_this: bool) -> Result<(), Stop> {
        let doc = if in_this == self.req.this_is_newer { self.new.doc } else { self.old.doc };
        let chart = self.chart_of(doc, page.id);
        self.step(chart.positions.len())?;
        let is_new = in_this == self.req.this_is_newer;
        let kind = if is_new { Kind::PositionAdded } else { Kind::PositionRemoved };
        let page_ref = PageRef { id: page.id, name: page.name.to_string() };
        for position in &chart.positions {
            let Some(shape) = doc.find_shape(Owner::Page(page.id), position.id).and_then(|at| doc.shape(&at)) else { continue };
            self.emit(kind, || Item {
                kind,
                words: sentence(&label(shape), kind.words(), None, None, None),
                page: Some(page_ref.clone()),
                shape: Some(Walk::facts(shape)),
                other: (!in_this).then_some(OtherAt { page: page.id, shape: Some(position.id) }),
                item: None,
                was: None,
                now: None,
                mark: None,
            });
        }
        Ok(())
    }

    /// The positions of a page both drawings hold.
    fn org_page(&self, oi: usize, ni: usize) -> Result<(), Stop> {
        let (old_doc, new_doc) = (self.old.doc, self.new.doc);
        let (Some(op), Some(np)) = (old_doc.pages.get(oi), new_doc.pages.get(ni)) else { return Ok(()) };
        let (old_chart, new_chart) = (self.chart_of(old_doc, op.id), self.chart_of(new_doc, np.id));
        if old_chart.positions.is_empty() && new_chart.positions.is_empty() {
            return Ok(());
        }
        let this = if self.req.this_is_newer { np } else { op };
        let other = if self.req.this_is_newer { op } else { np };
        let mut cx = self.page_cx(
            Some(PageRef { id: this.id, name: this.name.to_string() }),
            Some(PageRef { id: other.id, name: other.name.to_string() }),
            Unit::Inch,
            (Owner::Page(op.id), Owner::Page(np.id)),
            (op.id, np.id),
        );
        // The top level of the page: positions are shapes at the top of a page.
        let nodes = self.pair_list(&mut cx, &op.shapes, &np.shapes, 0)?;
        for node in &nodes {
            self.step(1)?;
            match (node.old, node.new) {
                (Some((oi, so)), Some((ni, sn))) => {
                    let (a, b) = (old_chart.position(so.id), new_chart.position(sn.id));
                    match (a, b) {
                        (Some(_), Some(_)) => self.org_pair(&cx, node, &old_chart, &new_chart)?,
                        (Some(_), None) => self.org_lone(&cx, so, self.req.this_is_newer, oi),
                        (None, Some(_)) => self.org_lone(&cx, sn, !self.req.this_is_newer, ni),
                        (None, None) => {}
                    }
                }
                (None, Some((ni, sn))) if new_chart.position(sn.id).is_some() => self.org_lone(&cx, sn, !self.req.this_is_newer, ni),
                (Some((oi, so)), None) if old_chart.position(so.id).is_some() => self.org_lone(&cx, so, self.req.this_is_newer, oi),
                _ => {}
            }
        }
        Ok(())
    }

    /// A position only one drawing holds, or that one drawing's shape is and the other's is not. `in_other`: it is the other drawing's.
    fn org_lone(&self, cx: &PageCx<'d>, shape: &diacraft_doc::Shape, in_other: bool, index: usize) {
        let is_new = in_other != self.req.this_is_newer;
        let kind = if is_new { Kind::PositionAdded } else { Kind::PositionRemoved };
        self.emit(kind, || {
            let page = if in_other { cx.other_page.clone() } else { cx.page.clone() };
            let other_page = cx.other_page.as_ref().map(|p| p.id).unwrap_or(0);
            Item {
                kind,
                words: sentence(&label(shape), kind.words(), None, None, None),
                page,
                shape: Some(Walk::facts(shape)),
                other: in_other.then_some(OtherAt { page: other_page, shape: Some(shape.id) }),
                item: None,
                was: None,
                now: None,
                mark: self.mark(
                    cx,
                    is_new,
                    &[u32::try_from(index).unwrap_or(u32::MAX)],
                    if in_other { MarkStyle::OnlyThere } else { MarkStyle::OnlyHere },
                ),
            }
        });
    }

    /// An item of a paired position.
    fn org_item(&self, cx: &PageCx<'d>, this: &diacraft_doc::Shape, kind: Kind, item: &str, was: Option<String>, now: Option<String>) {
        self.emit(kind, || Item {
            kind,
            words: sentence(&label(this), kind.words(), Some(item), was.as_deref(), now.as_deref()),
            page: cx.page.clone(),
            shape: Some(Walk::facts(this)),
            other: None,
            item: Some(item.to_owned()),
            was,
            now,
            mark: self.mark(cx, self.req.this_is_newer, &cx.here.borrow(), MarkStyle::Changed),
        });
    }

    /// Two positions that stand for one: its name, title, other data, manager and kind.
    fn org_pair(&self, cx: &PageCx<'d>, node: &Node<'d>, old_chart: &Chart, new_chart: &Chart) -> Result<(), Stop> {
        let (Some((oi, so)), Some((ni, sn))) = (node.old, node.new) else { return Ok(()) };
        let this: &diacraft_doc::Shape = if self.req.this_is_newer { sn } else { so };
        *cx.here.borrow_mut() = vec![u32::try_from(if self.req.this_is_newer { ni } else { oi }).unwrap_or(u32::MAX)];
        let text = |t: Option<String>| t.map(|t| plain(&t, VALUE_CHARS));
        for (kind, row, item) in [(Kind::Name, "Name", "Name"), (Kind::Title, "Title", "Title")] {
            let (was, now) = (text(data_of(self.old.doc, old_chart, so.id, row)), text(data_of(self.new.doc, new_chart, sn.id, row)));
            if was != now {
                self.org_item(cx, this, kind, item, was, now);
            }
        }
        // The other Shape Data rows, one item each, as for any shape.
        let (Some(pa), Some(pb)) = (old_chart.position(so.id), new_chart.position(sn.id)) else { return Ok(()) };
        let sheets = (SheetRef::Shape(pa.at.clone()), SheetRef::Shape(pb.at.clone()));
        let ctx = SheetCtx { mode: Mode::Shape, unit: Unit::Inch, layers: None };
        let changes = self.sheet_changes(&ctx, &sheets, &so.sheet, &sn.sheet)?;
        for (item, was, now) in gather(&changes, Kind::Data) {
            if item == "Prop.Name" || item == "Prop.Title" || item.starts_with("Prop.Name.") || item.starts_with("Prop.Title.") {
                continue;
            }
            self.org_item(cx, this, Kind::Data, &item, was, now);
        }
        // The manager: told by the manager's name, else the manager's label.
        let manager = |doc: &Document,
                       chart: &Chart,
                       id: u32,
                       shapes: &std::collections::HashMap<u32, &'d std::sync::Arc<diacraft_doc::Shape>>|
         -> Option<(u32, String)> {
            let boss = chart.manager_and_reports(id).0?;
            let name = data_of(doc, chart, boss, "Name").or_else(|| shapes.get(&boss).map(|s| label(s))).unwrap_or_else(|| format!("Shape {boss}"));
            Some((boss, plain(&name, VALUE_CHARS)))
        };
        let (was_boss, now_boss) = (manager(self.old.doc, old_chart, so.id, &cx.old_by_id), manager(self.new.doc, new_chart, sn.id, &cx.new_by_id));
        // A manager is the same when the two drawings' managers are a pair of positions.
        let same_boss = match (&was_boss, &now_boss) {
            (None, None) => true,
            (Some((a, _)), Some((b, _))) => cx.ids.get(a) == Some(b),
            _ => false,
        };
        if !same_boss {
            self.org_item(cx, this, Kind::ReportsTo, "Manager", was_boss.map(|b| b.1), now_boss.map(|b| b.1));
        }
        let (was_kind, now_kind) = (Some(pa.kind.clone()), Some(pb.kind.clone()));
        if was_kind != now_kind {
            self.org_item(cx, this, Kind::PositionType, "Position type", was_kind, now_kind);
        }
        Ok(())
    }
}

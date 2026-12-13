//! DiaCraft's own data in the document: the `Data` element of the DiaCraft solution part.
//!
//! Puts DiaCraft-only data in a solution part named `DiaCraft`, whose payload is one `Data` element in
//! [`DIACRAFT_URN`] with a `version` attribute in that namespace; R28 says it holds only what has no place in the ShapeSheet, that an unknown version
//! or an unknown child is kept and not interpreted, and that a file with no such data gets no part. [`Document::diacraft`] is that element as read
//! (the reader of a file fills it; the writer writes it), and these are the ways to read and change one child of it: the engine keeps the Snap & Glue
//! options that no specification gives a bit for in a child called `snap` (the file's own `SnapSettings`, `GlueSettings` and
//! `SnapExtensions` carry no bit DiaCraft made up).

use std::sync::Arc;

use crate::document::Document;
use crate::raw::{RawAttrs, RawElement, RawNode};

/// The namespace of the payload of the DiaCraft part, and of DiaCraft's own markup in every format: the one that is read and written.
/// It must not vary once a release has written it. (APPID: it is based on the domain `diacraft.app`, as the application's id `app.diacraft` is.)
pub const DIACRAFT_URN: &str = "urn:app.diacraft:extension";

/// A child of the DiaCraft data as [`Document::set_diacraft_child_with`] takes it: its attributes, and the nodes it holds.
pub type DataChild<'a> = (&'a [(&'a str, &'a str)], Vec<RawNode>);

/// The `version` this build reads and writes. Data of another version is kept as it is and not interpreted.
pub const DIACRAFT_VERSION: &str = "1";

/// The prefix a `Data` element made here binds to [`DIACRAFT_URN`].
const PREFIX: &str = "dc";

/// The child of the data that holds the Page Breaks box (View, Show, Page Breaks) where the drawing's window does not: its attribute `on` is `1` for a box
/// turned on. Puts the box in the drawing window's `ShowPageBreaks` where a drawing has a VSDX place for it ([`crate::WindowFlags::page_breaks`]),
/// and reads the window first.
pub const PAGE_BREAKS_CHILD: &str = "page_breaks";

/// An element or attribute name without its prefix.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

/// The prefix of a name, if it has one.
fn prefix(name: &str) -> Option<&str> {
    name.split_once(':').map(|(prefix, _)| prefix)
}

/// The `version` the data states: the attribute called `version` in the prefix of the element's own name.
fn version(data: &RawElement) -> Option<&str> {
    let want = prefix(&data.name);
    data.attrs.iter().find(|(name, _)| local(name) == "version" && prefix(name) == want).map(|(_, value)| value)
}

impl Document {
    /// What the data says of the Page Breaks box ([`PAGE_BREAKS_CHILD`]): `Some(true)` for `on` `1` or `true`, `Some(false)` for `0` or `false` (blanks round them aside),
    /// `None` when it holds no such child or another value.
    pub fn page_breaks_in_data(&self) -> Option<bool> {
        crate::window_flags::value_of(self.diacraft_child(PAGE_BREAKS_CHILD)?.attrs.get("on")?)
    }

    /// The child of the DiaCraft data called `local` (by its name without the prefix), if the document has the data, the data is of the version this
    /// build reads, and the child is there. Data of another version reads as holding nothing: it is not interpreted.
    pub fn diacraft_child(&self, local_name: &str) -> Option<&RawElement> {
        let data = self.diacraft.as_deref()?;
        if version(data) != Some(DIACRAFT_VERSION) {
            return None;
        }
        data.children.iter().find_map(|c| match c {
            RawNode::Element(el) if local(&el.name) == local_name => Some(el),
            _ => None,
        })
    }

    /// Makes the child of the DiaCraft data called `local` hold exactly these attributes (`None` takes it out). The data element is made when there is
    /// none and a child is to be set; a child is replaced where it is, and a new one goes last, in the prefix of the data element. Nothing else in the
    /// element changes, and a call that changes nothing leaves the element as it was. Taking out the last child takes the element out too: data with nothing
    /// in it is none.
    ///
    /// → `false` when the data is of a version this build does not read: it is kept as it is and nothing is changed.
    pub fn set_diacraft_child(&mut self, local_name: &str, attrs: Option<&[(&str, &str)]>) -> bool {
        self.set_diacraft_child_with(local_name, attrs.map(|attrs| (attrs, Vec::new())))
    }

    /// [`Document::set_diacraft_child`] for a child that holds elements too: `children` are put in it as they are given, **each element in them, to any depth, named
    /// in the prefix of the data element** (the caller names them without one: `Cell`, `Row`), so that they are in DiaCraft's namespace whatever prefix a file gave
    /// the data. `None` takes the child out. → `false` when the data is of a version this build does not read (nothing is changed).
    pub fn set_diacraft_child_with(&mut self, local_name: &str, child: Option<DataChild<'_>>) -> bool {
        let prefix_of_data = match self.diacraft.as_deref() {
            Some(data) => prefix(&data.name).map(str::to_owned),
            None => Some(PREFIX.to_owned()),
        };
        let child = child.map(|(attrs, mut children)| {
            if let Some(p) = &prefix_of_data {
                prefixed(&mut children, p);
            }
            (attrs, children)
        });
        let Some(current) = self.diacraft.as_deref() else {
            let Some((attrs, children)) = child else { return true };
            let mut element = made(&format!("{PREFIX}:{local_name}"), attrs);
            element.children = children;
            let data = RawElement {
                name: Arc::from(format!("{PREFIX}:Data")),
                attrs: RawAttrs::from_pairs([
                    (format!("xmlns:{PREFIX}"), DIACRAFT_URN.to_owned()),
                    (format!("{PREFIX}:version"), DIACRAFT_VERSION.to_owned()),
                ]),
                children: vec![RawNode::Element(element)],
            };
            self.diacraft = Some(Arc::new(data));
            return true;
        };
        if version(current) != Some(DIACRAFT_VERSION) {
            return false;
        }
        let at = current.children.iter().position(|c| matches!(c, RawNode::Element(el) if local(&el.name) == local_name));
        let mut next = current.clone();
        let mut emptied = false;
        match (at, child) {
            (Some(at), Some((attrs, children))) => {
                if let Some(RawNode::Element(el)) = next.children.get_mut(at) {
                    *el = made(&el.name, attrs);
                    el.children = children;
                }
            }
            (Some(at), None) => {
                next.children.remove(at);
                // Data with nothing left in it is no data: a file with none gets no part. Blanks between children are nothing.
                emptied = next.children.iter().all(|c| matches!(c, RawNode::Text(t) if t.trim().is_empty()));
            }
            (None, Some((attrs, children))) => {
                let name = match prefix(&next.name) {
                    Some(p) => format!("{p}:{local_name}"),
                    None => local_name.to_owned(),
                };
                let mut element = made(&name, attrs);
                element.children = children;
                next.children.push(RawNode::Element(element));
            }
            (None, None) => {}
        }
        if emptied {
            self.diacraft = None;
        } else if &next != current {
            self.diacraft = Some(Arc::new(next));
        }
        true
    }
}

/// Names each element of `nodes`, to any depth, in `prefix` where it has no prefix of its own. A walk with no recursion, one step for each element.
fn prefixed(nodes: &mut [RawNode], prefix_given: &str) {
    let mut open: Vec<&mut RawElement> = nodes
        .iter_mut()
        .filter_map(|node| match node {
            RawNode::Element(el) => Some(el),
            _ => None,
        })
        .collect();
    while let Some(el) = open.pop() {
        if prefix(&el.name).is_none() {
            el.name = Arc::from(format!("{prefix_given}:{}", el.name));
        }
        for child in el.children.iter_mut() {
            if let RawNode::Element(inner) = child {
                open.push(inner);
            }
        }
    }
}

/// An element called `name` with these attributes and nothing in it.
fn made(name: &str, attrs: &[(&str, &str)]) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() }
}

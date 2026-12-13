//! The shape data sets of a VSDX package.
//! `write/shape_data_sets.rs` writes them.
//!
//! A drawing keeps its sets in a **solution part**: the `Solution` named `CustomPropertySets` in the solutions index, whose part is a `SolutionXML` of that name holding one element,
//! `Custom_Property_Sets`. The element is the model's ([`diacraft_doc::ShapeDataSets`], which reads and writes it and keeps what it has no field for).
//!
//! * A part that holds **nothing but that element** is the model's: it is not held as a part, and a save writes it from the model (and the solutions index with it, when the index holds
//!   nothing but the rows the model writes).
//! * A part that holds anything else beside the element is read **and** held as the bytes it is: a save that changes no set keeps those bytes, and one that does replaces the element where it is.
//! * A part the model cannot hold (not XML, another root or name, no element, past a cap or a size, or one that the model would not write back as it read it) is held as bytes and said
//!   (`shape_data_sets_unreadable`), and a save never writes over it.
//!
//! The part is hostile input: its size is capped before it is parsed ([`crate::Limits::max_solution_part_bytes`]), its tree and the model's copy of it are charged to the read's memory before
//! they are made, and the model's own caps hold ([`diacraft_doc::ShapeDataSets::from_element`]).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, RawElement, SHAPE_DATA_SETS_ELEMENT, ShapeDataSets};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::price::{self, kept_bytes};

use crate::error::VsdxError;
use crate::ns::{Scope, ScopeExt};
use crate::passthrough::{element_cost, is_blank, raw_element, to_tree};
use crate::reader::Reader;

/// The name of the solution that holds the sets: the `Name` of its row in the solutions index and of the root of its part.
pub(crate) const SOLUTION_NAME: &str = "CustomPropertySets";

/// The root of a solution part.
const SOLUTION_XML: &str = "SolutionXML";

/// A name without its prefix.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Where the element of the sets is among the children of `root`, the root of a solution part: `None` for a root that is not a `SolutionXML` named `CustomPropertySets` or holds no element
/// `Custom_Property_Sets`.
pub(crate) fn element_at(root: &El) -> Option<usize> {
    if !root.is(SOLUTION_XML) || root.attr("Name") != Some(SOLUTION_NAME) {
        return None;
    }
    root.children.iter().position(|n| matches!(n, Node::El(e) if local(&e.name) == SHAPE_DATA_SETS_ELEMENT))
}

/// The sets the element `el` holds, **when the model can write them back as it read them**: what it writes, read again, is the same sets.
///
/// # Errors
/// In words: the first cap passed, or an element the model would give back otherwise.
pub(crate) fn sets_of(el: &El) -> Result<ShapeDataSets, String> {
    let sets = ShapeDataSets::from_element(&raw_element(el)).map_err(|e| e.to_string())?;
    if ShapeDataSets::from_element(&sets.to_element()).as_ref() != Ok(&sets) {
        return Err("it repeats a list, and would not be written back as it is".to_owned());
    }
    Ok(sets)
}

/// The root of a part that holds nothing but `element`, the element of the sets: `SolutionXML Name="CustomPropertySets"` in no namespace.
pub(crate) fn part_root(element: &RawElement) -> El {
    El { name: SOLUTION_XML.to_owned(), attrs: vec![("Name".to_owned(), SOLUTION_NAME.to_owned())], children: vec![Node::El(to_tree(element))] }
}

/// The first element child of `el` with the local name `name`.
fn child<'a>(el: &'a El, name: &str) -> Option<&'a El> {
    el.elements().find(|e| local(&e.name) == name)
}

/// The element a save writes in place of `old`, the file's, which reads as `held`, for a drawing whose sets are `new`: what the model writes, **but every set, the change log and the
/// attributes that did not change are the file's own**, so that a save changes only what was edited.
pub(crate) fn changed_element(old: &El, held: &ShapeDataSets, new: &ShapeDataSets) -> El {
    let mut out = to_tree(&new.to_element());
    out.name.clone_from(&old.name);
    if held.version == new.version && held.kept.raw == new.kept.raw {
        out.attrs.clone_from(&old.attrs);
    }
    let mut defns_done = false;
    let mut log_done = false;
    for node in &mut out.children {
        let Node::El(made) = node else { continue };
        // The first of each is the model's: a later one is an element it kept as it was.
        if !defns_done && local(&made.name) == "Set_Defns" {
            defns_done = true;
            if let Some(was) = child(old, "Set_Defns") {
                keep_sets(made, was, held, new);
            }
        } else if !log_done && local(&made.name) == "Change_Log" {
            log_done = true;
            if held.log == new.log
                && let Some(was) = child(old, "Change_Log")
            {
                made.clone_from(was);
            }
        }
    }
    out
}

/// Puts the file's own element in `made`, the `Set_Defns` the model wrote, in place of each set that did not change: found by its name, in one pass of each list.
fn keep_sets(made: &mut El, was: &El, held: &ShapeDataSets, new: &ShapeDataSets) {
    made.name.clone_from(&was.name);
    if held.defns_kept.raw == new.defns_kept.raw {
        made.attrs.clone_from(&was.attrs);
    }
    // The file's `Set` elements are the sets the model read, in order.
    let theirs: Vec<&El> = was.elements().filter(|e| local(&e.name) == "Set").collect();
    let mut at_name: HashMap<&str, usize> = HashMap::with_capacity(held.sets.len());
    for (at, set) in held.sets.iter().enumerate() {
        at_name.entry(&set.name).or_insert(at);
    }
    // So are the `Set` elements the model wrote, of the new sets.
    let mut wanted = new.sets.iter();
    for node in &mut made.children {
        let Node::El(set) = node else { continue };
        if local(&set.name) != "Set" {
            continue;
        }
        let Some(model) = wanted.next() else { break };
        if let Some(&at) = at_name.get(&*model.name)
            && held.sets.get(at) == Some(model)
            && let Some(file) = theirs.get(at)
        {
            set.clone_from(file);
        }
    }
}

/// Whether the part is nothing but its root and the one element: no other element, comment, instruction or text, and no attribute but the name and the declarations a part has. The
/// model writes such a part whole.
fn is_the_models(root: &El) -> bool {
    root.attrs.iter().all(|(k, v)| (k == "Name" && v == SOLUTION_NAME) || crate::unheld::is_standard_declaration(k, v))
        && root.elements().count() == 1
        && root.children.iter().all(|n| matches!(n, Node::El(_)) || matches!(n, Node::Text(t) | Node::CData(t) if is_blank(t)))
}

/// Whether the solutions index `root` holds nothing but `rows`, each a `Solution` of its name and its one relationship, and its relationships are as many: the model writes the index then, and it is
/// not held as a part.
pub(crate) fn index_is_the_models(root: &El, rows: &[&El], relationships: usize) -> bool {
    let plain_row = |row: &El| {
        row.attrs.len() == 1
            && row.children.iter().all(|n| match n {
                Node::El(e) => e.is("Rel"),
                Node::Text(t) | Node::CData(t) => is_blank(t),
                _ => false,
            })
    };
    relationships == rows.len()
        && root.elements().count() == rows.len()
        && root.elements().all(|e| rows.iter().any(|row| std::ptr::eq(*row, e)) && plain_row(e))
        && root.attrs.iter().all(|(k, v)| crate::unheld::is_standard_declaration(k, v))
        && root.children.iter().all(|n| matches!(n, Node::El(_)) || matches!(n, Node::Text(t) | Node::CData(t) if is_blank(t)))
}

/// The row of the solutions index whose part the model writes: what [`Reader::read_shape_data_sets`] says of it, for the index to be judged by.
#[derive(Clone, Copy)]
pub(crate) struct ModelRow<'i> {
    pub row: &'i El,
    /// How many relationships the index has.
    pub relationships: usize,
}

impl Reader<'_> {
    /// The shape data sets of the drawing, from the solution the index `root` (the part `index`) names `CustomPropertySets`, into [`Document::shape_data_sets`]: see the module documentation. →
    /// the row, when the model writes its part.
    pub(crate) fn read_shape_data_sets<'i>(&mut self, index: &str, root: &'i El, doc: &mut Document) -> Result<Option<ModelRow<'i>>, VsdxError> {
        let sc = Scope::empty().enter(root);
        let Some(row) = root.elements().find(|e| sc.enter(e).is(e, "Solution") && e.attr("Name") == Some(SOLUTION_NAME)) else { return Ok(None) };
        let (part, relationships, once) = match self.shape_data_sets_part(index, row, &sc) {
            Ok(found) => found,
            Err(why) => {
                self.shape_data_sets_unread(why);
                return Ok(None);
            }
        };
        let (sets, plain) = match self.shape_data_sets_of_part(&part) {
            Ok(read) => read,
            Err(why) => {
                self.shape_data_sets_unread(&why);
                return Ok(None);
            }
        };
        // An element that says nothing at all (no version, no set, no log) is none to the model, which would write no part for it: it stays the file's.
        let model_writes = plain && once && !sets.is_empty() && self.pkg.part(&diacraft_opc::name::rels_part_name(&part)).is_none();
        doc.shape_data_sets = Arc::new(sets);
        if !model_writes {
            return Ok(None);
        }
        self.rebuild(&part)?;
        self.rows_taken(&part)?;
        Ok(Some(ModelRow { row, relationships }))
    }

    /// The part the row of the sets leads to, how many relationships the index has, and whether one of them alone leads to the part.
    fn shape_data_sets_part(&mut self, index: &str, row: &El, sc: &Scope) -> Result<(String, usize, bool), &'static str> {
        let rsc = sc.enter(row);
        let rel_id = row.elements().find_map(|e| rsc.enter(e).rel_id(e)).ok_or("its row has no relationship")?;
        let rels = self.rels_of(index).map_err(|_| "the relationships of the solutions index do not read")?;
        let part = rels.get(rel_id).and_then(|r| r.target.clone()).ok_or("its relationship leads nowhere")?;
        let once = rels.items.iter().filter(|r| r.target.as_deref() == Some(part.as_str())).count() == 1;
        Ok((part, rels.items.len(), once))
    }

    /// The sets the part `part` holds, and whether it holds nothing else. The tree and the model's copy of it are charged to the read's memory before they are made.
    fn shape_data_sets_of_part(&mut self, part: &str) -> Result<(ShapeDataSets, bool), String> {
        let bytes = self.bytes_of(part).ok_or("it is not in the file")?;
        if bytes.len() as u64 > self.limits.max_solution_part_bytes {
            return Err("it is larger than DiaCraft reads".to_owned());
        }
        let xml = self.xml_limits(bytes).map_err(|_| "the memory is spent")?;
        let solution = crate::work::parse(bytes, &xml).map_err(|_| "it is not XML DiaCraft accepts")?;
        let tree = crate::unheld::tree_bytes(&solution);
        self.take_exact(tree).map_err(|_| "the memory is spent")?;
        let sets = self.shape_data_sets_of_tree(&solution);
        let plain = is_the_models(&solution);
        self.give_bytes(tree);
        Ok((sets?, plain))
    }

    /// The sets of the tree of a part, charged before they are made.
    fn shape_data_sets_of_tree(&mut self, solution: &El) -> Result<ShapeDataSets, String> {
        let element = element_at(solution)
            .and_then(|at| match solution.children.get(at) {
                Some(Node::El(e)) => Some(e),
                _ => None,
            })
            .ok_or("it is not a SolutionXML named CustomPropertySets that holds Custom_Property_Sets")?;
        let copy = kept_bytes(element);
        self.take_bytes(copy).map_err(|_| "the memory is spent")?;
        if self.take_items(element_cost(element)).is_err() {
            self.give_bytes(price::with_margin(copy));
            return Err("it has more items than the document can keep".to_owned());
        }
        sets_of(element).inspect_err(|_| self.give_bytes(price::with_margin(copy)))
    }

    /// Says that the shape data sets part is not read, and why. The part stays the bytes it is.
    fn shape_data_sets_unread(&mut self, why: &str) {
        self.notes
            .warn("shape_data_sets_unreadable", || format!("the shape data sets of the file were not read, and their part is kept as it is: {why}"));
    }
}

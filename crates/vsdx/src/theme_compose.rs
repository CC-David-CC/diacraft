//! A theme part made from another.
//!
//! **A composite part**: the theme part a page keeps, with the effect lists or the
//! connector lists of another part in place of its own. A `.vsdx` holds a page whose effects or connectors come from another theme this way:
//! one part, under the theme's own number, that carries each list with the number of the scheme it is of.
//!
//! **The XML is spliced, not written again from what the reader took.** What the reader does not keep (a backdrop, a camera's zoom, another
//! program's extension) goes with the list it is in, and whatever of the base is not replaced stays. The XML writer spells an element with
//! nothing in it as one tag.
//!
//! The effect lists are `a:fmtScheme`, `vt:fmtSchemeEx`, `vt:fillStyles`, `vt:fmtSchemeLineStyles` and `vt:fontStyles`. The connector lists
//! are `vt:fmtConnectorScheme`, `vt:fmtConnectorSchemeEx`, `vt:fmtConnectorSchemeLineStyles` and `vt:connectorFontStyles`.
//!
//! **A colour set's copy** ([`compose_colour_scheme`]): a theme part with the colour scheme of another part in place of its own, whole,
//! so its colours, background, colour variants and number are the other's.
//!
//! **The part of a custom colour set** ([`custom_colour_part`]): a theme part with its colour scheme replaced by the set's colours,
//! numbered 65535 with the `UniqueID` of the master that holds the set, and with no colour variants.
//!
//! **Bounded.** The parts are parsed within the XML limits of every part, and what is copied is walked once, with no recursion.

use std::collections::BTreeSet;

use diacraft_color::Rgba;
use diacraft_opc::xml::{El, Node, XmlLimits, parse_with, split_document, to_bytes};

use crate::ns::Scope;
use crate::theme::{NS_VT, NS_VT_PLACEHOLDER};
use crate::theme_write::{ThemeWriteError, URI_BKGND, URI_COLOUR_ID};

/// What one kind of scheme is made of in the extensions of `a:themeElements`.
struct Group {
    /// The `vt:` elements replaced whole.
    whole: [&'static str; 2],
    /// The `vt:` elements of which one child is replaced: the element, the child, and whether the child is the first of the two.
    halves: [(&'static str, &'static str, bool); 2],
}

const EFFECTS: Group =
    Group { whole: ["fmtSchemeEx", "fillStyles"], halves: [("lineStyles", "fmtSchemeLineStyles", false), ("fontStylesGroup", "fontStyles", false)] };

const CONNECTORS: Group = Group {
    whole: ["fmtConnectorScheme", "fmtConnectorSchemeEx"],
    halves: [("lineStyles", "fmtConnectorSchemeLineStyles", true), ("fontStylesGroup", "connectorFontStyles", true)],
};

/// A parsed theme part, and the namespaces in force inside its `a:themeElements`.
struct Parsed {
    root: El,
    /// The place of `a:themeElements` among the root's children.
    at: usize,
    scope: Scope,
}

fn refused(why: &'static str) -> ThemeWriteError {
    ThemeWriteError::Unwritable(why)
}

fn parse(bytes: &[u8]) -> Result<Parsed, ThemeWriteError> {
    let root = parse_with(bytes, &XmlLimits::default()).map_err(|_| refused("a theme part that is not XML we accept"))?;
    if !root.is("theme") {
        return Err(refused("a part that is no theme part"));
    }
    let (at, scope) = {
        let (at, elements) = children(&root).find(|(_, e)| e.is("themeElements")).ok_or(refused("a theme part with no theme elements"))?;
        (at, Scope::empty().enter(&root).enter(elements))
    };
    Ok(Parsed { root, at, scope })
}

/// The child elements of `el` with their places among its children.
fn children(el: &El) -> impl Iterator<Item = (usize, &El)> {
    el.children.iter().enumerate().filter_map(|(i, n)| match n {
        Node::El(e) => Some((i, e)),
        _ => None,
    })
}

fn child_at(el: &El, at: usize) -> Option<&El> {
    match el.children.get(at) {
        Some(Node::El(e)) => Some(e),
        _ => None,
    }
}

fn child_at_mut(el: &mut El, at: usize) -> Option<&mut El> {
    match el.children.get_mut(at) {
        Some(Node::El(e)) => Some(e),
        _ => None,
    }
}

/// Where a `vt:` element is: the places of its `a:extLst` in `a:themeElements`, of its `a:ext` in that, and of itself in that.
#[derive(Clone, Copy)]
struct Place {
    list: usize,
    ext: usize,
    child: usize,
}

/// The `vt:` element called `local` of the extensions of `elements`, found by name and namespace and never by the `uri`,
/// as the reader finds it. With it, the namespaces in force at the `a:ext` that holds it and at the element itself.
fn extension<'a>(elements: &'a El, scope: &Scope, local: &str) -> Option<(Place, &'a El, Scope, Scope)> {
    for (list_at, list) in children(elements).filter(|(_, e)| e.is("extLst")) {
        let list_scope = scope.enter(list);
        for (ext_at, ext) in children(list).filter(|(_, e)| e.is("ext")) {
            let ext_scope = list_scope.enter(ext);
            for (child_place, child) in children(ext).filter(|(_, e)| e.is(local)) {
                let child_scope = ext_scope.enter(child);
                if matches!(child_scope.uri_of_element(child).as_deref(), Some(NS_VT | NS_VT_PLACEHOLDER)) {
                    return Some((Place { list: list_at, ext: ext_at, child: child_place }, child, ext_scope, child_scope));
                }
            }
        }
    }
    None
}

/// A copy of `el`, whose namespaces are `from`'s, that means the same where the namespaces are `to`'s: each prefix its subtree uses that is
/// bound otherwise there is declared on the copy.
fn carried(el: &El, from: &Scope, to: &Scope) -> El {
    let mut used: BTreeSet<&str> = BTreeSet::new();
    let mut walk = vec![el];
    while let Some(e) = walk.pop() {
        used.insert(e.prefix());
        used.extend(e.attrs.iter().filter_map(|(name, _)| name.split_once(':').map(|(prefix, _)| prefix)));
        walk.extend(e.elements());
    }
    let mut copy = el.clone();
    for prefix in used {
        let declaration = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
        // `xml` is always bound and `xmlns` declares: neither is declared. A declaration the element makes itself holds as it is.
        if matches!(prefix, "xml" | "xmlns") || copy.attr(&declaration).is_some() {
            continue;
        }
        let (here, there) = (from.bound(prefix), to.bound(prefix));
        match here {
            Some(uri) if there.as_deref() != Some(uri.as_str()) => copy.attrs.push((declaration, uri)),
            // A name with no namespace must not take the default one of the place it moves to.
            None if prefix.is_empty() && there.is_some() => copy.attrs.push((declaration, String::new())),
            _ => {}
        }
    }
    copy
}

/// Appends `ext`, an `a:ext` of the donor, to the base's `a:extLst`, which is made if there is none.
fn add_extension(elements: &mut El, scope: &Scope, ext: &El, ext_scope: &Scope) {
    let found = children(elements).find(|(_, e)| e.is("extLst")).map(|(i, _)| i);
    let at = match found {
        Some(at) => at,
        None => {
            let name = match elements.prefix() {
                "" => "extLst".to_owned(),
                prefix => format!("{prefix}:extLst"),
            };
            elements.children.push(Node::El(El { name, ..El::default() }));
            elements.children.len() - 1
        }
    };
    let Some(list) = child_at(elements, at) else { return };
    let copy = carried(ext, ext_scope, &scope.enter(list));
    if let Some(list) = child_at_mut(elements, at) {
        list.children.push(Node::El(copy));
    }
}

/// Takes the element at `place` out, and its `a:ext` with it when that holds no other element.
fn remove_extension(elements: &mut El, place: Place) {
    let Some(list) = child_at_mut(elements, place.list) else { return };
    let Some(ext) = child_at_mut(list, place.ext) else { return };
    if place.child < ext.children.len() {
        ext.children.remove(place.child);
    }
    if ext.elements().next().is_none() && place.ext < list.children.len() {
        list.children.remove(place.ext);
    }
}

fn element_mut(elements: &mut El, place: Place) -> Option<&mut El> {
    child_at_mut(child_at_mut(child_at_mut(elements, place.list)?, place.ext)?, place.child)
}

/// The donor's `a:ext` that holds the element at `place`, with that element alone in it, and with only `half` in that element when one is named.
fn only(donor: &El, place: Place, half: Option<&str>) -> Option<El> {
    let ext = child_at(child_at(donor, place.list)?, place.ext)?;
    let mut element = child_at(ext, place.child)?.clone();
    if let Some(half) = half {
        element.children.retain(|n| matches!(n, Node::El(e) if e.is(half)));
    }
    Some(El { name: ext.name.clone(), attrs: ext.attrs.clone(), children: vec![Node::El(element)] })
}

/// Gives the base's `a:themeElements` the donor's lists of one kind.
fn splice(elements: &mut El, scope: &Scope, donor: &Parsed, group: &Group) {
    let Some(from) = child_at(&donor.root, donor.at) else { return };
    for local in group.whole {
        let theirs = extension(from, &donor.scope, local);
        let ours = extension(elements, scope, local).map(|(place, _, ext_scope, _)| (place, ext_scope));
        match (theirs, ours) {
            (Some((_, element, _, element_scope)), Some((place, ext_scope))) => {
                let copy = carried(element, &element_scope, &ext_scope);
                if let Some(old) = element_mut(elements, place) {
                    *old = copy;
                }
            }
            (Some((place, _, ext_scope, _)), None) => {
                if let Some(ext) = only(from, place, None) {
                    add_extension(elements, scope, &ext, &ext_scope);
                }
            }
            (None, Some((place, _))) => remove_extension(elements, place),
            (None, None) => {}
        }
    }
    for (holder, half, first) in group.halves {
        let theirs = extension(from, &donor.scope, holder).and_then(|(place, element, ext_scope, element_scope)| {
            let child = element.child(half)?;
            Some((place, child, ext_scope, element_scope.enter(child)))
        });
        let ours = extension(elements, scope, holder).map(|(place, _, _, element_scope)| (place, element_scope));
        match (theirs, ours) {
            (Some((_, child, _, child_scope)), Some((place, holder_scope))) => {
                let copy = Node::El(carried(child, &child_scope, &holder_scope));
                if let Some(old) = element_mut(elements, place) {
                    let found = children(old).find(|(_, e)| e.is(half)).map(|(i, _)| i);
                    match found {
                        Some(at) => {
                            if let Some(slot) = old.children.get_mut(at) {
                                *slot = copy;
                            }
                        }
                        None if first => old.children.insert(0, copy),
                        None => old.children.push(copy),
                    }
                }
            }
            (Some((place, _, ext_scope, _)), None) => {
                if let Some(ext) = only(from, place, Some(half)) {
                    add_extension(elements, scope, &ext, &ext_scope);
                }
            }
            (None, Some((place, _))) => {
                if let Some(old) = element_mut(elements, place) {
                    old.children.retain(|n| !matches!(n, Node::El(e) if e.is(half)));
                    if old.elements().next().is_none() {
                        remove_extension(elements, place);
                    }
                }
            }
            (None, None) => {}
        }
    }
}

/// Puts the donor's `a:fmtScheme`, the effect scheme's lists of DrawingML itself, in place of the base's.
fn splice_format_scheme(elements: &mut El, scope: &Scope, donor: &Parsed) -> Result<(), ThemeWriteError> {
    let theirs = child_at(&donor.root, donor.at).and_then(|e| e.child("fmtScheme")).ok_or(refused("a theme part with no format scheme"))?;
    let copy = Node::El(carried(theirs, &donor.scope.enter(theirs), scope));
    let found = children(elements).find(|(_, e)| e.is("fmtScheme")).map(|(i, _)| i);
    if let Some(slot) = found.and_then(|at| elements.children.get_mut(at)) {
        *slot = copy;
    } else {
        let before = children(elements).find(|(_, e)| e.is("extLst")).map_or(elements.children.len(), |(i, _)| i);
        elements.children.insert(before, copy);
    }
    Ok(())
}

/// The theme part `base` with the effect lists of the part `effects`, the connector lists of the part `connectors`, or both, in place of its
/// own, each with its scheme's number (see the module). The colours, the typefaces, the variants and the theme's own number are the base's.
pub fn compose_theme_part(base: &[u8], effects: Option<&[u8]>, connectors: Option<&[u8]>) -> Result<Vec<u8>, ThemeWriteError> {
    let Parsed { mut root, at, scope } = parse(base)?;
    let effects = effects.map(parse).transpose()?;
    let connectors = connectors.map(parse).transpose()?;
    let elements = child_at_mut(&mut root, at).ok_or(refused("a theme part with no theme elements"))?;
    if let Some(donor) = &effects {
        splice_format_scheme(elements, &scope, donor)?;
        splice(elements, &scope, donor, &EFFECTS);
    }
    if let Some(donor) = &connectors {
        splice(elements, &scope, donor, &CONNECTORS);
    }
    written_over(base, &root)
}

/// The theme part `base` with the colour scheme of the part `donor` in place of its own (see the module): `a:clrScheme` whole, with the extensions
/// that hold the background, the colour variants and the colour scheme's number. Everything else is the base's.
pub fn compose_colour_scheme(base: &[u8], donor: &[u8]) -> Result<Vec<u8>, ThemeWriteError> {
    let Parsed { mut root, at, scope } = parse(base)?;
    let donor = parse(donor)?;
    let theirs = child_at(&donor.root, donor.at).and_then(|e| e.child("clrScheme")).ok_or(refused("a theme part with no colour scheme"))?;
    let copy = Node::El(carried(theirs, &donor.scope.enter(theirs), &scope));
    let elements = child_at_mut(&mut root, at).ok_or(refused("a theme part with no theme elements"))?;
    let found = children(elements).find(|(_, e)| e.is("clrScheme")).map(|(i, _)| i);
    if let Some(slot) = found.and_then(|i| elements.children.get_mut(i)) {
        *slot = copy;
    } else {
        // The colour scheme comes first among the theme elements.
        elements.children.insert(0, copy);
    }
    written_over(base, &root)
}

/// `root` as bytes, with what stands before and after the root element of `base`.
fn written_over(base: &[u8], root: &El) -> Result<Vec<u8>, ThemeWriteError> {
    let (prolog, epilog) = match split_document(base) {
        Some((start, end)) => (base.get(..start).unwrap_or_default(), base.get(end..).unwrap_or_default()),
        None => (&[][..], &[][..]),
    };
    Ok(to_bytes(root, prolog, epilog, true)?)
}

/// The nine colours of a custom colour set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomColours {
    pub dark: Rgba,
    pub light: Rgba,
    /// Accent 1 to Accent 6.
    pub accents: [Rgba; 6],
    pub background: Rgba,
}

/// The number a colour scheme holds when a master gives it.
const CUSTOM_SCHEME: &str = "65535";

/// The most lists of colour variants taken out of one colour scheme. A part holds one.
const MAX_VARIANT_LISTS: usize = 16;

fn named(prefix: &str, local: &str) -> String {
    if prefix.is_empty() { local.to_owned() } else { format!("{prefix}:{local}") }
}

fn set_attr(el: &mut El, name: &str, value: &str) {
    match el.attrs.iter_mut().find(|(n, _)| n == name) {
        Some((_, v)) => value.clone_into(v),
        None => el.attrs.push((name.to_owned(), value.to_owned())),
    }
}

/// `srgbClr` under the DrawingML prefix of the part.
fn colour_element(drawing: &str, colour: Rgba) -> Node {
    let val = format!("{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b);
    Node::El(El { name: named(drawing, "srgbClr"), attrs: vec![("val".to_owned(), val)], ..El::default() })
}

/// An `a:ext` under `uri` holding `child`, which declares the `vt` namespace itself.
fn extension_holding(drawing: &str, uri: &str, mut child: El) -> El {
    child.attrs.insert(0, ("xmlns:vt".to_owned(), NS_VT.to_owned()));
    El { name: named(drawing, "ext"), attrs: vec![("uri".to_owned(), uri.to_owned())], children: vec![Node::El(child)] }
}

/// The theme part `base` as the part of a custom colour set: its colour scheme takes the set's `name`, its `dk1`, `lt1`, six accents and
/// `vt:bkgnd`, the number 65535 with `guid`, the `UniqueID` of the set's master, and no colour variants. `dk2`, `lt2`, the two link colours and
/// everything else of the part stay as `base` has them.
pub fn custom_colour_part(base: &[u8], name: &str, guid: &str, colours: &CustomColours) -> Result<Vec<u8>, ThemeWriteError> {
    let Parsed { mut root, at, scope } = parse(base)?;
    let none = || refused("a theme part with no colour scheme");
    let elements = child_at_mut(&mut root, at).ok_or_else(none)?;
    let found = children(elements).find(|(_, e)| e.is("clrScheme")).map(|(i, _)| i).ok_or_else(none)?;
    let clr = child_at_mut(elements, found).ok_or_else(none)?;
    let scope = scope.enter(clr);
    let drawing = clr.prefix().to_owned();
    set_attr(clr, "name", name);
    let [a1, a2, a3, a4, a5, a6] = colours.accents;
    let slots = [
        ("dk1", colours.dark),
        ("lt1", colours.light),
        ("accent1", a1),
        ("accent2", a2),
        ("accent3", a3),
        ("accent4", a4),
        ("accent5", a5),
        ("accent6", a6),
    ];
    for (slot, colour) in slots {
        let value = colour_element(&drawing, colour);
        let held = children(clr).find(|(_, e)| e.is(slot)).map(|(i, _)| i);
        match held.and_then(|i| child_at_mut(clr, i)) {
            Some(element) => element.children = vec![value],
            None => {
                let before = children(clr).find(|(_, e)| e.is("extLst")).map_or(clr.children.len(), |(i, _)| i);
                clr.children.insert(before, Node::El(El { name: named(&drawing, slot), attrs: Vec::new(), children: vec![value] }));
            }
        }
    }
    let background = colour_element(&drawing, colours.background);
    match extension(clr, &scope, "bkgnd").map(|(place, ..)| place) {
        Some(place) => {
            if let Some(element) = element_mut(clr, place) {
                element.children = vec![background];
            }
        }
        None => {
            let child = El { name: "vt:bkgnd".to_owned(), attrs: Vec::new(), children: vec![background] };
            add_extension(clr, &scope, &extension_holding(&drawing, URI_BKGND, child), &scope);
        }
    }
    match extension(clr, &scope, "schemeID").map(|(place, ..)| place) {
        Some(place) => {
            if let Some(element) = element_mut(clr, place) {
                set_attr(element, "schemeEnum", CUSTOM_SCHEME);
                set_attr(element, "schemeGUID", guid);
            }
        }
        None => {
            let mut child = El { name: "vt:schemeID".to_owned(), ..El::default() };
            set_attr(&mut child, "schemeEnum", CUSTOM_SCHEME);
            set_attr(&mut child, "schemeGUID", guid);
            add_extension(clr, &scope, &extension_holding(&drawing, URI_COLOUR_ID, child), &scope);
        }
    }
    for _ in 0..MAX_VARIANT_LISTS {
        let Some(place) = extension(clr, &scope, "variationClrSchemeLst").map(|(place, ..)| place) else { break };
        remove_extension(clr, place);
    }
    written_over(base, &root)
}

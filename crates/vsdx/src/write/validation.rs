//! The validation part in a save (`crate::validation` reads and builds it).
//!
//! **A save into a file** compares the model's validation with the baseline's. Equal, the part is the original's, byte for byte (and a part the model could not read stays a part held as
//! bytes, which is not this one). Different, the part the document's relationship of the type `validation` names is **rewritten** from the model (its relationship and content type as they
//! were), or, when the file has none, a part is **added**: `validation.xml` beside the document part (or the next free name), with the document's relationship to it and its content type. A
//! model whose rule sets and issues were all taken away writes the part with what is left, as a file with an empty one holds. The model writer's (`held.rs`) and a new drawing's (the
//! skeleton, patched like a file) come to the same part.

use diacraft_opc::name::{fold, resolve};

use super::held::CT_VALIDATION;
use super::parts::{folder_of, relative_target};
use super::{Plan, R, Tree, WriteError};
use crate::validation::{root, validation_type};

impl Plan<'_> {
    /// The model's validation against the baseline's: see the module documentation.
    pub(super) fn validation(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        if base.validation == doc.validation {
            return Ok(());
        }
        let ty = validation_type();
        let document = self.document_part.clone();
        // **Only the part the read took as the validation part is rewritten** (`Validation::part`): a relationship of the type leads wherever the file says (to a page, to the document), and a save
        // that wrote the validation over what it leads to would destroy it. With no such part, the validation is a part of its own with a relationship of its own.
        let known = base.validation.part.as_deref().map(fold);
        let found = known.and_then(|known| {
            self.document_rels
                .iter()
                .filter(|r| r.ty == ty && !r.external)
                .filter_map(|r| resolve(&document, &r.target))
                .find(|target| fold(target) == known)
        });
        match found {
            Some(name) => {
                let bytes = Tree::new(root(&doc.validation)).bytes(&name)?;
                self.set_part(&name, bytes, None);
            }
            None if doc.validation.is_empty() => return Ok(()),
            None => {
                let folder = folder_of(&document);
                let preferred = format!("{folder}validation.xml");
                let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
                    preferred
                } else {
                    self.fresh_names(folder, "validation", ".xml", 1)
                        .pop()
                        .ok_or(WriteError::Limit("no part name was left for the validation part"))?
                };
                self.reserved.insert(fold(&name));
                let bytes = Tree::new(root(&doc.validation)).bytes(&name)?;
                self.set_part(&name, bytes, Some(CT_VALIDATION));
                let target = relative_target(&document, &name);
                let rels = self.rels_mut(&document)?;
                let id = rels.next_id();
                rels.add(&id, &ty, &target);
            }
        }
        self.edited = true;
        Ok(())
    }
}

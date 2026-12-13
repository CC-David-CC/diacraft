//! The `UniqueID` of a master DiaCraft makes (`docs/editing-commands.md`).
//!
//! **Why it is not the `BaseID`'s text.** The VSDX application keeps only the first three groups of a master's `UniqueID` (it puts a value of its own in the last two when it loads the
//! file) and keeps `BaseID` as written (a tester's observation, 2026-11-28). A `UniqueID` that differs from another only in its last two groups is then the same master
//! there: every master of one built-in stencil, and the masters at one place in two DiaCraft drawings, read as one, so a drop from a stencil file of DiaCraft's gave the first master
//! dropped and a paste between two DiaCraft drawings gave the destination's master. A `UniqueID` told apart by its first group fixed it, a `BaseID` told apart did not.
//!
//! **The rule.** A built-in master's `BaseID` is its fixed identity, `{D1AC<series>-0000-4000-8000-<ordinal>}` ([`MasterSpec::guid`]): it names the master across drawings, and a drawing
//! that holds it is found again by it (`find_same_master`), never by the form of its `UniqueID`. Its `UniqueID` is a GUID of the version 4 form whose bits are a hash
//! of the master's identity (series and ordinal) and of what the master holds (the stamp of its part as the sheet codec writes it with its cells by name, with no `UniqueID` and the `ID` 1): **the same built-in
//! master has the same `UniqueID` in every drawing and file, a master that another build made another way has another, and the first three groups differ from every other master's**
//! (60 bits of a mixed 64-bit hash for each master of a catalogue of a few hundred; a test holds every master DiaCraft can make to it).

use diacraft_doc::{Digest, Master};
use diacraft_sheetxml::model::{MemBlobs, encode_master_by_name, stamp_of_bytes};

use super::MasterSpec;

impl MasterSpec {
    /// The `UniqueID` a drawing of US units gives this master (see the module documentation): the same text in every drawing. A master with a US and a metric size has another in a metric
    /// drawing, for it holds another size.
    #[cfg(feature = "stencil-tables")]
    pub fn unique_id(&self) -> String {
        super::build_master_in(self, 1, super::Units::Us).unique_id.as_deref().map(str::to_owned).unwrap_or_default()
    }
}

/// The 64-bit finalizer of a hash (MurmurHash3's `fmix64`): every bit of the input reaches every bit of the output, so the 60 bits a `UniqueID` keeps from a stamp are as good as any 60.
pub(crate) fn mix64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// The stamp of what `master` holds, as the sheet codec writes its part with the cells by name, taken at the `ID` 1 and with no `UniqueID` (neither says what the master holds): `None` if the codec refuses it,
/// which it does not for a master this catalogue builds (the identity alone then makes the `UniqueID`).
fn content_stamp(master: &Master) -> Option<u64> {
    let mut probe = master.clone();
    probe.id = 1;
    probe.unique_id = None;
    let tree = encode_master_by_name(&probe, &mut MemBlobs::new()).ok()?;
    let mut bytes = Vec::new();
    diacraft_container::xml::write_element(&mut bytes, &tree).ok()?;
    Some(stamp_of_bytes(&bytes).0)
}

/// The `UniqueID` of `master`, which is what `spec` builds (see the module documentation).
pub(crate) fn unique_id_of(spec: &MasterSpec, master: &Master) -> String {
    let (series, at) = spec.written_identity();
    unique_id_for(series, at, master)
}

/// The `UniqueID` of `master`, which has the identity `series` and `at` (a master DiaCraft makes without a [`MasterSpec`], as a line-end design's is): the rule is the module's.
pub(crate) fn unique_id_for(series: u16, at: u16, master: &Master) -> String {
    let content = content_stamp(master).unwrap_or(0);
    let hashed = |domain: &str| Digest::new(domain).bytes(&series.to_le_bytes()).bytes(&at.to_le_bytes()).bytes(&content.to_le_bytes()).finish().0;
    guid_text(mix64(hashed("master-unique-id-1")), mix64(hashed("master-unique-id-2")))
}

/// A `UniqueID` for a copy of a master whose own the drawing cannot hold (`bring::unique_id_for`): the `attempt`th one, a hash of the text it replaces.
pub(crate) fn renewed(was: &str, attempt: u64) -> String {
    let hashed = |domain: &str| Digest::new(domain).text(was.trim()).bytes(&attempt.to_le_bytes()).finish().0;
    guid_text(mix64(hashed("renewed-unique-id-1")), mix64(hashed("renewed-unique-id-2")))
}

/// The first three groups of a GUID text, trimmed and in capitals: all the VSDX application keeps of a `UniqueID`, so what tells two masters apart there. A text of fewer than four groups is
/// its own key, whole.
pub(crate) fn prefix_key(text: &str) -> String {
    let text = text.trim();
    let mut groups = text.splitn(4, '-');
    match (groups.next(), groups.next(), groups.next(), groups.next()) {
        (Some(a), Some(b), Some(c), Some(_)) => format!("{a}-{b}-{c}").to_ascii_uppercase(),
        _ => text.to_ascii_uppercase(),
    }
}

/// A GUID of the version 4 form from 124 bits: `hi` makes the first two groups and the third (after its version digit 4, which takes the place of `hi`'s lowest four bits), `lo` the rest (the fourth
/// group's variant, 8 to B, takes the place of `lo`'s two highest bits). Upper-case digits, braces, as the other GUIDs DiaCraft writes.
pub(crate) fn guid_text(hi: u64, lo: u64) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:04X}-{:012X}}}",
        hi >> 32,
        (hi >> 16) & 0xFFFF,
        0x4000 | ((hi & 0xFFFF) >> 4),
        0x8000 | ((lo >> 48) & 0x3FFF),
        lo & 0xFFFF_FFFF_FFFF
    )
}

#[cfg(test)]
mod tests;

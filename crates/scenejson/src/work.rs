//! Precharged live memory and deterministic work for a read.
use crate::report::{Noted, Report};
use crate::{ErrorKind, Form, ImportError, Limits};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadWork {
    pub bytes: u64,
    pub tokens: u64,
    pub elements: u64,
    pub points: u64,
    pub bounds_points: u64,
    pub lookups: u64,
    pub comparisons: u64,
    pub model_bytes: u64,
    pub peak_live_bytes: u64,
    pub total: u64,
}
pub(crate) struct Budget<'a> {
    pub limits: &'a Limits,
    pub report: Report,
    live: u64,
    identity_lookups: u64,
    identity_comparisons: u64,
}
impl<'a> Budget<'a> {
    pub fn new(limits: &'a Limits, form: Form) -> Self {
        Self {
            limits,
            report: Report { form, notes: Default::default(), work: Default::default() },
            live: 0,
            identity_lookups: 0,
            identity_comparisons: 0,
        }
    }
    pub fn charge(&mut self, work: u64, bytes: u64) -> Result<(), ImportError> {
        let total = grant(self.report.work.total, work, self.limits.max_work.min(250_000_000)).ok_or_else(ImportError::limit)?;
        let live = grant(self.live, bytes, self.limits.max_live_bytes.min(512 << 20))
            .ok_or_else(|| ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "the scene exceeds the live memory limit"))?;
        self.report.work.total = total;
        self.live = live;
        self.report.work.peak_live_bytes = self.report.work.peak_live_bytes.max(live);
        Ok(())
    }
    pub fn lookup(&mut self, key_bytes: usize, entries: usize) -> Result<(), ImportError> {
        let levels = u64::from(usize::BITS - entries.leading_zeros());
        let comparisons = u64::try_from(key_bytes)
            .map_err(|_| ImportError::limit())?
            .checked_mul(levels)
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(ImportError::limit)?;
        self.charge(comparisons.checked_add(1).ok_or_else(ImportError::limit)?, 0)?;
        self.report.work.lookups = self.report.work.lookups.checked_add(1).ok_or_else(ImportError::limit)?;
        self.report.work.comparisons = self.report.work.comparisons.checked_add(comparisons).ok_or_else(ImportError::limit)?;
        Ok(())
    }
    pub fn model(&mut self, bytes: u64) -> Result<(), ImportError> {
        self.charge(1, bytes)?;
        self.report.work.model_bytes = self.report.work.model_bytes.checked_add(bytes).ok_or_else(ImportError::limit)?;
        Ok(())
    }
    /// Identity insertion happens during decoding, before the remaining index passes can be reserved.
    pub fn identity(&mut self, key_bytes: usize, entries: usize) -> Result<(), ImportError> {
        let before = self.report.work.comparisons;
        self.lookup(key_bytes, entries)?;
        self.identity_lookups = self.identity_lookups.checked_add(1).ok_or_else(ImportError::limit)?;
        self.identity_comparisons = self
            .identity_comparisons
            .checked_add(self.report.work.comparisons.checked_sub(before).ok_or_else(ImportError::limit)?)
            .ok_or_else(ImportError::limit)?;
        Ok(())
    }
    pub fn note(&mut self, suffix: &str, example: &str) -> Result<(), ImportError> {
        let class = format!("scenejson_{suffix}");
        if !self.report.notes.contains_key(&class) {
            if self.report.notes.len() >= self.limits.max_classes.min(128) {
                return Err(ImportError::limit());
            }
            self.charge(1, 4096)?;
            self.report.notes.insert(class.clone(), Noted::default());
        }
        if let Some(note) = self.report.notes.get_mut(&class) {
            note.count = note.count.checked_add(1).ok_or_else(ImportError::limit)?;
            if note.cases.len() < self.limits.max_cases.min(5) {
                let case: String = example.chars().flat_map(char::escape_default).take(self.limits.max_case_chars.min(120)).collect();
                note.cases.push(case);
            }
        }
        Ok(())
    }
}

/// Reserve a conservative comparison budget for the reader's bounded index passes.
/// Includes integer-key maps, source ID byte comparisons and group/reference indexes.
pub(crate) fn indexes(scene: &crate::scene::Scene, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut items = 0u64;
    let mut bytes = 0u64;
    for e in &scene.elements {
        items = items.checked_add(1).ok_or_else(ImportError::limit)?;
        bytes = bytes.checked_add(u64::try_from(e.id.len()).map_err(|_| ImportError::limit())? + 8).ok_or_else(ImportError::limit)?;
        for id in e
            .groups
            .iter()
            .map(String::as_str)
            .chain(e.frame.as_deref())
            .chain(e.file.as_deref())
            .chain(e.container.as_deref())
            .chain(e.start_binding.iter().map(|v| v.target.as_str()))
            .chain(e.end_binding.iter().map(|v| v.target.as_str()))
            .chain(e.bound.iter().flatten().map(|v| v.id.as_str()))
        {
            items = items.checked_add(1).ok_or_else(ImportError::limit)?;
            bytes = bytes.checked_add(u64::try_from(id.len()).map_err(|_| ImportError::limit())? + 8).ok_or_else(ImportError::limit)?;
        }
    }
    let levels = u64::from(64 - items.max(1).leading_zeros());
    let lookups = items.checked_mul(32).ok_or_else(ImportError::limit)?;
    let comparisons = bytes.checked_mul(levels).and_then(|n| n.checked_mul(32)).ok_or_else(ImportError::limit)?;
    // Credit only the identity construction already paid during decoding, never file-table probes.
    let lookups = lookups.saturating_sub(b.identity_lookups);
    let comparisons = comparisons.saturating_sub(b.identity_comparisons);
    b.charge(lookups.checked_add(comparisons).ok_or_else(ImportError::limit)?, 0)?;
    b.report.work.lookups = b.report.work.lookups.checked_add(lookups).ok_or_else(ImportError::limit)?;
    b.report.work.comparisons = b.report.work.comparisons.checked_add(comparisons).ok_or_else(ImportError::limit)?;
    Ok(())
}

/// Checked admission shared by work and live-memory grants.
pub(crate) fn grant(used: u64, amount: u64, limit: u64) -> Option<u64> {
    used.checked_add(amount).filter(|sum| *sum <= limit)
}

#[cfg(kani)]
mod kani_proofs;

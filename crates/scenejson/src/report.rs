//! Counted import notes and read work; all examples are bounded.
use crate::{Form, ReadWork};
use std::collections::BTreeMap;
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Noted {
    pub count: u64,
    pub cases: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub form: Form,
    pub notes: BTreeMap<String, Noted>,
    pub work: ReadWork,
}

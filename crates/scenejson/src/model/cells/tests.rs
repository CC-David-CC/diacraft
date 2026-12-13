//! Constant cells: a number is written as the model writes one, rounded to nine places, and a value that is no number is refused.
use super::*;
use crate::{Form, Limits};

fn written(n: f64) -> Value {
    let limits = Limits::default();
    let mut b = Budget::new(&limits, Form::Scene);
    let mut cells = Cells::new();
    put(&mut cells, "PinX", n, Some("IN"), &mut b).unwrap();
    let cell = cells.get("PinX").unwrap();
    assert_eq!(cell.unit.as_deref(), Some("IN"));
    cell.value.clone().unwrap()
}

#[test]
fn a_value_that_is_no_number_is_refused_and_writes_nothing() {
    let limits = Limits::default();
    let mut b = Budget::new(&limits, Form::Scene);
    let mut cells = Cells::new();
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let e = put(&mut cells, "PinX", n, Some("IN"), &mut b).unwrap_err();
        assert_eq!(e.class, "scenejson_bad_number", "{n}");
    }
    assert!(cells.is_empty());
}

#[test]
fn a_number_is_rounded_to_nine_places_and_reads_back_as_itself() {
    assert_eq!(written(0.1 + 0.2).text(), "0.3");
    assert_eq!(written(-0.0).text(), "0");
    assert_eq!(written(2.5).number(), Some(2.5));
    assert_eq!(written(1e-7).number(), Some(1e-7));
    assert_eq!(written(4e-10).number(), Some(0.0));
    assert_eq!(written(10_416.75).number(), Some(10_416.75));
}

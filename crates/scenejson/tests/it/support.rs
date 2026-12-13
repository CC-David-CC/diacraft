use diacraft_doc::{Document, Sheet};
use serde_json::{Value, json};
pub fn rect(id: &str, x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"id":id,"type":"rectangle","x":x,"y":y,"width":w,"height":h})
}
pub fn encoded(elements: &[Value]) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":elements})).unwrap()
}
pub fn cell(sheet: &Sheet, name: &str) -> f64 {
    sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}
pub fn page_number(doc: &Document, name: &str) -> f64 {
    cell(&doc.pages.get(0).unwrap().sheet, name)
}
pub fn number(doc: &Document, shape: u32, name: &str) -> f64 {
    cell(&doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == shape).unwrap().sheet, name)
}

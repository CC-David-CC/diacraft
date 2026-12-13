use super::support::*;
use diacraft_scenejson::{Limits, ReadWork, read_counted};
#[test]
fn counted_failures_reset_the_supplied_counters() {
    let mut w = ReadWork { total: 99999, ..Default::default() };
    assert!(read_counted(b"broken", &Limits::default(), &mut w).is_err());
    assert_ne!(w.total, 99999);
    assert_eq!(w.bytes, 6);
}
#[test]
fn counters_cover_lexing_and_relationship_maps() {
    let mut w = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut w).unwrap();
    assert!(w.tokens > 0);
    assert!(w.lookups > 0);
    assert!(w.comparisons > 0);
}
#[test]
fn work_and_memory_stop_before_an_unfunded_allocation() {
    let bytes = encoded(&[rect("a", 0., 0., 96., 96.)]);
    let mut w = ReadWork::default();
    read_counted(&bytes, &Limits::default(), &mut w).unwrap();
    let (total, peak) = (w.total, w.peak_live_bytes);
    for l in [Limits { max_work: total - 1, ..Default::default() }, Limits { max_live_bytes: peak - 1, ..Default::default() }] {
        let mut w = ReadWork::default();
        let e = read_counted(&bytes, &l, &mut w).err().unwrap();
        assert!(e.words.contains("limit"));
        assert!(w.total <= l.max_work);
        assert!(w.peak_live_bytes <= l.max_live_bytes);
    }
}
#[test]
fn ignored_file_keys_pay_for_reference_lookups() {
    let mut v: serde_json::Value = serde_json::from_slice(&encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    v["files"] = serde_json::json!({"unused":{"dataURL":"not decoded"}});
    let mut a = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut a).unwrap();
    let mut b = ReadWork::default();
    read_counted(&serde_json::to_vec(&v).unwrap(), &Limits::default(), &mut b).unwrap();
    assert!(b.lookups > a.lookups);
}

#[test]
fn a_late_duplicate_pays_for_id_tree_comparisons_when_it_is_renamed() {
    let prefix = "shared".repeat(35);
    let mut elements = (0..128).map(|i| rect(&format!("{prefix}{i:04}"), 0., 0., 1., 1.)).collect::<Vec<_>>();
    elements.push(elements.last().unwrap().clone());
    let bytes = encoded(&elements);
    let mut w = ReadWork::default();
    let r = read_counted(&bytes, &Limits::default(), &mut w).unwrap();
    assert_eq!(r.report.notes["scenejson_id_repaired"].count, 1);
    assert!(w.lookups > elements.len() as u64, "the new id is probed in the tree too");
    assert!(w.comparisons > 128 * prefix.len() as u64);
    let limits = Limits { max_work: w.total - 1, ..Default::default() };
    let mut tight = ReadWork::default();
    let e = read_counted(&bytes, &limits, &mut tight).unwrap_err();
    assert!(e.words.contains("limit"), "{e}");
    assert!(tight.total <= limits.max_work);
    assert!(tight.lookups <= w.lookups);
}
#[test]
fn image_reference_indexes_are_reserved_before_media_validation() {
    let mut image = rect("a", 0., 0., 1., 1.);
    image["type"] = serde_json::json!("image");
    image["fileId"] = serde_json::json!("f".repeat(200));
    let mut v: serde_json::Value = serde_json::from_slice(&encoded(&[image])).unwrap();
    v["files"] = serde_json::json!([]);
    let mut w = ReadWork::default();
    let e = read_counted(&serde_json::to_vec(&v).unwrap(), &Limits::default(), &mut w).unwrap_err();
    assert!(e.words.contains("damaged") || e.class == "scenejson_malformed", "{e}");
    assert!(w.lookups > 1 && w.comparisons >= 200);
}
#[test]
fn long_path_bounds_are_walked_once_regardless_of_group_depth() {
    let n = 1000;
    for depth in [0, 1, 8, 32] {
        let mut e = rect("path", 0., 0., 96., 96.);
        e["type"] = serde_json::json!("freedraw");
        e["points"] = serde_json::json!((0..n).map(|i| [i % 96, i % 48]).collect::<Vec<_>>());
        e["groupIds"] = serde_json::json!((0..depth).map(|i| format!("g{i}")).collect::<Vec<_>>());
        let mut w = ReadWork::default();
        read_counted(&encoded(&[e]), &Limits::default(), &mut w).unwrap();
        assert_eq!(w.bounds_points, n, "depth {depth}");
    }
}

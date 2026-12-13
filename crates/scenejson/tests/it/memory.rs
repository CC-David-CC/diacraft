use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
#[test]
fn retained_price_covers_strings_maps_points_and_formulas() {
    for count in [1, 32, 256] {
        let mut elements = Vec::new();
        for i in 0..count {
            let mut e = rect(&format!("e{i}"), i as f64, 0., 96., 96.);
            e["type"] = json!(if i % 2 == 0 { "text" } else { "freedraw" });
            e["text"] = json!("λ\n\\\" é".repeat(128));
            e["points"] = json!([[0, 0], [48, 96], [96, 0]]);
            e["groupIds"] = json!(["shared"]);
            elements.push(e);
        }
        let bytes = encoded(&elements);
        let r = read(&bytes, &Limits::default()).unwrap();
        let actual = diacraft_sheetxml::model::held_bytes_of([&r.doc], u64::MAX);
        assert!(r.report.work.model_bytes >= actual, "price {} actual {actual}", r.report.work.model_bytes);
        assert!(r.report.work.peak_live_bytes >= r.report.work.model_bytes + bytes.len() as u64);
    }
}
#[test]
#[cfg(unix)]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn constrained_child_refuses_before_large_pixel_allocation() {
    const FLAG: &str = "DIACRAFT_SCENE_MEMORY_CHILD";
    if std::env::var_os(FLAG).is_some() {
        super::image_memory::huge_declared_pixels_refused_before_decode();
        return;
    }
    let executable = std::env::current_exe().unwrap();
    let result = std::process::Command::new("sh")
        .args([
            "-c",
            "ulimit -v 300000 && exec \"$1\" --exact memory::constrained_child_refuses_before_large_pixel_allocation --nocapture",
            "scene-memory",
        ])
        .arg(executable)
        .env(FLAG, "1")
        .output()
        .unwrap();
    assert!(result.status.success(), "{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
}

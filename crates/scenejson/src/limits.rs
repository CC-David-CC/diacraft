//! Caller-lowerable admission limits; these are project limits, not format guarantees.
#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    pub max_file_bytes: usize,
    pub max_json_depth: usize,
    pub max_tokens: u64,
    pub max_elements: usize,
    pub max_points_each: usize,
    pub max_points_total: usize,
    pub max_label_bytes: usize,
    pub max_id_bytes: usize,
    pub max_group_depth: usize,
    pub max_coord: f64,
    pub max_page_extent: f64,
    pub max_image_bytes: usize,
    pub max_media_bytes: usize,
    pub max_image_pixels: u64,
    pub max_total_image_pixels: u64,
    pub max_live_bytes: u64,
    pub max_work: u64,
    pub max_classes: usize,
    pub max_cases: usize,
    pub max_case_chars: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_file_bytes: 64 << 20,
            max_json_depth: 64,
            max_tokens: 4_000_000,
            max_elements: 100_000,
            max_points_each: 20_000,
            max_points_total: 1_000_000,
            max_label_bytes: 1 << 20,
            max_id_bytes: 256,
            max_group_depth: 64,
            max_coord: 1_000_000.0,
            max_page_extent: 1_000_000.0,
            max_image_bytes: 16 << 20,
            max_media_bytes: 64 << 20,
            max_image_pixels: 16_777_216,
            max_total_image_pixels: 67_108_864,
            max_live_bytes: 512 << 20,
            max_work: 250_000_000,
            max_classes: 128,
            max_cases: 5,
            max_case_chars: 120,
        }
    }
}

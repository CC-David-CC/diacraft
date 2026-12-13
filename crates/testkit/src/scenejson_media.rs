//! Original generated one-pixel images and Base64 for scene reader tests.
#![allow(clippy::unwrap_used)]
pub fn png() -> Vec<u8> {
    let mut v = Vec::new();
    {
        let mut e = png::Encoder::new(&mut v, 1, 1);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&[30, 120, 210, 255]).unwrap();
    }
    v
}
pub fn jpeg() -> Vec<u8> {
    let mut v = vec![255, 216];
    fn segment(v: &mut Vec<u8>, marker: u8, data: &[u8]) {
        v.extend([255, marker]);
        v.extend(((data.len() + 2) as u16).to_be_bytes());
        v.extend(data);
    }
    let mut q = vec![0];
    q.extend([1; 64]);
    segment(&mut v, 219, &q);
    segment(&mut v, 192, &[8, 0, 1, 0, 1, 1, 1, 17, 0]);
    for table in [0, 16] {
        let mut h = vec![table, 1];
        h.extend([0; 15]);
        h.push(0);
        segment(&mut v, 196, &h);
    }
    segment(&mut v, 218, &[1, 1, 0, 0, 63, 0]);
    v.extend([63, 255, 217]);
    v
}
pub fn b64(bytes: &[u8]) -> String {
    const ALPHA: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let a = c[0];
        let b = c.get(1).copied().unwrap_or(0);
        let z = c.get(2).copied().unwrap_or(0);
        for n in [a >> 2, ((a & 3) << 4) | (b >> 4), ((b & 15) << 2) | (z >> 6), z & 63] {
            out.push(ALPHA[n as usize] as char);
        }
        if c.len() < 3 {
            out.pop();
            out.push('=');
        }
        if c.len() < 2 {
            let n = out.len();
            out.replace_range(n - 2..n - 1, "=");
        }
    }
    out
}

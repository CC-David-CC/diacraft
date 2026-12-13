//! Kani proofs of group K4 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! A header's sizes are the file's, so they may lie. These harnesses prove that the frame in device pixels (`frame_px`), worked out of the
//! header's frame, device and millimetre sizes, is finite and not empty whenever it is given, and is not given when the header says the device
//! is 0 millimetres on an axis.
//!
//! Out of reach here: `points` (the points of a poly record read inside it for every count and place). CBMC ran out of memory on a record of
//! 24 bytes and ran past 600 seconds on the one smaller retry of 16 bytes: the vector built from a symbolic count of points, each two
//! integers made `f64`, compared at a symbolic index.
use super::*;

/// A header whose frame, device and millimetre sizes are the numbers given (each a 32-bit integer of the file, as `read_header` reads them).
fn header_of(frame: [i32; 4], device: [i32; 2], millimeters: [i32; 2]) -> Header {
    Header {
        bounds: [0.0; 4],
        frame: frame.map(f64::from),
        device: device.map(f64::from),
        millimeters: millimeters.map(f64::from),
        handles: 0,
        next: 88,
    }
}

/// `frame_px` for **every** frame, device size and millimetre size (each a 32-bit integer, as the header holds them): never a panic, and a
/// frame it gives is four finite numbers whose right edge is right of the left and whose bottom is below the top.
#[kani::proof]
fn a_frame_in_pixels_is_finite_and_not_empty() {
    let h = header_of(kani::any(), kani::any(), kani::any());
    if let Some(f) = frame_px(&h) {
        assert!(f.iter().all(|v| v.is_finite()));
        assert!(f[2] > f[0] && f[3] > f[1]);
        kani::cover!(true, "a frame");
    } else {
        kani::cover!(true, "no frame");
    }
}

/// `frame_px` gives no frame for **every** frame and device size when the header says the device is 0 millimetres on an axis (the scale would
/// be a division by 0).
#[kani::proof]
fn a_frame_of_a_device_of_0_millimetres_on_an_axis_is_no_frame() {
    let mut millimeters: [i32; 2] = kani::any();
    let axis: bool = kani::any();
    millimeters[usize::from(axis)] = 0;
    let h = header_of(kani::any(), kani::any(), millimeters);
    assert!(frame_px(&h).is_none());
    kani::cover!(axis, "0 millimetres high");
    kani::cover!(!axis, "0 millimetres wide");
}

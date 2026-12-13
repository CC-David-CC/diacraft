//! Arbitrary JSON and mutations of an original valid scene.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data:&[u8]|diacraft_scenejson_fuzz::exercise_read(data));

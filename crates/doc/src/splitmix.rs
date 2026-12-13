//! SplitMix64, the public-domain generator behind the sketch's random shares and its seeds (`hand-drawn.md`).
//! It is here, in the lowest crate the renderer and the engine both use, so that a seed a
//! command writes and a wobble a frame draws come from one function.

/// SplitMix64 of `x`: all arithmetic wraps, so every input gives an answer, and the same one on every build.
#[must_use]
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::splitmix64;

    #[test]
    fn splitmix64_gives_the_published_outputs() {
        assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF, "the check of the function");
        assert_eq!(splitmix64(1), 0x910A_2DEC_8902_5CC1);
        assert_eq!(splitmix64(u64::MAX), 0xE4D9_7177_1B65_2C20, "the arithmetic wraps");
    }
}

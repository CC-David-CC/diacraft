//! Kani proofs of group K8 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! None for [`as_version_1_0`](super::as_version_1_0) (rank 55 of the survey): it is past Kani's reach at the survey's lengths (texts of 25, 26
//! and 28 bytes). With every byte free, the check of the text's UTF-8 runs past 600 s, ASCII or not; with only the first byte and the last two
//! free, and the text built around them as a `String`, CBMC runs out of memory.

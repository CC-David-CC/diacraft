//! Kani proofs of group K3 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! No harness here yet. The law of `merge_pairs` (the advances of the characters of an `EMR_EXTTEXTOUTW` string: nothing read past either
//! list, one advance per character, a surrogate pair's two advances added into one) is out of reach in 0.2.7: a harness over every list of
//! up to four code units and four advances, and its one smaller retry at three, both ran CBMC out of its 20 GB, the `f64` sum of the two
//! advances of a pair being the large part (the same shape without a sum, `plus::merge_positions`, proves in under a minute). The task
//! report names the way back (an integer form of the advances).

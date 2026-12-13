//! Kani proofs of this crate: the harnesses are in the kani_k* child modules beside the functions they prove (see the module notes there).
//! - `work/kani_k9.rs`: the work budget, by induction from any state that holds its law (what is spent never passes the budget; refused once,
//!   refused after; the counts charged sum to what is spent), through every charge, a part taken in and the work exhausted.
//! - `search/kani_k9.rs`: the numbers of the search's states (checked, never shared, and unpacked back both ways round) and the table of the bends
//!   two ways force, read by the ways and the signs of the numbers alone.
//! - `geom/kani_k9.rs`: the four ways, their indexes and opposites, the cost of a turn, a set of one way, and the sign with its dead band.
//! - `buckets/kani_k9.rs`: the bucket of a coordinate, for every number and cell, its bounds and its order.

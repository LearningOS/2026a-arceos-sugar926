//! Collection types for `axstd`.
//!
//! Re-exports what `alloc::collections` provides and adds a [`HashMap`]
//! backed by a simple chained hash table.

pub use alloc::collections::*;

mod hash_map;

pub use hash_map::HashMap;

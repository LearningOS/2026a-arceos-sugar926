use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

/// A small FNV-1a hasher used internally by [`HashMap`].
struct SimpleHasher {
    state: u64,
}

impl SimpleHasher {
    fn new() -> Self {
        Self {
            state: 0xcbf2_9ce4_8422_2325,
        }
    }
}

impl Hasher for SimpleHasher {
    fn finish(&self) -> u64 {
        self.state
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.state ^= b as u64;
            self.state = self.state.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

const INIT_BUCKETS: usize = 16;

/// A `no_std` hash map with separate chaining.
///
/// Only supports the subset of the `std::collections::HashMap` interface
/// that kernel applications commonly need.
pub struct HashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    /// Creates an empty `HashMap`.
    pub fn new() -> Self {
        Self {
            buckets: empty_buckets(INIT_BUCKETS),
            len: 0,
        }
    }

    /// Returns the number of elements in the map.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the map contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a reference to the value corresponding to the key.
    pub fn get(&self, key: &K) -> Option<&V> {
        let idx = self.bucket_index(key);
        self.buckets[idx]
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    /// Inserts a key-value pair into the map.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.len * 4 >= self.buckets.len() * 3 {
            self.grow();
        }
        let idx = self.bucket_index(&key);
        for (k, v) in self.buckets[idx].iter_mut() {
            if *k == key {
                return Some(core::mem::replace(v, value));
            }
        }
        self.buckets[idx].push((key, value));
        self.len += 1;
        None
    }

    /// Returns an iterator over all `(key, value)` pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets
            .iter()
            .flat_map(|bucket| bucket.iter().map(|(k, v)| (k, v)))
    }

    fn bucket_index(&self, key: &K) -> usize {
        hash_of(key) as usize & (self.buckets.len() - 1)
    }

    fn grow(&mut self) {
        let new_size = self.buckets.len() * 2;
        let old = core::mem::replace(&mut self.buckets, empty_buckets(new_size));
        let mask = new_size - 1;
        for bucket in old {
            for (k, v) in bucket {
                let idx = hash_of(&k) as usize & mask;
                self.buckets[idx].push((k, v));
            }
        }
    }
}

impl<K: Hash + Eq, V> Default for HashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = SimpleHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn empty_buckets<K, V>(n: usize) -> Vec<Vec<(K, V)>> {
    let mut buckets = Vec::with_capacity(n);
    for _ in 0..n {
        buckets.push(Vec::new());
    }
    buckets
}

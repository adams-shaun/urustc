//! Answers a pass keeps for whoever asks next, on any thread.
//!
//! An answer depends on its question alone, so it does not matter which
//! thread finds it first, nor whether two find it at once. Nothing but a
//! final answer goes in: another thread would take a provisional one for it.

use crate::names::FxMap;
use std::hash::Hash;
use std::sync::{PoisonError, RwLock};

pub struct Memo<K, V>(RwLock<FxMap<K, V>>);

impl<K, V> Default for Memo<K, V> {
    fn default() -> Self {
        Memo(RwLock::new(FxMap::default()))
    }
}

impl<K: Eq + Hash, V: Copy> Memo<K, V> {
    pub fn get(&self, key: &K) -> Option<V> {
        let known = self.0.read().unwrap_or_else(PoisonError::into_inner);
        known.get(key).copied()
    }

    pub fn insert(&self, key: K, answer: V) {
        let mut known = self.0.write().unwrap_or_else(PoisonError::into_inner);
        known.insert(key, answer);
    }
}

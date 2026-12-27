//! Answers a pass keeps for whoever asks next, on any thread.
//!
//! An answer depends on its question alone, so it does not matter which
//! thread finds it first, nor whether two find it at once. Nothing but a
//! final answer goes in: another thread would take a provisional one for it.

use crate::names::FxMap;
use std::hash::Hash;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};

pub struct Memo<K, V>(RwLock<FxMap<K, V>>);

impl<K, V> Default for Memo<K, V> {
    fn default() -> Self {
        Memo(RwLock::new(FxMap::default()))
    }
}

/// What a pass changes behind a shared reference, as a `RefCell` lets it.
/// Threads that share the pass's state only copy it: a thread may read it
/// again while it reads it, which waits forever if another waits to change
/// it. Borrowing it for a change within any other borrow waits forever too.
#[derive(Default)]
pub struct Shared<T>(RwLock<T>);

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        Shared(RwLock::new(value))
    }

    pub fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// [`Self::borrow_mut`], unless it is borrowed.
    pub fn try_borrow_mut(&self) -> Option<RwLockWriteGuard<'_, T>> {
        match self.0.try_write() {
            Ok(guard) => Some(guard),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }

    pub fn get(&self) -> T
    where
        T: Copy,
    {
        *self.borrow()
    }

    pub fn set(&self, value: T) {
        *self.borrow_mut() = value;
    }

    pub fn take(&self) -> T
    where
        T: Default,
    {
        std::mem::take(&mut self.borrow_mut())
    }

    pub fn into_inner(self) -> T {
        self.0.into_inner().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T: Clone> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared::new(self.borrow().clone())
    }
}

impl<K, V> Memo<K, V> {
    /// How many answers it has.
    pub fn len(&self) -> usize {
        self.0.read().unwrap_or_else(PoisonError::into_inner).len()
    }
}

/// The answers so far, kept apart from then on.
impl<K: Clone, V: Clone> Clone for Memo<K, V> {
    fn clone(&self) -> Self {
        let known = self.0.read().unwrap_or_else(PoisonError::into_inner);
        Memo(RwLock::new(known.clone()))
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

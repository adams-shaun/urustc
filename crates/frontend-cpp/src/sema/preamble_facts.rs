//! Context-free parts of a C++ preamble. One table belongs to one driver
//! configuration. Neither the key nor the result borrows a translation unit.
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TypeFact {
    pub base: u8,
    pub cv: u8,
    pub modifiers: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Key(u32);

impl Key {
    /// Each item is a nonzero keyword ID or None for a context-dependent
    /// specifier. Preserve order and repeats, including invalid combinations.
    #[inline]
    pub fn new(words: impl ExactSizeIterator<Item = Option<u8>>) -> Option<Self> {
        if !(1..=4).contains(&words.len()) {
            return None;
        }
        let mut key = 0;
        for word in words {
            let id = word?;
            if id == 0 {
                return None;
            }
            key = (key << 8) | u32::from(id);
        }
        Some(Self(key))
    }

    fn index(self) -> usize {
        (self.0.wrapping_mul(0x9e37_79b9) >> 24) as usize
    }
}

pub(crate) struct TypeFacts([AtomicU64; 256]);

impl Default for TypeFacts {
    fn default() -> Self {
        Self([const { AtomicU64::new(0) }; 256])
    }
}

impl TypeFacts {
    // A single atomic record contains the entire answer, with no other
    // memory to publish. A collision can cause a miss, never a false hit.
    #[inline]
    pub fn lookup(&self, key: Key) -> Option<TypeFact> {
        let entry = self.0[key.index()].load(Ordering::Relaxed);
        (entry as u32 == key.0).then_some(TypeFact {
            base: (entry >> 32) as u8,
            cv: (entry >> 40) as u8,
            modifiers: (entry >> 48) as u16,
        })
    }

    #[inline]
    pub fn remember(&self, key: Key, fact: TypeFact) {
        let entry = u64::from(key.0)
            | (u64::from(fact.base) << 32)
            | (u64::from(fact.cv) << 40)
            | (u64::from(fact.modifiers) << 48);
        self.0[key.index()].store(entry, Ordering::Relaxed);
    }
}

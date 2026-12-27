#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TypeFact {
    pub base: u8,
    pub cv: u8,
    pub modifiers: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Key(u32);

impl Key {
    pub fn new(_words: impl ExactSizeIterator<Item = Option<u8>>) -> Option<Self> {
        // TODO Reject sequences that cannot be represented exactly.
        None
    }
}

#[derive(Default)]
pub(crate) struct TypeFacts;

impl TypeFacts {
    pub fn lookup(&self, _key: Key) -> Option<TypeFact> {
        // TODO Return the complete fact only on an exact key match.
        None
    }

    pub fn remember(&self, _key: Key, _fact: TypeFact) {
        // TODO Store a successful answer in bounded per-invocation storage.
    }
}

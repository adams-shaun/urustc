use crate::preamble_facts::{Key, TypeFact, TypeFacts};

fn key(ids: &[u8]) -> Key {
    Key::new(ids.iter().copied().map(Some)).expect("portable specifiers")
}

fn fact(n: u16) -> TypeFact {
    TypeFact {
        base: n as u8,
        cv: (n >> 8) as u8,
        modifiers: n,
    }
}

#[test]
fn refuse_context_dependent_or_incomplete_keys() {
    assert_eq!(Key::new([].into_iter()), None);
    for words in [[Some(7), None], [None, Some(7)], [Some(7), Some(0)]] {
        assert_eq!(Key::new(words.into_iter()), None);
    }
    assert_eq!(Key::new([Some(1); 5].into_iter()), None);
    assert_eq!(Key::new([Some(0)].into_iter()), None);
}

#[test]
fn preserve_order_length_and_multiplicity() {
    let sequences: &[&[u8]] = &[&[1], &[1, 1], &[1, 2], &[2, 1], &[2, 1, 1], &[2, 1, 1, 3]];
    for (i, ids) in sequences.iter().enumerate() {
        assert_eq!(key(ids), key(ids));
        for prior in &sequences[..i] {
            assert_ne!(key(ids), key(prior));
        }
    }
}

#[test]
fn zero_is_a_valid_type_and_all_fields_round_trip() {
    let table = TypeFacts::default();
    let k = key(&[255, 255, 255, 255]);
    assert_eq!(table.lookup(k), None);
    for v in [0, 0xffff, 0x23f1, 0xa17c] {
        table.remember(k, fact(v));
        assert_eq!(table.lookup(k), Some(fact(v)));
    }
}

#[test]
fn independent_invocations_can_disagree() {
    let first = TypeFacts::default();
    let second = TypeFacts::default();
    let k = key(&[7, 3]);
    first.remember(k, fact(5));
    assert_eq!(second.lookup(k), None);
    second.remember(k, fact(9));
    assert_eq!(first.lookup(k), Some(fact(5)));
    assert_eq!(second.lookup(k), Some(fact(9)));
}

#[test]
fn eviction_never_substitutes_another_answer() {
    let table = TypeFacts::default();
    let query = |n: u16| key(&[1 + (n >> 7) as u8, 1 + (n & 127) as u8]);
    for n in 0..4096 {
        let k = query(n);
        assert_eq!(table.lookup(k), None);
        table.remember(k, fact(n));
        assert_eq!(table.lookup(k), Some(fact(n)));
    }
    for n in 0..4096 {
        if let Some(answer) = table.lookup(query(n)) {
            assert_eq!(answer, fact(n));
        }
    }
}

#[test]
fn repeated_clients_avoid_resolution_and_rebind_locally() {
    let table = TypeFacts::default();
    let mut calls = 0;
    for unit in 1..=8 {
        let k = key(&[9, 2, 2]);
        let answer = table.lookup(k).unwrap_or_else(|| {
            calls += 1;
            table.remember(k, fact(6));
            fact(6)
        });
        let local_types: [usize; 7] = std::array::from_fn(|i| unit * 10 + i);
        assert_eq!(local_types[answer.base as usize], unit * 10 + 6);
    }
    assert_eq!(calls, 1, "resolve the shared spelling once");
}

#[test]
fn bounded_table_can_be_shared() {
    fn shareable<T: Send + Sync>() {}
    shareable::<TypeFacts>();
    assert!(size_of::<TypeFacts>() <= 2048);
    assert!(size_of::<Key>() <= 4);
    assert!(!std::mem::needs_drop::<TypeFacts>());
}

#[test]
fn modifiers_are_independent_of_base_and_cv() {
    let table = TypeFacts::default();
    let k = key(&[9, 2, 2]);
    for modifiers in [0x8070, 0x0000, 0x12ff] {
        let f = TypeFact {
            base: 5,
            cv: 1,
            modifiers,
        };
        table.remember(k, f);
        assert_eq!(table.lookup(k), Some(f));
    }
}

use crate::declaration_match::{Token, matches_declaration};
use Token::{Name, Other, Simple};

const INT: u8 = 1;
const SEMI: u8 = 2;
const OPEN: u8 = 3;
const CLOSE: u8 = 4;
const STAR: u8 = 5;
const PLAN: &[u8] = &[INT, 0, OPEN, INT, STAR, CLOSE, SEMI];

#[test]
fn whole_prototype_without_reading_the_next_declaration() {
    let mut next = 0;
    let matched = matches_declaration(PLAN, 1, b"read", |i| {
        assert_eq!(i, next);
        next += 1;
        Ok::<_, ()>(if i == 1 {
            Name(b"read")
        } else {
            Simple(PLAN[i])
        })
    });
    assert_eq!(matched, Ok(true));
    assert_eq!(next, PLAN.len());
}

#[test]
fn reject_a_different_name_or_a_name_in_a_keyword_slot() {
    for bad in [Name(b"real"), Name(b"reader"), Simple(0), Other] {
        let mut input = [Simple(INT), bad].into_iter();
        assert_eq!(
            matches_declaration(PLAN, 1, b"read", |_| input.next().ok_or("overread")),
            Ok(false)
        );
        assert_eq!(input.len(), 0);
    }
    let result = matches_declaration(PLAN, 1, b"read", |i| {
        Ok::<_, ()>(match i {
            0 => Name(b"int"),
            _ => panic!("continued past a mismatch"),
        })
    });
    assert_eq!(result, Ok(false));
}

#[test]
fn no_partial_commit_on_a_changed_tail_or_end_of_file() {
    for tail in [Simple(11), Other, Name(b"read")] {
        let mut last = Some(tail);
        let result = matches_declaration(PLAN, 1, b"read", |i| {
            Ok::<_, ()>(match i {
                1 => Name(b"read"),
                6 => last.take().unwrap(),
                _ => Simple(PLAN[i]),
            })
        });
        assert_eq!(result, Ok(false));
        assert!(last.is_none());
    }
}

#[test]
fn preserve_the_first_input_error() {
    for fail in 0..PLAN.len() {
        let result = matches_declaration(PLAN, 1, b"read", |i| {
            assert!(i <= fail);
            if i == fail {
                return Err(i);
            }
            Ok(if i == 1 {
                Name(b"read")
            } else {
                Simple(PLAN[i])
            })
        });
        assert_eq!(result, Err(fail));
    }
}

#[test]
fn malformed_name_metadata_never_demands_a_token() {
    for (plan, slot, spelling) in [
        (PLAN, PLAN.len(), b"x".as_slice()),
        (PLAN, 1, b""),
        (&[], 0, b"x"),
    ] {
        let result = matches_declaration(plan, slot, spelling, |_| Err("unnecessary demand"));
        assert_eq!(result, Ok(false));
    }
}

#[test]
fn resume_after_a_changed_middle_declaration() {
    // Model the caller. Only the matching path can skip an ordinary parse.
    let mut reused = Vec::new();
    for (pos, ty) in [INT, 9, INT].into_iter().enumerate() {
        let spelling = [b'a' + pos as u8];
        let mut input = [Simple(ty), Name(&spelling), Simple(SEMI)].into_iter();
        let matched = matches_declaration(&[INT, 0, SEMI], 1, &spelling, |_| {
            input.next().ok_or("overread")
        })
        .unwrap();
        if matched {
            reused.push(pos);
        }
    }
    assert_eq!(reused, vec![0, 2]);
}

#[test]
fn two_specifiers_move_the_name_slot() {
    let plan = [9, INT, 42, SEMI];
    let tokens = [Simple(9), Simple(INT), Name(b"count"), Simple(SEMI)];
    let mut input = tokens.into_iter();
    let hit = matches_declaration(&plan, 2, b"count", |_| input.next().ok_or("overread"));
    assert_eq!(hit, Ok(true));
    assert_eq!(input.len(), 0);
}

//! Match one already parsed, lookup-independent declaration. The producer
//! includes its final semicolon. Peeking must never consume input.
pub(crate) enum Token<'a, K> {
    Simple(K),
    Name(&'a [u8]),
    Other,
}

#[inline]
pub(crate) fn matches_declaration<'a, K: Copy + Eq, E>(
    kinds: &[K],
    name_at: usize,
    spelling: &[u8],
    mut peek: impl FnMut(usize) -> Result<Token<'a, K>, E>,
) -> Result<bool, E> {
    if name_at >= kinds.len() || spelling.is_empty() {
        return Ok(false);
    }
    for (offset, &kind) in kinds.iter().enumerate() {
        let matched = match peek(offset)? {
            Token::Simple(k) => offset != name_at && k == kind,
            Token::Name(s) => offset == name_at && s == spelling,
            Token::Other => false,
        };
        if !matched {
            return Ok(false);
        }
    }
    Ok(true)
}

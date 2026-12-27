pub(crate) enum Token<'a, K> {
    Simple(K),
    Name(&'a [u8]),
    Other,
}

pub(crate) fn matches_declaration<'a, K: Copy + Eq, E>(
    _kinds: &[K],
    _name_at: usize,
    _spelling: &[u8],
    _peek: impl FnMut(usize) -> Result<Token<'a, K>, E>,
) -> Result<bool, E> {
    // TODO Validate the entire declaration without advancing the parser.
    Ok(false)
}

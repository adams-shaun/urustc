//! Reuse ordinary, unexpanded source tokens across C++ inputs. Each inclusion
//! still opens its own source, runs the directives and interns identifiers in
//! its own table. No locations, macro bindings or arena handles cross inputs.
use crate::pp_lexer_h::{DirectiveContext, PPLexer, PPLexerOptions};
use crate::pp_token_h::{LexedPPToken, PPTokenKind};
use crate::source_buffer_h::{SourceBuffer, SourceFailure};
use crate::source_files_h::FileIdentity;
use crate::translation_reader_h::SourceChar;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy)]
struct Word {
    start: u32,
    begin: u32,
    end: u32,
    kind: PPTokenKind,
    punctuator: u8,
    spelling: u8,
    space: u8,
}

#[derive(Default)]
pub struct HeaderCache(Mutex<Headers>);

#[derive(Default)]
struct Headers {
    files: HashMap<(u64, u64), Entry>,
    reserved: usize,
}

struct Entry {
    image: Vec<u8>,
    mode: [u8; 17],
    words: Arc<OnceLock<Vec<Word>>>,
}

pub(crate) struct Cursor {
    words: Arc<OnceLock<Vec<Word>>>,
    recording: Option<Vec<Word>>,
    next: usize,
}

impl HeaderCache {
    fn open(
        &self,
        id: &FileIdentity,
        source: &SourceBuffer,
        opt: &PPLexerOptions<'_>,
    ) -> Option<Box<Cursor>> {
        let data = source.data();
        let tr = source.translation();
        let mode = [
            opt.cxx_edition,
            opt.c_edition as u8,
            opt.line_comments as u8,
            opt.unicode_literal_prefixes as u8,
            opt.digraphs as u8,
            opt.binary_exponents as u8,
            opt.digit_separators as u8,
            opt.conditional_escapes as u8,
            opt.gnu_escapes as u8,
            opt.dollar_identifiers as u8,
            opt.keyword_macros as u8,
            opt.legacy_comment_bytes as u8,
            opt.lone_quotes as u8,
            opt.crlf_splices as u8,
            tr.trigraphs as u8,
            tr.c_line_endings as u8,
            tr.spaced_splices as u8,
        ];
        let key = (id.device, id.inode);
        let mut headers = self.0.lock().ok()?;
        if let Some(entry) = headers.files.get(&key) {
            if entry.mode != mode || entry.image != data {
                return None;
            }
            entry.words.get()?;
            return Some(Box::new(Cursor {
                words: entry.words.clone(),
                recording: None,
                next: 0,
            }));
        }
        // Limit both the images and the token storage. A dense file can
        // exhaust its reservation; the ordinary scanner handles the tail.
        let capacity = data.len() / 3;
        let bytes = data
            .len()
            .checked_add(capacity.checked_mul(size_of::<Word>())?)?;
        if data.len() < 128 || bytes > (16 << 20) - headers.reserved {
            return None;
        }
        let mut image = Vec::new();
        let mut recording = Vec::new();
        headers.files.try_reserve(1).ok()?;
        image.try_reserve_exact(data.len()).ok()?;
        recording.try_reserve_exact(capacity).ok()?;
        image.extend_from_slice(data);
        let words = Arc::new(OnceLock::new());
        headers.files.insert(
            key,
            Entry {
                image,
                mode,
                words: words.clone(),
            },
        );
        headers.reserved += bytes;
        Some(Box::new(Cursor {
            words,
            recording: Some(recording),
            next: 0,
        }))
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        if let Some(words) = self.recording.take() {
            let _ = self.words.set(words);
        }
    }
}

impl Cursor {
    fn lookup(&mut self, start: u32) -> Option<Word> {
        // Earlier conditionals may have skipped a different set of lines.
        let words = self.words.get()?;
        while let Some(word) = words.get(self.next) {
            if word.start > start {
                return None;
            }
            self.next += 1;
            if word.start == start {
                return Some(*word);
            }
        }
        None
    }
}

impl PPLexer<'_, '_> {
    pub fn attach_header(
        &mut self,
        cache: &HeaderCache,
        id: &FileIdentity,
        opt: &PPLexerOptions<'_>,
    ) {
        self.header_ = cache.open(id, self.source_, opt);
    }

    #[inline(always)]
    pub fn next_source_token(&mut self) -> Result<(u8, LexedPPToken<'_>), SourceFailure> {
        if self.header_.is_some()
            && self.context_.get() == DirectiveContext::Other
            && self.macro_spelling_.is_none()
        {
            return self.header_token();
        }
        Ok((self.skip_space()?, self.next_lexed()?))
    }

    #[inline(never)]
    fn header_token(&mut self) -> Result<(u8, LexedPPToken<'_>), SourceFailure> {
        let start = self.cur_.begin;
        let cursor = self.header_.as_mut().unwrap();
        if let Some(word) = cursor.lookup(start) {
            self.cur_ = SourceChar {
                code_point: self.reader_.bytes_[word.end as usize] as i32,
                begin: word.end,
                end: word.end + 1,
            };
            self.token_begin_ = word.begin;
            self.token_end_ = word.end;
            self.clean_end_ = word.end;
            self.dirty_ = false;
            *self.token_.spelling_flags_mut() = word.spelling;
            return Ok((word.space, self.finish(word.kind, word.punctuator)));
        }
        if cursor.recording.is_none() {
            return Ok((self.skip_space()?, self.next_lexed()?));
        }
        let space = self.skip_space()?;
        let lexed = self.next_lexed()?;
        let (kind, punctuator, spelling) = (lexed.kind, lexed.punctuator, lexed.spelling_flags);
        if lexed.bytes().is_empty() {
            return Ok((space, self.finish_empty(kind)));
        }
        // Keep only tokens whose spelling and lookahead can both be read
        // directly from this image. Translated characters take the slow path.
        if !self.dirty_
            && (PPTokenKind::Identifier.0..=PPTokenKind::NonWhitespaceCharacter.0).contains(&kind.0)
            && self.clean_end_ == self.token_end_
            && self.cur_.begin == self.token_end_
            && self.cur_.end == self.token_end_ + 1
            && self.cur_.code_point == self.reader_.bytes_[self.token_end_ as usize] as i32
        {
            let words = self.header_.as_mut().unwrap().recording.as_mut().unwrap();
            if words.len() < words.capacity() {
                words.push(Word {
                    start,
                    begin: self.token_begin_,
                    end: self.token_end_,
                    kind,
                    punctuator,
                    spelling,
                    space,
                });
            }
        }
        Ok((space, self.finish(kind, punctuator)))
    }
}

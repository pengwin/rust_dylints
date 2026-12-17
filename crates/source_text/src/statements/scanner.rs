use std::iter::Peekable;
use std::str::Chars;

/// Walks source text and yields only the characters which are code: comments, string literals
/// and character literals are skipped (a literal is yielded as one `"`).
pub struct Scanner<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> Scanner<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars().peekable(),
        }
    }

    fn skip_line_comment(&mut self) {
        for next in self.chars.by_ref() {
            if next == '\n' {
                break;
            }
        }
    }

    fn skip_block_comment(&mut self) {
        let mut depth = 1_usize;
        while depth > 0 {
            match (self.chars.next(), self.chars.peek().copied()) {
                (Some('*'), Some('/')) => {
                    self.chars.next();
                    depth -= 1;
                }
                (Some('/'), Some('*')) => {
                    self.chars.next();
                    depth += 1;
                }
                (None, _) => break,
                _ => {}
            }
        }
    }

    fn skip_string(&mut self) {
        while let Some(next) = self.chars.next() {
            match next {
                '\\' => {
                    self.chars.next();
                }
                '"' => break,
                _ => {}
            }
        }
    }

    /// Skips `'x'` and `'\n'`; a lifetime (`'a`) has no closing quote and is left alone.
    fn skip_char_literal(&mut self) {
        let mut ahead = self.chars.clone();
        let closes = match ahead.next() {
            Some('\\') => {
                ahead.next();
                ahead.by_ref().take(8).any(|next| next == '\'')
            }
            Some(_) => ahead.next() == Some('\''),
            None => false,
        };
        if closes {
            self.chars = ahead;
        }
    }
}

impl Iterator for Scanner<'_> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            let current = self.chars.next()?;
            match (current, self.chars.peek().copied()) {
                ('/', Some('/')) => self.skip_line_comment(),
                ('/', Some('*')) => {
                    self.chars.next();
                    self.skip_block_comment();
                }
                ('"', _) => {
                    self.skip_string();
                    return Some('"');
                }
                ('\'', _) => {
                    self.skip_char_literal();
                    return Some('"');
                }
                _ => return Some(current),
            }
        }
    }
}

use super::scanner::Scanner;

/// Counts the outermost statements of one function body while its code characters go by.
#[derive(Default)]
struct Counter {
    /// Nesting of `{`, `(` and `[`, counted from the opening brace of the body.
    depth: usize,
    statements: usize,
    /// Code was seen since the last statement ended.
    pending: bool,
    /// The last thing at body level was a `{ .. }` block, already counted as a statement.
    after_block: bool,
}

impl Counter {
    /// Feeds one code character; the total once the body closes.
    fn feed(&mut self, current: char) -> Option<usize> {
        match current {
            '{' if self.depth == 0 => self.depth = 1,
            _ if self.depth == 0 => {}
            '{' | '(' | '[' => {
                if self.depth == 1 {
                    self.start_code();
                }
                self.depth += 1;
            }
            '}' | ')' | ']' => {
                self.depth -= 1;
                if self.depth == 0 {
                    return Some(self.statements + usize::from(self.pending));
                }
                if self.depth == 1 && current == '}' {
                    self.statements += 1;
                    self.pending = false;
                    self.after_block = true;
                }
            }
            _ if self.depth > 1 || current.is_whitespace() => {}
            ';' if self.after_block => self.after_block = false,
            ';' => {
                self.statements += 1;
                self.pending = false;
            }
            '.' | '?' if self.after_block => {
                // `match x { .. }.await?`: the block was not the end of its statement.
                self.statements -= 1;
                self.start_code();
            }
            _ => self.start_code(),
        }
        None
    }

    const fn start_code(&mut self) {
        self.pending = true;
        self.after_block = false;
    }
}

/// Number of statements in the body of the function whose source text is given, counting a
/// trailing expression as one. `None` when the text has no `{ .. }` body.
///
/// Only the outermost statements count: `run(|| { a(); b(); })` is one statement. A `{ .. }`
/// block at body level ends its statement unless `.` or `?` follows, so `if a { b() } else { c() }`
/// counts as two: the count never comes out lower than what was written.
#[must_use]
pub fn body_statement_count(function: &str) -> Option<usize> {
    let mut counter = Counter::default();
    Scanner::new(function).find_map(|current| counter.feed(current))
}

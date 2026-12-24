use core::error;
use core::fmt;

/// A date or time pattern in the syntax of [UTS #35], such as `M/d/yy` or
/// `'kl'. HH.mm`.
///
/// [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Format_Patterns
///
/// # Examples
///
/// ```
/// use koine::dates::{Pattern, Token};
///
/// let pattern = Pattern::new("d 'de' MMMM");
/// let tokens = pattern.tokens().collect::<Vec<_>>();
///
/// assert_eq!(tokens, [
///     Token::Field { letter: 'd', count: 1 },
///     Token::Literal(" "),
///     Token::Literal("de"),
///     Token::Literal(" "),
///     Token::Field { letter: 'M', count: 4 },
/// ]);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pattern<'a> {
    pattern: &'a str,
}

impl fmt::Debug for Pattern<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Pattern").field(&self.pattern).finish()
    }
}

impl<'a> Pattern<'a> {
    /// Wrap a pattern string, such as one from
    /// [`Locale::date_pattern`][crate::Locale::date_pattern].
    pub const fn new(pattern: &'a str) -> Self {
        Self { pattern }
    }

    /// The pattern string.
    pub const fn as_str(&self) -> &'a str {
        self.pattern
    }

    /// Iterate over the fields and literals of the pattern.
    ///
    /// A quote left open runs to the end of the pattern.
    pub fn tokens(&self) -> Tokens<'a> {
        Tokens {
            rest: self.pattern,
            quoted: false,
        }
    }
}

impl fmt::Display for Pattern<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pattern)
    }
}

/// A part of a [`Pattern`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Token<'a> {
    /// Literal text, without the quotes around it. Text with a quote in it
    /// comes in several tokens.
    Literal(&'a str),
    /// A field: a letter repeated `count` times, such as `MM`.
    Field {
        /// The letter.
        letter: char,
        /// How many times it is repeated.
        count: usize,
    },
}

/// The iterator returned by [`Pattern::tokens`].
#[derive(Debug, Clone)]
pub struct Tokens<'a> {
    rest: &'a str,
    quoted: bool,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            let first = self.rest.chars().next()?;

            if let Some(rest) = self.rest.strip_prefix('\'') {
                // A doubled quote is a quote, inside quotes or not.
                if let Some(rest) = rest.strip_prefix('\'') {
                    self.rest = rest;
                    return Some(Token::Literal("'"));
                }

                self.rest = rest;
                self.quoted = !self.quoted;
                continue;
            }

            if self.quoted {
                let end = self.rest.find('\'').unwrap_or(self.rest.len());
                return Some(Token::Literal(take(&mut self.rest, end)));
            }

            if first.is_ascii_alphabetic() {
                let end = self
                    .rest
                    .find(|c: char| c != first)
                    .unwrap_or(self.rest.len());
                // The field is ASCII, so its length in bytes is its count.
                let count = take(&mut self.rest, end).len();
                return Some(Token::Field {
                    letter: first,
                    count,
                });
            }

            let end = self
                .rest
                .find(|c: char| c == '\'' || c.is_ascii_alphabetic())
                .unwrap_or(self.rest.len());
            return Some(Token::Literal(take(&mut self.rest, end)));
        }
    }
}

/// Split off the first `len` bytes of `rest`, or all of it if `len` is not a
/// boundary in it.
fn take<'a>(rest: &mut &'a str, len: usize) -> &'a str {
    let current: &'a str = rest;
    let (head, tail) = current.split_at_checked(len).unwrap_or((current, ""));
    *rest = tail;
    head
}

/// An error formatting with a [`Pattern`].
#[derive(Debug)]
pub struct Error {
    pub(super) kind: ErrorKind,
}

#[derive(Debug)]
#[cfg_attr(not(feature = "jiff"), allow(dead_code))]
pub(super) enum ErrorKind {
    Unsupported {
        letter: char,
        count: usize,
    },
    Missing {
        letter: char,
        count: usize,
        needs: Needs,
    },
}

#[derive(Debug)]
#[cfg_attr(not(feature = "jiff"), allow(dead_code))]
pub(super) enum Needs {
    Date,
    Time,
}

fn field(f: &mut fmt::Formatter<'_>, letter: char, count: usize) -> fmt::Result {
    for _ in 0..count {
        write!(f, "{letter}")?;
    }

    Ok(())
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::Unsupported { letter, count } => {
                write!(f, "unsupported pattern field `")?;
                field(f, *letter, *count)?;
                write!(f, "`")
            }
            ErrorKind::Missing {
                letter,
                count,
                needs,
            } => {
                write!(f, "pattern field `")?;
                field(f, *letter, *count)?;

                match needs {
                    Needs::Date => write!(f, "` needs a date"),
                    Needs::Time => write!(f, "` needs a time"),
                }
            }
        }
    }
}

impl error::Error for Error {}

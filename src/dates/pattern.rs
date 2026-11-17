use core::error;
use core::fmt;

/// A date or time pattern in the syntax of [UTS #35], such as `M/d/yy` or
/// `'kl'. HH.mm`.
///
/// [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Format_Patterns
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pattern<'a>(&'a str);

impl<'a> Pattern<'a> {
    /// Wrap a pattern string, such as one from
    /// [`Locale::date_pattern`][crate::Locale::date_pattern].
    pub const fn new(pattern: &'a str) -> Self {
        Self(pattern)
    }

    /// The pattern string.
    pub const fn as_str(&self) -> &'a str {
        self.0
    }

    /// Iterate over the fields and literals of the pattern.
    ///
    /// A quote left open runs to the end of the pattern.
    pub fn tokens(&self) -> Tokens<'a> {
        Tokens {
            rest: self.0,
            quoted: false,
        }
    }
}

impl fmt::Display for Pattern<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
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

            if self.quoted {
                let Some(end) = self.rest.find('\'') else {
                    let len = self.rest.len();
                    return Some(Token::Literal(take(&mut self.rest, len, 0)));
                };

                if end > 0 {
                    return Some(Token::Literal(take(&mut self.rest, end, 0)));
                }

                if self.rest[1..].starts_with('\'') {
                    return Some(Token::Literal(take(&mut self.rest, 1, 1)));
                }

                self.rest = &self.rest[1..];
                self.quoted = false;
                continue;
            }

            if first == '\'' {
                if self.rest[1..].starts_with('\'') {
                    return Some(Token::Literal(take(&mut self.rest, 1, 1)));
                }

                self.rest = &self.rest[1..];
                self.quoted = true;
                continue;
            }

            if first.is_ascii_alphabetic() {
                let count = self.rest.chars().take_while(|c| *c == first).count();
                self.rest = &self.rest[count..];
                return Some(Token::Field {
                    letter: first,
                    count,
                });
            }

            let end = self
                .rest
                .find(|c: char| c == '\'' || c.is_ascii_alphabetic())
                .unwrap_or(self.rest.len());
            return Some(Token::Literal(take(&mut self.rest, end, 0)));
        }
    }
}

/// Split off `len` bytes of `rest` and skip `skip` more.
fn take<'a>(rest: &mut &'a str, len: usize, skip: usize) -> &'a str {
    let head = &rest[..len];
    *rest = &rest[len + skip..];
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

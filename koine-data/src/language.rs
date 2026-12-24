//! ISO 639-3 languages.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

use crate::phf;

#[rustfmt::skip]
mod generated;

/// The scope of a language.
///
/// # Examples
///
/// ```
/// use koine_data::language::{self, Scope};
///
/// assert_eq!(language::by_id("deu").unwrap().scope(), Scope::Individual);
/// assert_eq!(language::by_id("zho").unwrap().scope(), Scope::Macrolanguage);
/// assert_eq!(language::by_id("und").unwrap().scope(), Scope::Special);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scope {
    /// An individual language.
    Individual,
    /// A macrolanguage.
    Macrolanguage,
    /// A special code.
    Special,
}

/// The type of a language.
///
/// # Examples
///
/// ```
/// use koine_data::language::{self, Type};
///
/// assert_eq!(language::by_id("deu").unwrap().ty(), Type::Living);
/// assert_eq!(language::by_id("epo").unwrap().ty(), Type::Constructed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Type {
    /// A living language.
    Living,
    /// An extinct language.
    Extinct,
    /// A historical language.
    Historical,
    /// A constructed language.
    Constructed,
    /// A special code.
    Special,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    id: &'static str,
    part2b: Option<&'static str>,
    part2t: Option<&'static str>,
    part1: Option<&'static str>,
    scope: Scope,
    ty: Type,
    name: &'static str,
    comment: Option<&'static str>,
}

/// A language.
///
/// # Examples
///
/// ```
/// let german = koine_data::language::by_id("deu").unwrap();
/// assert_eq!(german.name(), "German");
/// assert_eq!(german.part1(), Some("de"));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The ISO 639-3 code, 3 lowercase letters.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine_data::language::by_part1("de").unwrap();
    /// assert_eq!(german.id(), "deu");
    /// ```
    #[inline]
    pub fn id(&self) -> &'static str {
        self.row.id
    }

    /// The ISO 639-2/B code.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine_data::language::by_id("deu").unwrap();
    /// assert_eq!(german.part2b(), Some("ger"));
    /// ```
    #[inline]
    pub fn part2b(&self) -> Option<&'static str> {
        self.row.part2b
    }

    /// The ISO 639-2/T code.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine_data::language::by_id("deu").unwrap();
    /// assert_eq!(german.part2t(), Some("deu"));
    /// ```
    #[inline]
    pub fn part2t(&self) -> Option<&'static str> {
        self.row.part2t
    }

    /// The ISO 639-1 code, 2 lowercase letters.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine_data::language::by_id("deu").unwrap();
    /// assert_eq!(german.part1(), Some("de"));
    ///
    /// let cantonese = koine_data::language::by_id("yue").unwrap();
    /// assert_eq!(cantonese.part1(), None);
    /// ```
    #[inline]
    pub fn part1(&self) -> Option<&'static str> {
        self.row.part1
    }

    /// The scope.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::language::Scope;
    ///
    /// let chinese = koine_data::language::by_id("zho").unwrap();
    /// assert_eq!(chinese.scope(), Scope::Macrolanguage);
    /// ```
    #[inline]
    pub fn scope(&self) -> Scope {
        self.row.scope
    }

    /// The type.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::language::Type;
    ///
    /// let esperanto = koine_data::language::by_id("epo").unwrap();
    /// assert_eq!(esperanto.ty(), Type::Constructed);
    /// ```
    #[inline]
    pub fn ty(&self) -> Type {
        self.row.ty
    }

    /// The English reference name.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine_data::language::by_id("deu").unwrap();
    /// assert_eq!(german.name(), "German");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.row.name
    }

    /// A comment.
    ///
    /// # Examples
    ///
    /// ```
    /// let serbo_croatian = koine_data::language::by_id("hbs").unwrap();
    /// assert!(serbo_croatian.comment().is_some());
    ///
    /// let german = koine_data::language::by_id("deu").unwrap();
    /// assert_eq!(german.comment(), None);
    /// ```
    #[inline]
    pub fn comment(&self) -> Option<&'static str> {
        self.row.comment
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("id", &self.row.id)
            .field("part2b", &self.row.part2b)
            .field("part2t", &self.row.part2t)
            .field("part1", &self.row.part1)
            .field("scope", &self.row.scope)
            .field("ty", &self.row.ty)
            .field("name", &self.row.name)
            .field("comment", &self.row.comment)
            .finish()
    }
}

const fn find(id: &[u8]) -> Option<Entry> {
    let Some(position) = generated::BY_ID.find_code(&[id]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(row) if phf::eq(row.id.as_bytes(), id) => Some(Entry { row }),
        _ => None,
    }
}

/// Every language, ordered by [`Entry::id`].
///
/// # Examples
///
/// ```
/// use koine_data::language;
///
/// assert!(language::entries().is_sorted_by_key(|e| e.id()));
/// assert!(language::entries().any(|e| e.id() == "swe"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
}

/// Whether `id` is the [`Entry::id`] of a language: 3 lowercase letters.
///
/// # Examples
///
/// ```
/// use koine_data::language;
///
/// assert!(language::is_valid_id(b"swe"));
/// assert!(!language::is_valid_id(b"SWE"));
/// assert!(!language::is_valid_id(b"sv"));
/// ```
pub const fn is_valid_id(id: &[u8]) -> bool {
    find(id).is_some()
}

/// The language with the given [`Entry::id`], in lowercase.
///
/// # Examples
///
/// ```
/// use koine_data::language::{self, Scope, Type};
///
/// let swedish = language::by_id("swe").unwrap();
/// assert_eq!(swedish.name(), "Swedish");
/// assert_eq!(swedish.part1(), Some("sv"));
/// assert_eq!(swedish.scope(), Scope::Individual);
/// assert_eq!(swedish.ty(), Type::Living);
///
/// assert_eq!(language::by_id("zzz"), None);
/// ```
pub fn by_id(id: &str) -> Option<Entry> {
    find(id.as_bytes())
}

/// The language with the given [`Entry::part1`], in lowercase.
///
/// # Examples
///
/// ```
/// use koine_data::language;
///
/// assert_eq!(language::by_part1("sv").unwrap().id(), "swe");
/// assert_eq!(language::by_part1("zz"), None);
/// ```
pub fn by_part1(part1: &str) -> Option<Entry> {
    let position = generated::BY_PART1.find_code(&[part1.as_bytes()])?;

    generated::ENTRIES
        .get(position)
        .map(|row| Entry { row })
        .filter(|e| e.part1() == Some(part1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every code of letters of either case, against a scan of the table.
    #[test]
    fn finds_exactly_the_table() {
        let mut ids = 0;

        for n in 0..26_u32.pow(3) {
            let code = [n / 676, n / 26 % 26, n % 26].map(|n| b'a' + n as u8);
            let id = str::from_utf8(&code).unwrap();
            let found = by_id(id);
            let expected = generated::ENTRIES.binary_search_by_key(&id, |row| row.id);
            assert_eq!(
                found,
                expected.ok().map(|i| Entry {
                    row: &generated::ENTRIES[i],
                }),
                "{id}"
            );
            assert_eq!(is_valid_id(&code), found.is_some(), "{id}");
            assert!(!is_valid_id(&code.map(|b| b.to_ascii_uppercase())), "{id}");
            ids += usize::from(found.is_some());

            let part1 = id.get(1..).unwrap();
            let expected = entries().find(|e| e.part1() == Some(part1));

            // Once for each first letter would be slow, and no different.
            if n < 676 {
                assert_eq!(by_part1(part1), expected, "{part1}");
            }
        }

        assert_eq!(ids, entries().len());

        for id in [
            "",
            "e",
            "en",
            "english",
            "e1",
            "\0\0\0",
            "abcdefghijklm",
            "é",
        ] {
            assert!(!is_valid_id(id.as_bytes()), "{id}");
            assert_eq!(by_id(id), None, "{id}");
        }
    }
}

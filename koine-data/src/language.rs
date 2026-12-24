//! ISO 639-3 languages.

use crate::phf;

#[rustfmt::skip]
mod generated;

/// The scope of a language.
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

/// A language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The ISO 639-3 code, 3 lowercase letters.
    pub id: &'static str,
    /// The ISO 639-2/B code.
    pub part2b: Option<&'static str>,
    /// The ISO 639-2/T code.
    pub part2t: Option<&'static str>,
    /// The ISO 639-1 code, 2 lowercase letters.
    pub part1: Option<&'static str>,
    /// The ISO 3166-1 alpha-2 code of a country whose flag can stand for the
    /// language.
    pub flag: Option<&'static str>,
    /// The scope.
    pub scope: Scope,
    /// The type.
    pub ty: Type,
    /// The English reference name.
    pub name: &'static str,
    /// A comment.
    pub comment: Option<&'static str>,
}

const fn find(id: &[u8]) -> Option<&'static Entry> {
    let Some(position) = generated::BY_ID.find_code(&[id]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(entry) if phf::eq(entry.id.as_bytes(), id) => Some(entry),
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
/// assert!(language::entries().is_sorted_by_key(|e| e.id));
/// assert!(language::entries().iter().any(|e| e.id == "swe"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
}

/// Every distinct [`Entry::flag`], in alphabetical order.
///
/// # Examples
///
/// ```
/// use koine_data::language;
///
/// assert!(language::flags().contains(&"SE"));
/// assert!(language::flags().is_sorted());
/// ```
pub fn flags() -> &'static [&'static str] {
    generated::FLAGS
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
/// assert_eq!(swedish.name, "Swedish");
/// assert_eq!(swedish.part1, Some("sv"));
/// assert_eq!(swedish.scope, Scope::Individual);
/// assert_eq!(swedish.ty, Type::Living);
///
/// assert_eq!(language::by_id("zzz"), None);
/// ```
pub fn by_id(id: &str) -> Option<&'static Entry> {
    find(id.as_bytes())
}

/// The language with the given [`Entry::part1`], in lowercase.
///
/// # Examples
///
/// ```
/// use koine_data::language;
///
/// assert_eq!(language::by_part1("sv").unwrap().id, "swe");
/// assert_eq!(language::by_part1("zz"), None);
/// ```
pub fn by_part1(part1: &str) -> Option<&'static Entry> {
    let position = generated::BY_PART1.find_code(&[part1.as_bytes()])?;

    generated::ENTRIES
        .get(position)
        .filter(|e| e.part1 == Some(part1))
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
            let expected = entries().binary_search_by_key(&id, |e| e.id);
            assert_eq!(found, expected.ok().map(|i| &entries()[i]), "{id}");
            assert_eq!(is_valid_id(&code), found.is_some(), "{id}");
            assert!(!is_valid_id(&code.map(|b| b.to_ascii_uppercase())), "{id}");
            ids += usize::from(found.is_some());

            let part1 = id.get(1..).unwrap();
            let expected = entries().iter().find(|e| e.part1 == Some(part1));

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

    #[test]
    fn flags_are_those_of_the_entries() {
        for entry in entries() {
            assert!(
                entry.flag.is_none_or(|flag| flags().contains(&flag)),
                "{entry:?}"
            );
        }

        for flag in flags() {
            assert!(entries().iter().any(|e| e.flag == Some(flag)), "{flag}");
        }
    }
}

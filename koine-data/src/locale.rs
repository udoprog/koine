//! The language and region combinations of CLDR's locales.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

#[rustfmt::skip]
mod generated;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    language: &'static str,
    region: &'static str,
}

/// A language and region.
///
/// # Examples
///
/// ```
/// let entry = koine_data::locale::by_language("swe").next().unwrap();
/// assert_eq!(entry.language(), "swe");
/// assert_eq!(entry.region(), "AX");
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
    /// let entry = koine_data::locale::by_language("swe").next().unwrap();
    /// assert_eq!(entry.language(), "swe");
    /// ```
    #[inline]
    pub fn language(&self) -> &'static str {
        self.row.language
    }

    /// The code of the region, 2 uppercase letters or 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine_data::locale::by_language("swe").next().unwrap();
    /// assert_eq!(entry.region(), "AX");
    /// ```
    #[inline]
    pub fn region(&self) -> &'static str {
        self.row.region
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("language", &self.row.language)
            .field("region", &self.row.region)
            .finish()
    }
}

/// Every combination, ordered by language and then region.
///
/// # Examples
///
/// ```
/// use koine_data::locale;
///
/// assert!(locale::entries().is_sorted_by_key(|e| (e.language(), e.region())));
/// assert!(locale::entries().any(|e| e.language() == "spa" && e.region() == "419"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
}

/// The locales of the language with the given ISO 639-3 code, in lowercase,
/// ordered by [`Entry::region`].
///
/// # Examples
///
/// ```
/// use koine_data::locale;
///
/// assert!(locale::by_language("por").any(|e| e.region() == "BR"));
/// assert_eq!(locale::by_language("zzz").len(), 0);
/// ```
pub fn by_language(language: &str) -> impl ExactSizeIterator<Item = Entry> + use<> {
    let start = generated::ENTRIES.partition_point(|row| row.language < language);
    let rest = generated::ENTRIES.get(start..).unwrap_or_default();
    let len = rest.partition_point(|row| row.language == language);
    let rows = rest.get(..len).unwrap_or_default();
    rows.iter().map(|row| Entry { row })
}

/// Whether the [`Entry::language`] and [`Entry::region`] are a combination.
///
/// # Examples
///
/// ```
/// use koine_data::locale;
///
/// assert!(locale::contains("swe", "SE"));
/// assert!(locale::contains("spa", "419"));
/// assert!(!locale::contains("swe", "MX"));
/// assert!(!locale::contains("sv", "SE"));
/// ```
pub fn contains(language: &str, region: &str) -> bool {
    generated::BY_CODES
        .find_code(&[language.as_bytes(), region.as_bytes()])
        .and_then(|position| generated::ENTRIES.get(position))
        .is_some_and(|row| row.language == language && row.region == region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_exactly_the_table() {
        assert!(entries().is_sorted_by_key(|e| (e.language(), e.region())));

        for e in entries() {
            assert!(contains(e.language(), e.region()), "{e:?}");
            assert!(!contains(e.region(), e.language()), "{e:?}");

            // The same letters, split elsewhere.
            let (start, end) = e.language().split_at(2);
            let mut joined = [0; 4];
            let joined = &mut joined[..1 + e.region().len()];
            joined[..1].copy_from_slice(end.as_bytes());
            joined[1..].copy_from_slice(e.region().as_bytes());
            assert!(!contains(start, str::from_utf8(joined).unwrap()), "{e:?}");

            for other in entries() {
                let expected = generated::ENTRIES
                    .binary_search_by_key(&(e.language(), other.region()), |row| {
                        (row.language, row.region)
                    })
                    .is_ok();
                assert_eq!(contains(e.language(), other.region()), expected);
            }
        }
    }
}

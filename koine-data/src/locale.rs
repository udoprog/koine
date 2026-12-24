//! The language and region combinations of CLDR's locales.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

#[rustfmt::skip]
mod generated;

/// A language and region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The ISO 639-3 code, 3 lowercase letters.
    pub language: &'static str,
    /// The code of the region, 2 uppercase letters or 3 digits.
    pub region: &'static str,
}

/// Every combination, ordered by language and then region.
///
/// # Examples
///
/// ```
/// use koine_data::locale;
///
/// assert!(locale::entries().is_sorted_by_key(|e| (e.language, e.region)));
/// assert!(locale::entries().iter().any(|e| e.language == "spa" && e.region == "419"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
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
        .is_some_and(|e| e.language == language && e.region == region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_exactly_the_table() {
        assert!(entries().is_sorted_by_key(|e| (e.language, e.region)));

        for e in entries() {
            assert!(contains(e.language, e.region), "{e:?}");
            assert!(!contains(e.region, e.language), "{e:?}");

            // The same letters, split elsewhere.
            let (start, end) = e.language.split_at(2);
            let mut joined = [0; 4];
            let joined = &mut joined[..1 + e.region.len()];
            joined[..1].copy_from_slice(end.as_bytes());
            joined[1..].copy_from_slice(e.region.as_bytes());
            assert!(!contains(start, str::from_utf8(joined).unwrap()), "{e:?}");

            for other in entries() {
                let expected = entries()
                    .binary_search_by_key(&(e.language, other.region), |e| (e.language, e.region))
                    .is_ok();
                assert_eq!(contains(e.language, other.region), expected);
            }
        }
    }
}

//! The countries whose flags can stand for locales.
//!
//! They are maintained by hand, seeded from which countries speak a language, and
//! not from a standard. Which flags a locale has, their order and the
//! primary one can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

#[rustfmt::skip]
mod generated;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    language: &'static str,
    script: &'static str,
    region: &'static str,
    flags: &'static [&'static str],
}

/// The flags of a locale.
///
/// # Examples
///
/// ```
/// let entry = koine_data::flag::by_locale("zho", "Hant", "").unwrap();
/// assert_eq!(entry.language(), "zho");
/// assert_eq!(entry.flags().next(), Some("TW"));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The ISO 639-3 code of the language, 3 lowercase letters.
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine_data::flag::by_locale("zho", "Hant", "").unwrap();
    /// assert_eq!(entry.language(), "zho");
    /// ```
    #[inline]
    pub fn language(&self) -> &'static str {
        self.row.language
    }

    /// The ISO 15924 code of the script, 4 letters in title case, or empty for
    /// any.
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine_data::flag::by_locale("zho", "Hant", "").unwrap();
    /// assert_eq!(entry.script(), "Hant");
    ///
    /// let entry = koine_data::flag::by_locale("zho", "Hans", "").unwrap();
    /// assert_eq!(entry.script(), "");
    /// ```
    #[inline]
    pub fn script(&self) -> &'static str {
        self.row.script
    }

    /// The code of the region, 3 digits or 2 uppercase letters which are not
    /// those of a country, or empty for any.
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine_data::flag::by_locale("spa", "", "419").unwrap();
    /// assert_eq!(entry.region(), "419");
    /// ```
    #[inline]
    pub fn region(&self) -> &'static str {
        self.row.region
    }

    /// The ISO 3166-1 alpha-2 codes of the countries, 2 uppercase letters, the
    /// primary one first. Never empty.
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine_data::flag::by_locale("zho", "Hant", "").unwrap();
    /// assert!(entry.flags().eq(["TW", "HK", "MO"]));
    /// ```
    pub fn flags(&self) -> impl ExactSizeIterator<Item = &'static str> + use<> {
        self.row.flags.iter().copied()
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("language", &self.row.language)
            .field("script", &self.row.script)
            .field("region", &self.row.region)
            .field("flags", &self.row.flags)
            .finish()
    }
}

/// Every locale with flags, ordered by language, script and then region.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// assert!(flag::entries().is_sorted_by_key(|e| (e.language(), e.script(), e.region())));
/// assert!(flag::entries().any(|e| e.language() == "swe"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
}

/// Every distinct country in [`Entry::flags`], in alphabetical order.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// assert!(flag::countries().any(|code| code == "SE"));
/// assert!(flag::countries().is_sorted());
/// ```
pub fn countries() -> impl ExactSizeIterator<Item = &'static str> {
    generated::COUNTRIES.iter().copied()
}

/// The entry of the locale with the given language, script and
/// region, where the last two are empty when not given.
///
/// One without an entry of its own has that of the locale without its script,
/// without its region, or of its language alone. `None` if there is none.
///
/// The flag of a region which is a country or Kosovo (`XK`) is its own, and is not
/// looked up here.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// let primary = |language, script, region| {
///     flag::by_locale(language, script, region)?.flags().next()
/// };
///
/// assert_eq!(primary("zho", "", ""), Some("CN"));
/// assert_eq!(primary("zho", "Hant", ""), Some("TW"));
/// assert_eq!(primary("spa", "Latn", "419"), Some("MX"));
/// assert_eq!(primary("swe", "Latn", "150"), Some("SE"));
/// assert_eq!(flag::by_locale("zzz", "", ""), None);
/// ```
pub fn by_locale(language: &str, script: &str, region: &str) -> Option<Entry> {
    let find = |script: &str, region: &str| {
        generated::BY_LOCALE
            .find_code(&[
                language.as_bytes(),
                &padded::<4>(script)?,
                &padded::<3>(region)?,
            ])
            .and_then(|position| generated::ENTRIES.get(position))
            .filter(|row| (row.language, row.script, row.region) == (language, script, region))
            .map(|row| Entry { row })
    };

    find(script, region)
        .or_else(|| find("", region))
        .or_else(|| find(script, ""))
        .or_else(|| find("", ""))
}

/// The bytes of a code as the index spells it, with zeros up to `N`. `None` for
/// a longer one.
fn padded<const N: usize>(code: &str) -> Option<[u8; N]> {
    let mut out = [0; N];
    out.get_mut(..code.len())?.copy_from_slice(code.as_bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn finds_every_entry() {
        assert!(entries().is_sorted_by(|a, b| {
            (a.language(), a.script(), a.region()) < (b.language(), b.script(), b.region())
        }));

        for e in entries() {
            assert_eq!(by_locale(e.language(), e.script(), e.region()), Some(e));
            assert_ne!(e.flags().len(), 0, "{e:?}");

            let distinct = e.flags().collect::<BTreeSet<_>>();
            assert_eq!(distinct.len(), e.flags().len(), "{e:?}");
        }
    }

    #[test]
    fn countries_are_those_of_the_entries() {
        let expected = entries().flat_map(|e| e.flags()).collect::<BTreeSet<_>>();

        assert!(countries().eq(expected));
    }

    #[test]
    fn falls_back() {
        let primary =
            |language, script, region| by_locale(language, script, region)?.flags().next();

        assert_eq!(primary("zho", "Hant", "001"), Some("TW"));
        assert_eq!(primary("zho", "Latn", "001"), Some("CN"));
        assert_eq!(primary("spa", "", "419"), Some("MX"));
        assert_eq!(primary("spa", "", "150"), Some("ES"));
        assert_eq!(primary("eng", "", "150"), Some("GB"));

        for (language, script, region) in [
            ("", "", ""),
            ("en", "", ""),
            ("ENG", "", ""),
            ("english", "", ""),
            ("qqq", "Latn", "419"),
        ] {
            assert_eq!(by_locale(language, script, region), None, "{language}");
        }

        // Malformed parts are as good as none.
        assert_eq!(primary("eng", "Latin", "1500"), Some("US"));
    }
}

//! The countries whose flags can stand for locales.
//!
//! This is a judgement and not from a standard, so which flags a locale has,
//! their order and the primary one can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

#[rustfmt::skip]
mod generated;

/// The flags of a locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The ISO 639-3 code of the language, 3 lowercase letters.
    pub language: &'static str,
    /// The ISO 15924 code of the script, 4 letters in title case, or empty for
    /// any.
    pub script: &'static str,
    /// The code of the region, 3 digits or 2 uppercase letters which are not
    /// those of a country, or empty for any.
    pub region: &'static str,
    /// The ISO 3166-1 alpha-2 codes of the countries, 2 uppercase letters, the
    /// primary one first. Never empty.
    pub flags: &'static [&'static str],
}

/// Every locale with flags, ordered by language, script and then region.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// assert!(flag::entries().is_sorted_by_key(|e| (e.language, e.script, e.region)));
/// assert!(flag::entries().iter().any(|e| e.language == "swe"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
}

/// Every distinct country in [`Entry::flags`], in alphabetical order.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// assert!(flag::countries().contains(&"SE"));
/// assert!(flag::countries().is_sorted());
/// ```
pub fn countries() -> &'static [&'static str] {
    generated::COUNTRIES
}

/// The [`Entry::flags`] of the locale with the given language, script and
/// region, where the last two are empty when not given.
///
/// One without an entry of its own has that of the locale without its script,
/// without its region, or of its language alone. Empty if there is none.
///
/// The flag of a region which is a country is its own, and is not looked up here.
///
/// # Examples
///
/// ```
/// use koine_data::flag;
///
/// assert_eq!(flag::by_locale("zho", "", "").first(), Some(&"CN"));
/// assert_eq!(flag::by_locale("zho", "Hant", "").first(), Some(&"TW"));
/// assert_eq!(flag::by_locale("spa", "Latn", "419").first(), Some(&"MX"));
/// assert_eq!(flag::by_locale("swe", "Latn", "150").first(), Some(&"SE"));
/// assert!(flag::by_locale("zzz", "", "").is_empty());
/// ```
pub fn by_locale(language: &str, script: &str, region: &str) -> &'static [&'static str] {
    let find = |script: &str, region: &str| {
        generated::BY_LOCALE
            .find_code(&[
                language.as_bytes(),
                &padded::<4>(script)?,
                &padded::<3>(region)?,
            ])
            .and_then(|position| generated::ENTRIES.get(position))
            .filter(|e| (e.language, e.script, e.region) == (language, script, region))
            .map(|e| e.flags)
    };

    find(script, region)
        .or_else(|| find("", region))
        .or_else(|| find(script, ""))
        .or_else(|| find("", ""))
        .unwrap_or_default()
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
    use std::vec::Vec;

    use super::*;

    #[test]
    fn finds_every_entry() {
        assert!(entries().is_sorted_by(|a, b| {
            (a.language, a.script, a.region) < (b.language, b.script, b.region)
        }));

        for e in entries() {
            assert_eq!(by_locale(e.language, e.script, e.region), e.flags);
            assert!(!e.flags.is_empty(), "{e:?}");

            let distinct = e.flags.iter().collect::<BTreeSet<_>>();
            assert_eq!(distinct.len(), e.flags.len(), "{e:?}");
        }
    }

    #[test]
    fn countries_are_those_of_the_entries() {
        let expected = entries()
            .iter()
            .flat_map(|e| e.flags.iter().copied())
            .collect::<BTreeSet<_>>();

        assert_eq!(countries(), expected.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn falls_back() {
        let primary = |language, script, region| by_locale(language, script, region).first();

        assert_eq!(primary("zho", "Hant", "001"), Some(&"TW"));
        assert_eq!(primary("zho", "Latn", "001"), Some(&"CN"));
        assert_eq!(primary("spa", "", "419"), Some(&"MX"));
        assert_eq!(primary("spa", "", "150"), Some(&"ES"));
        assert_eq!(primary("eng", "", "150"), Some(&"GB"));

        for (language, script, region) in [
            ("", "", ""),
            ("en", "", ""),
            ("ENG", "", ""),
            ("english", "", ""),
            ("qqq", "Latn", "419"),
        ] {
            assert_eq!(by_locale(language, script, region), [""; 0], "{language}");
        }

        // Malformed parts are as good as none.
        assert_eq!(primary("eng", "Latin", "1500"), Some(&"US"));
    }
}

//! The regions of locales: ISO 3166-1 countries, the areas of UN M49 and the other
//! regions of CLDR.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use crate::phf;

#[rustfmt::skip]
mod generated;

/// A region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The code, 2 uppercase letters or 3 digits.
    pub code: &'static str,
    /// The English name.
    pub name: &'static str,
}

const fn find(code: &[u8]) -> Option<&'static Entry> {
    let Some(position) = generated::BY_CODE.find_code(&[code]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(entry) if phf::eq(entry.code.as_bytes(), code) => Some(entry),
        _ => None,
    }
}

/// Every region, ordered by [`Entry::code`], digits first.
///
/// # Examples
///
/// ```
/// use koine_data::region;
///
/// assert!(region::entries().is_sorted_by_key(|r| r.code));
/// assert!(region::entries().iter().any(|r| r.code == "419"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
}

/// Whether `code` is the [`Entry::code`] of a region: 2 uppercase letters or 3
/// digits.
///
/// The numeric code of a country is not one, as its region has that of letters.
///
/// # Examples
///
/// ```
/// use koine_data::region;
///
/// assert!(region::is_valid_code(b"SE"));
/// assert!(region::is_valid_code(b"419"));
/// assert!(!region::is_valid_code(b"752"));
/// ```
pub const fn is_valid_code(code: &[u8]) -> bool {
    find(code).is_some()
}

/// The region with the given [`Entry::code`], in uppercase.
///
/// # Examples
///
/// ```
/// use koine_data::region;
///
/// assert_eq!(region::by_code("419").unwrap().name, "Latin America");
/// assert_eq!(region::by_code("XK").unwrap().name, "Kosovo");
/// assert_eq!(region::by_code("ZZ"), None);
/// ```
pub fn by_code(code: &str) -> Option<&'static Entry> {
    find(code.as_bytes())
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;
    use std::vec;

    use super::*;

    /// Every code of 2 letters or 3 digits, against a scan of the table.
    #[test]
    fn finds_exactly_the_table() {
        let letters = (b'A'..=b'Z').flat_map(|a| (b'A'..=b'Z').map(move |b| vec![a, b]));
        let digits = (0..1000).map(|n| format!("{n:03}").into_bytes());
        let mut found = 0;

        for code in letters.chain(digits) {
            let code = str::from_utf8(&code).unwrap();
            let expected = entries().iter().find(|r| r.code == code);
            assert_eq!(by_code(code), expected, "{code}");
            assert_eq!(is_valid_code(code.as_bytes()), expected.is_some(), "{code}");
            found += usize::from(expected.is_some());
        }

        assert_eq!(found, entries().len());

        for code in ["", "u", "us", "USA", "41", "4190", "DAI"] {
            assert_eq!(by_code(code), None, "{code}");
        }
    }
}

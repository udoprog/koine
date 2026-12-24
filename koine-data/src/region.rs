//! The regions of locales: ISO 3166-1 countries, the areas of UN M49 and the other
//! regions of CLDR.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

use crate::phf;

#[rustfmt::skip]
mod generated;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    code: &'static str,
    name: &'static str,
}

/// A region.
///
/// # Examples
///
/// ```
/// let europe = koine_data::region::by_code("150").unwrap();
/// assert_eq!(europe.code(), "150");
/// assert_eq!(europe.name(), "Europe");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The code, 2 uppercase letters or 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// let europe = koine_data::region::by_code("150").unwrap();
    /// assert_eq!(europe.code(), "150");
    /// ```
    #[inline]
    pub fn code(&self) -> &'static str {
        self.row.code
    }

    /// The English name.
    ///
    /// # Examples
    ///
    /// ```
    /// let europe = koine_data::region::by_code("150").unwrap();
    /// assert_eq!(europe.name(), "Europe");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.row.name
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("code", &self.row.code)
            .field("name", &self.row.name)
            .finish()
    }
}

const fn find(code: &[u8]) -> Option<Entry> {
    let Some(position) = generated::BY_CODE.find_code(&[code]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(row) if phf::eq(row.code.as_bytes(), code) => Some(Entry { row }),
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
/// assert!(region::entries().is_sorted_by_key(|r| r.code()));
/// assert!(region::entries().any(|r| r.code() == "419"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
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
/// assert_eq!(region::by_code("419").unwrap().name(), "Latin America");
/// assert_eq!(region::by_code("XK").unwrap().name(), "Kosovo");
/// assert_eq!(region::by_code("ZZ"), None);
/// ```
pub fn by_code(code: &str) -> Option<Entry> {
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
            let expected = entries().find(|r| r.code() == code);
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

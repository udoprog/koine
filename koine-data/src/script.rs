//! ISO 15924 scripts.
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
    qualifier: &'static str,
}

/// A script.
///
/// # Examples
///
/// ```
/// let hant = koine_data::script::by_code("Hant").unwrap();
/// assert_eq!(hant.name(), "Traditional Han");
/// assert_eq!(hant.qualifier(), "Traditional");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The code, 4 letters in title case.
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine_data::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.code(), "Hant");
    /// ```
    #[inline]
    pub fn code(&self) -> &'static str {
        self.row.code
    }

    /// The English name on its own.
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine_data::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.name(), "Traditional Han");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.row.name
    }

    /// The English name beside a language.
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine_data::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.qualifier(), "Traditional");
    ///
    /// let latin = koine_data::script::by_code("Latn").unwrap();
    /// assert_eq!(latin.qualifier(), "Latin");
    /// ```
    #[inline]
    pub fn qualifier(&self) -> &'static str {
        self.row.qualifier
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("code", &self.row.code)
            .field("name", &self.row.name)
            .field("qualifier", &self.row.qualifier)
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

/// Every script, ordered by [`Entry::code`].
///
/// # Examples
///
/// ```
/// use koine_data::script;
///
/// assert!(script::entries().is_sorted_by_key(|s| s.code()));
/// assert!(script::entries().any(|s| s.code() == "Latn"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
}

/// Whether `code` is the [`Entry::code`] of a script: 4 letters in title case.
///
/// # Examples
///
/// ```
/// use koine_data::script;
///
/// assert!(script::is_valid_code(b"Latn"));
/// assert!(!script::is_valid_code(b"latn"));
/// assert!(!script::is_valid_code(b"Abcd"));
/// ```
pub const fn is_valid_code(code: &[u8]) -> bool {
    find(code).is_some()
}

/// The script with the given [`Entry::code`], in title case.
///
/// # Examples
///
/// ```
/// use koine_data::script;
///
/// let hant = script::by_code("Hant").unwrap();
/// assert_eq!(hant.name(), "Traditional Han");
/// assert_eq!(hant.qualifier(), "Traditional");
///
/// assert_eq!(script::by_code("Abcd"), None);
/// ```
pub fn by_code(code: &str) -> Option<Entry> {
    find(code.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every code of letters of either case, against a scan of the table.
    #[test]
    fn finds_exactly_the_table() {
        for n in 0..26_u32.pow(4) {
            let [a, b, c, d] = [n / 17576, n / 676 % 26, n / 26 % 26, n % 26].map(|n| n as u8);
            let code = [b'A' + a, b'a' + b, b'a' + c, b'a' + d];
            let found = find(&code);
            assert!(found.is_none_or(|s| s.code().as_bytes() == code));
            assert!(!is_valid_code(&code.map(|b| b.to_ascii_lowercase())));
        }

        for script in entries() {
            assert_eq!(by_code(script.code()), Some(script));
        }
    }
}

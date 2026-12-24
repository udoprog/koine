//! ISO 15924 scripts.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use crate::phf;

#[rustfmt::skip]
mod generated;

/// A script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The code, 4 letters in title case.
    pub code: &'static str,
    /// The English name on its own.
    pub name: &'static str,
    /// The English name beside a language.
    pub qualifier: &'static str,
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

/// Every script, ordered by [`Entry::code`].
///
/// # Examples
///
/// ```
/// use koine_data::script;
///
/// assert!(script::entries().is_sorted_by_key(|s| s.code));
/// assert!(script::entries().iter().any(|s| s.code == "Latn"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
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
/// assert_eq!(hant.name, "Traditional Han");
/// assert_eq!(hant.qualifier, "Traditional");
///
/// assert_eq!(script::by_code("Abcd"), None);
/// ```
pub fn by_code(code: &str) -> Option<&'static Entry> {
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
            assert!(found.is_none_or(|s| s.code.as_bytes() == code));
            assert!(!is_valid_code(&code.map(|b| b.to_ascii_lowercase())));
        }

        for script in entries() {
            assert_eq!(by_code(script.code), Some(script));
        }
    }
}

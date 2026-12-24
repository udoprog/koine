//! ISO 3166-1 countries.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use crate::phf;

#[rustfmt::skip]
mod generated;

/// A country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The alpha-2 code, 2 uppercase letters.
    pub alpha2: &'static str,
    /// The alpha-3 code, 3 uppercase letters.
    pub alpha3: &'static str,
    /// The numeric code.
    pub numeric: u16,
    /// The English name.
    pub name: &'static str,
    /// The code of the UN M49 region, 3 digits.
    pub region: Option<&'static str>,
    /// The code of the UN M49 sub-region, 3 digits.
    pub sub_region: Option<&'static str>,
}

const fn find(alpha2: &[u8]) -> Option<&'static Entry> {
    let Some(position) = generated::BY_ALPHA2.find_code(&[alpha2]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(entry) if phf::eq(entry.alpha2.as_bytes(), alpha2) => Some(entry),
        _ => None,
    }
}

/// Every country, ordered by [`Entry::alpha2`].
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert!(country::entries().is_sorted_by_key(|c| c.alpha2));
/// assert!(country::entries().iter().any(|c| c.alpha2 == "SE"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
}

/// Whether `alpha2` is the [`Entry::alpha2`] of a country: 2 uppercase letters.
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert!(country::is_valid_alpha2(b"SE"));
/// assert!(!country::is_valid_alpha2(b"se"));
/// assert!(!country::is_valid_alpha2(b"ZZ"));
/// ```
pub const fn is_valid_alpha2(alpha2: &[u8]) -> bool {
    find(alpha2).is_some()
}

/// The country with the given [`Entry::alpha2`], in uppercase.
///
/// The names of its regions are in [`region`](crate::region) under their codes.
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// let sweden = country::by_alpha2("SE").unwrap();
/// assert_eq!(sweden.name, "Sweden");
/// assert_eq!(sweden.region, Some("150"));
/// assert_eq!(sweden.sub_region, Some("154"));
///
/// assert_eq!(country::by_alpha2("ZZ"), None);
/// ```
pub fn by_alpha2(alpha2: &str) -> Option<&'static Entry> {
    find(alpha2.as_bytes())
}

/// The country with the given [`Entry::alpha3`], in uppercase.
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert_eq!(country::by_alpha3("SWE").unwrap().alpha2, "SE");
/// assert_eq!(country::by_alpha3("ZZZ"), None);
/// ```
pub fn by_alpha3(alpha3: &str) -> Option<&'static Entry> {
    let position = generated::BY_ALPHA3.find_code(&[alpha3.as_bytes()])?;

    generated::ENTRIES
        .get(position)
        .filter(|c| c.alpha3 == alpha3)
}

/// The country with the given [`Entry::numeric`].
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert_eq!(country::by_numeric(752).unwrap().alpha2, "SE");
/// assert_eq!(country::by_numeric(150), None);
/// ```
pub fn by_numeric(numeric: u16) -> Option<&'static Entry> {
    let position = generated::BY_NUMERIC.find(u64::from(numeric))?;

    generated::ENTRIES
        .get(position)
        .filter(|c| c.numeric == numeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every code of letters of either case, against a scan of the table.
    #[test]
    fn finds_exactly_the_table() {
        for a in b'A'..=b'Z' {
            for b in b'A'..=b'Z' {
                let code = [a, b];
                let alpha2 = str::from_utf8(&code).unwrap();
                let expected = entries().iter().find(|c| c.alpha2 == alpha2);
                assert_eq!(by_alpha2(alpha2), expected, "{alpha2}");
                assert_eq!(is_valid_alpha2(&code), expected.is_some(), "{alpha2}");
                assert!(!is_valid_alpha2(&code.map(|b| b.to_ascii_lowercase())));

                for c in b'A'..=b'Z' {
                    let code = [a, b, c];
                    let alpha3 = str::from_utf8(&code).unwrap();
                    let expected = entries().iter().find(|c| c.alpha3 == alpha3);
                    assert_eq!(by_alpha3(alpha3), expected, "{alpha3}");
                }
            }
        }

        for numeric in 0..=u16::MAX {
            let found = by_numeric(numeric);
            assert!(found.is_none_or(|c| c.numeric == numeric), "{numeric}");
        }

        for country in entries() {
            assert_eq!(by_numeric(country.numeric), Some(country));
        }
    }

    #[cfg(feature = "region")]
    #[test]
    fn countries_and_their_regions_are_regions() {
        for country in entries() {
            let region = crate::region::by_code(country.alpha2).unwrap();
            assert_eq!(region.name, country.name);

            for code in [country.region, country.sub_region].into_iter().flatten() {
                assert!(crate::region::is_valid_code(code.as_bytes()), "{code}");
            }
        }
    }
}

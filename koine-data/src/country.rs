//! ISO 3166-1 countries.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

use crate::phf;

#[rustfmt::skip]
mod generated;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    alpha2: &'static str,
    alpha3: &'static str,
    numeric: u16,
    name: &'static str,
    region: Option<&'static str>,
    sub_region: Option<&'static str>,
}

/// A country.
///
/// # Examples
///
/// ```
/// let sweden = koine_data::country::by_alpha2("SE").unwrap();
/// assert_eq!(sweden.alpha3(), "SWE");
/// assert_eq!(sweden.name(), "Sweden");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The alpha-2 code, 2 uppercase letters.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine_data::country::by_alpha3("SWE").unwrap();
    /// assert_eq!(sweden.alpha2(), "SE");
    /// ```
    #[inline]
    pub fn alpha2(&self) -> &'static str {
        self.row.alpha2
    }

    /// The alpha-3 code, 3 uppercase letters.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine_data::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.alpha3(), "SWE");
    /// ```
    #[inline]
    pub fn alpha3(&self) -> &'static str {
        self.row.alpha3
    }

    /// The numeric code.
    ///
    /// # Examples
    ///
    /// ```
    /// let albania = koine_data::country::by_alpha2("AL").unwrap();
    /// assert_eq!(albania.numeric(), 8);
    /// assert_eq!(format!("{:03}", albania.numeric()), "008");
    /// ```
    #[inline]
    pub fn numeric(&self) -> u16 {
        self.row.numeric
    }

    /// The English name.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine_data::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.name(), "Sweden");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.row.name
    }

    /// The code of the UN M49 region, 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine_data::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.region(), Some("150"));
    /// ```
    #[inline]
    pub fn region(&self) -> Option<&'static str> {
        self.row.region
    }

    /// The code of the UN M49 sub-region, 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine_data::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.sub_region(), Some("154"));
    /// ```
    #[inline]
    pub fn sub_region(&self) -> Option<&'static str> {
        self.row.sub_region
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("alpha2", &self.row.alpha2)
            .field("alpha3", &self.row.alpha3)
            .field("numeric", &self.row.numeric)
            .field("name", &self.row.name)
            .field("region", &self.row.region)
            .field("sub_region", &self.row.sub_region)
            .finish()
    }
}

const fn find(alpha2: &[u8]) -> Option<Entry> {
    let Some(position) = generated::BY_ALPHA2.find_code(&[alpha2]) else {
        return None;
    };

    match phf::get(generated::ENTRIES, position) {
        Some(row) if phf::eq(row.alpha2.as_bytes(), alpha2) => Some(Entry { row }),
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
/// assert!(country::entries().is_sorted_by_key(|c| c.alpha2()));
/// assert!(country::entries().any(|c| c.alpha2() == "SE"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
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
/// assert_eq!(sweden.name(), "Sweden");
/// assert_eq!(sweden.region(), Some("150"));
/// assert_eq!(sweden.sub_region(), Some("154"));
///
/// assert_eq!(country::by_alpha2("ZZ"), None);
/// ```
pub fn by_alpha2(alpha2: &str) -> Option<Entry> {
    find(alpha2.as_bytes())
}

/// The country with the given [`Entry::alpha3`], in uppercase.
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert_eq!(country::by_alpha3("SWE").unwrap().alpha2(), "SE");
/// assert_eq!(country::by_alpha3("ZZZ"), None);
/// ```
pub fn by_alpha3(alpha3: &str) -> Option<Entry> {
    let position = generated::BY_ALPHA3.find_code(&[alpha3.as_bytes()])?;

    generated::ENTRIES
        .get(position)
        .map(|row| Entry { row })
        .filter(|c| c.alpha3() == alpha3)
}

/// The country with the given [`Entry::numeric`].
///
/// # Examples
///
/// ```
/// use koine_data::country;
///
/// assert_eq!(country::by_numeric(752).unwrap().alpha2(), "SE");
/// assert_eq!(country::by_numeric(150), None);
/// ```
pub fn by_numeric(numeric: u16) -> Option<Entry> {
    let position = generated::BY_NUMERIC.find(u64::from(numeric))?;

    generated::ENTRIES
        .get(position)
        .map(|row| Entry { row })
        .filter(|c| c.numeric() == numeric)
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
                let expected = entries().find(|c| c.alpha2() == alpha2);
                assert_eq!(by_alpha2(alpha2), expected, "{alpha2}");
                assert_eq!(is_valid_alpha2(&code), expected.is_some(), "{alpha2}");
                assert!(!is_valid_alpha2(&code.map(|b| b.to_ascii_lowercase())));

                for c in b'A'..=b'Z' {
                    let code = [a, b, c];
                    let alpha3 = str::from_utf8(&code).unwrap();
                    let expected = entries().find(|c| c.alpha3() == alpha3);
                    assert_eq!(by_alpha3(alpha3), expected, "{alpha3}");
                }
            }
        }

        for numeric in 0..=u16::MAX {
            let found = by_numeric(numeric);
            assert!(found.is_none_or(|c| c.numeric() == numeric), "{numeric}");
        }

        for country in entries() {
            assert_eq!(by_numeric(country.numeric()), Some(country));
        }
    }

    #[cfg(feature = "region")]
    #[test]
    fn countries_and_their_regions_are_regions() {
        for country in entries() {
            let region = crate::region::by_code(country.alpha2()).unwrap();
            assert_eq!(region.name(), country.name());

            for code in [country.region(), country.sub_region()]
                .into_iter()
                .flatten()
            {
                assert!(crate::region::is_valid_code(code.as_bytes()), "{code}");
            }
        }
    }
}

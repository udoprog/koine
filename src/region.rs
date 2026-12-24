//! Regions: the [`Region`] value type and the table it is validated against.
//!
//! A region is what a [`Locale`](crate::Locale) can be for: an ISO 3166-1
//! [`Country`] (`MX`), an area of UN M49 that spans several (`419`, Latin
//! America), or one of the few others in [Unicode CLDR] (`XK`, Kosovo, or `EU`).
//! See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//!
//! # Examples
//!
//! ```
//! use koine::{Country, Region};
//!
//! let latin_america: Region = "419".parse()?;
//! assert_eq!(latin_america.name(), Some("Latin America"));
//! assert_eq!(latin_america.to_country(), Country::DEFAULT);
//!
//! let mexico: Region = "mx".parse()?;
//! assert_eq!(mexico.to_string(), "MX");
//! assert_eq!(mexico.to_country(), Country::new(b"MX"));
//! # Ok::<_, koine::region::ParseRegionErr>(())
//! ```

use core::fmt;

use koine_data::region as data;

use crate::Country;

/// A single region in the table.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: &'static data::Entry,
}

impl Entry {
    /// The code: an uppercase ISO 3166-1 alpha-2 code, or another of that form,
    /// or a UN M49 code of 3 digits.
    #[inline]
    pub const fn code(&self) -> &'static str {
        self.data.code
    }

    /// The English name, as CLDR spells it.
    #[inline]
    pub const fn name(&self) -> &'static str {
        self.data.name
    }

    /// The [`Region`] of this entry, never [`Region::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// let entry = koine::region::by_code("419").unwrap();
    /// assert_eq!(entry.to_region(), Region::LATIN_AMERICA);
    /// assert_eq!(Region::from(entry), Region::LATIN_AMERICA);
    /// ```
    #[inline]
    pub const fn to_region(&self) -> Region {
        Region::from_table(self.data.code)
    }
}

impl fmt::Debug for Entry {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.data.fmt(f)
    }
}

/// Whether the given bytes are the code of a region in the table (two uppercase
/// ASCII letters or three digits).
///
/// # Examples
///
/// ```
/// assert!(koine::region::is_valid_code(b"US"));
/// assert!(koine::region::is_valid_code(b"419"));
/// assert!(!koine::region::is_valid_code(b"us"));
/// assert!(!koine::region::is_valid_code(b"999"));
/// ```
pub const fn is_valid_code(code: &[u8]) -> bool {
    data::is_valid_code(code)
}

/// Look up a region by its code, in uppercase.
///
/// # Examples
///
/// ```
/// let kosovo = koine::region::by_code("XK").unwrap();
/// assert_eq!(kosovo.name(), "Kosovo");
///
/// assert!(koine::region::by_code("xk").is_none());
/// ```
pub fn by_code(code: &str) -> Option<Entry> {
    data::by_code(code).map(|data| Entry { data })
}

/// Iterate over every region, ordered by code: those of digits, then those of
/// letters.
///
/// # Examples
///
/// ```
/// assert!(koine::region::iter().any(|r| r.code() == "419"));
/// assert!(koine::region::iter().is_sorted_by_key(|r| r.code()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().iter().map(|data| Entry { data })
}

define_code! {
    /// A region identified by its code, stored as four bytes: two ASCII letters
    /// or three digits, followed by `0` padding.
    ///
    /// The all-zero value is [`Region::DEFAULT`], a sentinel for "no region".
    /// It is never a real region.
    ///
    /// It displays as its uppercase code and parses from one in any case. The
    /// UN M49 code of a country is not a code of its region, which is the
    /// country's alpha-2 code, as in BCP 47.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!("419".parse::<Region>()?, Region::LATIN_AMERICA);
    /// assert_eq!("us".parse::<Region>()?.to_string(), "US");
    /// assert_eq!("default".parse::<Region>()?, Region::DEFAULT);
    /// assert!("840".parse::<Region>().is_err(), "is US");
    /// # Ok::<_, koine::region::ParseRegionErr>(())
    /// ```
    pub struct Region;
    /// Error produced when a string cannot be parsed as a [`Region`].
    ///
    /// [`kind`](ParseRegionErr::kind) says whether the code was unknown or not a
    /// code at all.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::region::ParseRegionErrKind;
    ///
    /// let err = "999".parse::<Region>().unwrap_err();
    /// assert_eq!(err.kind(), ParseRegionErrKind::Unknown);
    /// assert_eq!(err.to_string(), "unknown region code");
    ///
    /// let err = "USA".parse::<Region>().unwrap_err();
    /// assert_eq!(err.kind(), ParseRegionErrKind::Malformed);
    /// assert_eq!(err.to_string(), "malformed region code");
    /// ```
    pub struct ParseRegionErr;
    /// How a string failed to parse as a [`Region`], from
    /// [`ParseRegionErr::kind`].
    pub enum ParseRegionErrKind {
        /// A code of 2 letters or 3 digits that is not in the table, such as
        /// `"ZZ"`.
        Unknown("unknown region code"),
        /// Not a code of 2 letters or 3 digits, such as `"USA"` or `"41"`.
        Malformed("malformed region code"),
    }
    /// Build a region from its raw representation, in any case.
    ///
    /// If the input is not the code of a region in the table, returns
    /// [`Region::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::new(b"419"), Region::LATIN_AMERICA);
    /// assert_eq!(Region::new(b"us").as_str(), "US");
    /// assert_eq!(Region::new(b"ZZ"), Region::DEFAULT);
    /// ```
    const fn new valid by is_valid_code;
    letters 2 or digits 3;
    case to_upper, is_upper;
    expecting "a region code of 2 letters or 3 digits, or 'default'";
    stored error "invalid stored region code";
}

impl Region {
    /// The world (`001`).
    pub const WORLD: Region = Region::new(b"001");

    /// Latin America (`419`), as in `es-419`.
    pub const LATIN_AMERICA: Region = Region::new(b"419");

    /// The region of a code in a table, `DEFAULT` for one that is not of 2 or 3
    /// characters, which none is.
    pub(crate) const fn from_table(code: &str) -> Self {
        match *code.as_bytes() {
            [a, b] => Self::from_raw_unchecked([a, b, 0, 0]),
            [a, b, c] => Self::from_raw_unchecked([a, b, c, 0]),
            _ => Self::DEFAULT,
        }
    }

    /// Build from a code of 2 letters (case-insensitive) or 3 digits. An empty
    /// string or `"default"` maps to [`Region::DEFAULT`]. Returns `None` for
    /// anything else.
    ///
    /// Use this to read back a stored or serialized value, where `"default"` has
    /// to round-trip. For input that must name a real region, such as user or
    /// browser input, use [`Region::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::from_iso("419"), Some(Region::LATIN_AMERICA));
    /// assert_eq!(Region::from_iso(""), Some(Region::DEFAULT));
    /// assert_eq!(Region::from_iso("USA"), None);
    /// ```
    #[inline]
    pub fn from_iso(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Region::from_iso`], saying why on failure.
    pub(crate) fn parse(code: &str) -> Result<Self, ParseRegionErr> {
        let code = code.trim();

        if code.is_empty() || code.eq_ignore_ascii_case("default") {
            return Ok(Self::DEFAULT);
        }

        let (raw, valid) = match *code.as_bytes() {
            [a, b] if a.is_ascii_alphabetic() && b.is_ascii_alphabetic() => {
                let code = [a.to_ascii_uppercase(), b.to_ascii_uppercase()];
                ([code[0], code[1], 0, 0], is_valid_code(&code))
            }
            [a, b, c] if a.is_ascii_digit() && b.is_ascii_digit() && c.is_ascii_digit() => {
                ([a, b, c, 0], is_valid_code(&[a, b, c]))
            }
            _ => return Err(ParseRegionErr::malformed()),
        };

        if valid {
            Ok(Self { code: raw })
        } else {
            Err(ParseRegionErr::unknown())
        }
    }

    /// Build from a code of 2 letters (case-insensitive) or 3 digits, like
    /// [`Region::from_iso`], but never returns [`Region::DEFAULT`]: an empty
    /// string or `"default"` gives `None`.
    ///
    /// Use this for input that must name a real region, such as user or browser
    /// input.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::from_code("419"), Some(Region::LATIN_AMERICA));
    /// assert_eq!(Region::from_code(""), None);
    /// assert_eq!(Region::from_code("default"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Self> {
        Self::from_iso(code).filter(|region| !region.is_default())
    }

    /// The table [`Entry`] for this region, or `None` for [`Region::DEFAULT`].
    #[inline]
    pub fn to_iso(&self) -> Option<Entry> {
        if self.is_default() {
            return None;
        }

        by_code(self.as_raw_code())
    }

    /// The English name, as CLDR spells it, or `None` for [`Region::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::LATIN_AMERICA.name(), Some("Latin America"));
    /// assert_eq!(Region::DEFAULT.name(), None);
    /// ```
    pub fn name(&self) -> Option<&'static str> {
        Some(self.to_iso()?.name())
    }

    /// The UN M49 code, that of the country for one. `None` for
    /// [`Region::DEFAULT`] and a region that has none.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Region};
    ///
    /// assert_eq!(Region::LATIN_AMERICA.to_numeric(), Some(419));
    /// assert_eq!(Region::from(Country::US).to_numeric(), Some(840));
    /// assert_eq!(Region::new(b"XK").to_numeric(), None);
    /// ```
    pub fn to_numeric(&self) -> Option<u16> {
        match self.to_digits() {
            Some(number) => Some(number),
            None => Some(self.to_country().to_iso()?.numeric()),
        }
    }

    /// The number of a code of digits.
    pub(crate) const fn to_digits(self) -> Option<u16> {
        match self.to_raw() {
            [a @ b'0'..=b'9', b, c, _] => {
                let hundreds = ((a & 0xf) as u16).wrapping_mul(100);
                let tens = ((b & 0xf) as u16).wrapping_mul(10);
                Some(hundreds.wrapping_add(tens).wrapping_add((c & 0xf) as u16))
            }
            _ => None,
        }
    }

    /// The [`Country`] this region is, or [`Country::DEFAULT`] if it is not one.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Region};
    ///
    /// assert_eq!(Region::new(b"US").to_country(), Country::US);
    /// assert_eq!(Region::LATIN_AMERICA.to_country(), Country::DEFAULT);
    /// assert_eq!(Region::new(b"XK").to_country(), Country::DEFAULT);
    /// ```
    pub const fn to_country(&self) -> Country {
        let raw = self.to_raw();

        match raw {
            // One that is in neither table was in both when it was stored, and
            // is still kept.
            [a, b, 0, 0] if crate::country::is_valid_alpha2(&[a, b]) || !is_valid_code(&[a, b]) => {
                Country::from_raw_unchecked(raw)
            }
            _ => Country::DEFAULT,
        }
    }
}

/// Formats as `Region(419)`, naming the type around the stored code.
/// [`Region::DEFAULT`] shows its stored form, `Region(default)`.
impl fmt::Debug for Region {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Region({self})")
    }
}

impl From<Entry> for Region {
    /// The entry's region, as [`Entry::to_region`].
    #[inline]
    fn from(entry: Entry) -> Self {
        entry.to_region()
    }
}

impl From<Country> for Region {
    /// The country's region, as [`Country::to_region`].
    #[inline]
    fn from(country: Country) -> Self {
        country.to_region()
    }
}

impl PartialEq<Entry> for Region {
    #[inline]
    fn eq(&self, other: &Entry) -> bool {
        self.as_raw_code() == other.code()
    }
}

#[cfg(feature = "yew023")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "yew023")))]
impl yew023::html::IntoPropValue<Option<yew023::AttrValue>> for Region {
    #[inline]
    fn into_prop_value(self) -> Option<yew023::AttrValue> {
        self.to_iso().map(|r| yew023::AttrValue::Static(r.name()))
    }
}

#[cfg(feature = "yew023")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "yew023")))]
impl From<Region> for yew023::virtual_dom::Key {
    #[inline]
    fn from(region: Region) -> Self {
        region.as_str().into()
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn every_region_round_trips() {
        for entry in iter() {
            let region = entry.to_region();
            assert!(!region.is_default(), "{entry:?}");
            assert_eq!(region, Region::new(entry.code().as_bytes()));
            assert_eq!(region, entry);
            assert_eq!(region.to_iso(), Some(entry));
            assert_eq!(region.to_string().parse::<Region>(), Ok(region));
            assert_eq!(Region::from_raw_shape(region.to_raw()), Some(region));
        }
    }

    #[test]
    fn every_country_is_a_region() {
        for entry in crate::country::iter() {
            let region = entry.to_country().to_region();
            assert_eq!(region.name(), Some(entry.name()));
            assert_eq!(region.to_country(), entry.to_country());
            assert_eq!(region.to_numeric(), Some(entry.numeric()));

            for region in [entry.region(), entry.sub_region()].into_iter().flatten() {
                assert!(region.name().is_some(), "{region:?} of {entry:?}");
                assert!(region.to_digits().is_some(), "{region:?} of {entry:?}");
            }
        }

        assert_eq!(Region::DEFAULT.to_country(), Country::DEFAULT);
        assert_eq!(Country::DEFAULT.to_region(), Region::DEFAULT);
    }

    #[test]
    fn raw_shapes() {
        for raw in [*b"QQ\0\0", *b"999\0", [0; 4]] {
            assert!(Region::from_raw_shape(raw).is_some(), "{raw:?}");
        }

        for raw in [
            *b"qq\0\0",
            *b"41\0\0",
            *b"4190",
            *b"USA\0",
            *b"4A9\0",
            *b"\x00419",
        ] {
            assert!(Region::from_raw_shape(raw).is_none(), "{raw:?}");
        }
    }
}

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
use core::str::FromStr;

use koine_data::region as data;

use crate::Country;

/// A single region in the table.
///
/// # Examples
///
/// ```
/// let europe = koine::region::by_code("150").unwrap();
/// assert_eq!(europe.code(), "150");
/// assert_eq!(europe.name(), "Europe");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: data::Entry,
}

impl Entry {
    /// The code: an uppercase ISO 3166-1 alpha-2 code, or another of that form,
    /// or a UN M49 code of 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// let europe = koine::region::by_code("150").unwrap();
    /// assert_eq!(europe.code(), "150");
    /// ```
    #[inline]
    pub fn code(&self) -> &str {
        self.data.code()
    }

    /// The English name, as CLDR spells it.
    ///
    /// # Examples
    ///
    /// ```
    /// let europe = koine::region::by_code("150").unwrap();
    /// assert_eq!(europe.name(), "Europe");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.data.name()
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
    pub fn to_region(&self) -> Region {
        Region::from_table(self.data.code())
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
/// assert!(koine::region::iter().is_sorted_by(|a, b| a.code() < b.code()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().map(|data| Entry { data })
}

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
/// assert!("".parse::<Region>().is_err());
/// assert!("840".parse::<Region>().is_err(), "is US");
///
/// // `DEFAULT` does not parse back, but `from_stored` reads it.
/// assert_eq!(Region::DEFAULT.to_string(), "default");
/// assert!("default".parse::<Region>().is_err());
/// assert_eq!(Region::from_stored("default"), Some(Region::DEFAULT));
/// # Ok::<_, koine::region::ParseRegionErr>(())
/// ```
///
/// The in-memory representation is the code's bytes directly. The only place the
/// bytes are turned into an integer is the `sqll` conversion, which pins the byte
/// order so the stored value is the same whatever the host's endianness; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Region {
    code: [u8; 4],
}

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
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseRegionErr {
    kind: ParseRegionErrKind,
}

/// How a string failed to parse as a [`Region`], from
/// [`ParseRegionErr::kind`].
///
/// # Examples
///
/// ```
/// use koine::Region;
/// use koine::region::ParseRegionErrKind;
///
/// let kind = |code: &str| code.parse::<Region>().unwrap_err().kind();
/// assert_eq!(kind("ZZ"), ParseRegionErrKind::Unknown);
/// assert_eq!(kind("USA"), ParseRegionErrKind::Malformed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseRegionErrKind {
    /// A code of 2 letters or 3 digits that is not in the table, such as
    /// `"ZZ"`.
    Unknown,
    /// Not a code of 2 letters or 3 digits, such as `"USA"` or `"41"`.
    Malformed,
}

impl ParseRegionErr {
    /// Which way the input was wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::region::ParseRegionErrKind;
    ///
    /// let error = "ZZ".parse::<Region>().unwrap_err();
    /// assert_eq!(error.kind(), ParseRegionErrKind::Unknown);
    /// ```
    #[inline]
    pub const fn kind(&self) -> ParseRegionErrKind {
        self.kind
    }

    #[inline]
    const fn unknown() -> Self {
        Self {
            kind: ParseRegionErrKind::Unknown,
        }
    }

    #[inline]
    const fn malformed() -> Self {
        Self {
            kind: ParseRegionErrKind::Malformed,
        }
    }
}

impl fmt::Display for ParseRegionErr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            ParseRegionErrKind::Unknown => "unknown region code",
            ParseRegionErrKind::Malformed => "malformed region code",
        })
    }
}

impl core::error::Error for ParseRegionErr {}

impl Region {
    /// The sentinel for "no value": never a real code. It displays as
    /// `"default"`, which does not parse back: read that with
    /// [`Region::from_stored`].
    pub const DEFAULT: Region = Region { code: [0; 4] };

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
    #[inline]
    pub const fn new(bytes: &[u8]) -> Self {
        let (code, valid) = match *bytes {
            [a, b] | [a, b, 0] | [a, b, 0, 0] => {
                let [a, b] = [a.to_ascii_uppercase(), b.to_ascii_uppercase()];
                ([a, b, 0, 0], is_valid_code(&[a, b]))
            }
            [a, b, c] | [a, b, c, 0] => {
                let [a, b, c] = [
                    a.to_ascii_uppercase(),
                    b.to_ascii_uppercase(),
                    c.to_ascii_uppercase(),
                ];
                ([a, b, c, 0], is_valid_code(&[a, b, c]))
            }
            _ => return Self::DEFAULT,
        };

        if !valid {
            return Self::DEFAULT;
        }

        Self { code }
    }

    /// Build from the raw representation checking only its shape:
    /// 2 uppercase letters or 3 digits, followed by zero padding, or all zero for
    /// `DEFAULT`. A code missing from the current tables is kept.
    #[allow(dead_code)]
    #[inline]
    pub(crate) const fn from_raw_shape(code: [u8; 4]) -> Option<Self> {
        // `as_raw_code` relies on these being ASCII, and `Locale` on their number.
        match code {
            [0, 0, 0, 0]
            | [b'A'..=b'Z', b'A'..=b'Z', 0, 0]
            | [b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', 0] => Some(Self { code }),
            _ => None,
        }
    }

    /// Build from raw bytes known to be a valid code, as the tables hold, without
    /// checking them.
    #[allow(dead_code)]
    #[inline]
    pub(crate) const fn from_raw_unchecked(code: [u8; 4]) -> Self {
        Self { code }
    }

    /// The raw byte-wise representation: the code's ASCII characters padded with
    /// `0`, all zero for `DEFAULT`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::LATIN_AMERICA.to_raw(), *b"419\0");
    /// assert_eq!(Region::DEFAULT.to_raw(), [0; 4]);
    /// ```
    #[inline]
    pub const fn to_raw(&self) -> [u8; 4] {
        self.code
    }

    /// This code, or `other` if this is `DEFAULT`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::DEFAULT.or(Region::LATIN_AMERICA), Region::LATIN_AMERICA);
    /// assert_eq!(Region::WORLD.or(Region::LATIN_AMERICA), Region::WORLD);
    /// ```
    #[inline]
    pub fn or(self, other: Self) -> Self {
        if self.is_default() { other } else { self }
    }

    /// This code, or `DEFAULT` if `f` returns `false` for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// let known = [Region::LATIN_AMERICA];
    /// assert_eq!(Region::LATIN_AMERICA.filter(|region| known.contains(&region)), Region::LATIN_AMERICA);
    /// assert_eq!(Region::WORLD.filter(|region| known.contains(&region)), Region::DEFAULT);
    /// ```
    #[inline]
    pub fn filter(self, f: impl FnOnce(Self) -> bool) -> Self {
        if f(self) { self } else { Self::DEFAULT }
    }

    /// The code as a string, `"default"` for `DEFAULT`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::LATIN_AMERICA.as_str(), "419");
    /// assert_eq!(Region::DEFAULT.as_str(), "default");
    /// ```
    #[inline]
    pub fn as_str(&self) -> &str {
        if self.is_default() {
            return "default";
        }

        self.as_raw_code()
    }

    #[inline]
    fn as_raw_code(&self) -> &str {
        let code = self.code.split(|&b| b == 0).next().unwrap_or_default();

        // SAFETY: Every constructor only stores ASCII and zero padding.
        unsafe { str::from_utf8_unchecked(code) }
    }

    /// Whether this is the `DEFAULT` sentinel.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert!(Region::DEFAULT.is_default());
    /// assert!(!Region::LATIN_AMERICA.is_default());
    /// ```
    #[inline]
    pub const fn is_default(self) -> bool {
        matches!(self.code, [0, 0, 0, 0])
    }

    /// As `parse`, but keeping a code of the stored form that is missing from the
    /// current tables, for reading back what was serialized with others.
    #[allow(dead_code)]
    pub(crate) fn decode(code: &str) -> Result<Self, ParseRegionErr> {
        let error = match Self::parse(code) {
            Err(error) if matches!(error.kind, ParseRegionErrKind::Unknown) => error,
            result => return result,
        };

        let mut raw = [0; 4];

        for (b, o) in code.trim().bytes().zip(&mut raw) {
            *o = b;
        }

        raw.make_ascii_uppercase();

        Self::from_raw_shape(raw).ok_or(error)
    }
}

impl fmt::Display for Region {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// As [`Region::from_code`], but saying why on failure.
///
/// An empty string and `"default"` are errors, so [`Region::DEFAULT`] does not
/// parse back from what it displays as. [`Region::from_stored`] takes both.
impl FromStr for Region {
    type Err = ParseRegionErr;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Self::parse(s)?;

        if value.is_default() {
            return Err(ParseRegionErr::malformed());
        }

        Ok(value)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl serde::Serialize for Region {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// From the string form, keeping a well-formed code that is missing from the
/// tables; see [Serialization](crate#serialization).
#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl<'de> serde::Deserialize<'de> for Region {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = Region;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a region code of 2 letters or 3 digits, or 'default'")
            }

            #[inline]
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Region::decode(v).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::FromColumn<'_> for Region {
    type Type = sqll_core::ty::Integer;

    #[inline]
    fn from_column<S>(stmt: &S, index: sqll_core::ty::Integer) -> sqll_core::Result<Self>
    where
        S: ?Sized + sqll_core::Columns,
    {
        let value = i64::from_column(stmt, index)?;

        // Only the shape is checked, so that a code missing from the
        // current tables still reads.
        if let Ok(value) = u32::try_from(value)
            && let Some(code) = Region::from_raw_shape(value.to_be_bytes())
        {
            return Ok(code);
        }

        Err(sqll_core::Error::mismatch("invalid stored region code"))
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::BindValue for Region {
    #[inline]
    fn bind_value<S>(&self, stmt: &mut S, index: sqll_core::Index) -> sqll_core::Result<()>
    where
        S: ?Sized + sqll_core::Parameters,
    {
        stmt.bind_integer(index, i64::from(u32::from_be_bytes(self.code)))
    }
}

impl Region {
    /// The world (`001`).
    pub const WORLD: Region = Region::from_raw_unchecked(*b"001\0");

    /// Latin America (`419`), as in `es-419`.
    pub const LATIN_AMERICA: Region = Region::from_raw_unchecked(*b"419\0");

    /// Kosovo (`XK`), which has a flag but is not an ISO 3166-1 country.
    #[allow(dead_code)]
    pub(crate) const KOSOVO: Region = Region::from_raw_unchecked(*b"XK\0\0");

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
    /// Use this only to read back a stored or serialized value, where `"default"`
    /// has to round-trip. For anything else, such as user or browser input, use
    /// [`Region::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::from_stored("419"), Some(Region::LATIN_AMERICA));
    /// assert_eq!(Region::from_stored(""), Some(Region::DEFAULT));
    /// assert_eq!(Region::from_stored("USA"), None);
    /// ```
    #[inline]
    pub fn from_stored(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Region::from_stored`], saying why on failure.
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
    /// [`Region::from_stored`], but never returns [`Region::DEFAULT`]: an empty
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
        Self::from_stored(code).filter(|region| !region.is_default())
    }

    /// The table [`Entry`] for this region, or `None` for [`Region::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::WORLD.to_iso().unwrap().name(), "world");
    /// assert_eq!(Region::DEFAULT.to_iso(), None);
    /// ```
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

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn constants_are_in_the_table() {
        for code in [Region::WORLD, Region::LATIN_AMERICA, Region::KOSOVO] {
            assert_eq!(Region::new(&code.to_raw()), code);
            assert!(!code.is_default());
        }
    }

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

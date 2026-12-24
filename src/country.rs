//! ISO 3166-1 countries: the [`Country`] value type and the table it is
//! validated against.
//!
//! The table holds every ISO 3166-1 country with its alpha-2, alpha-3 and
//! numeric codes, English name, and UN M49 region and sub-region, from
//! [Unicode CLDR]. See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//!
//! # Examples
//!
//! ```
//! use koine::Country;
//!
//! let sweden: Country = "se".parse()?;
//! assert_eq!(sweden.to_string(), "SE");
//!
//! let entry = sweden.to_iso().unwrap();
//! assert_eq!(entry.name(), "Sweden");
//! assert_eq!(entry.alpha3(), "SWE");
//! assert_eq!(entry.numeric(), 752);
//! assert_eq!(entry.region().unwrap().name(), Some("Europe"));
//! assert_eq!(entry.sub_region().unwrap().name(), Some("Northern Europe"));
//! # Ok::<_, koine::country::ParseCountryErr>(())
//! ```

use core::fmt;
use core::str::FromStr;

use koine_data::country as data;

use crate::Region;

/// A single ISO 3166-1 country in the table.
///
/// # Examples
///
/// ```
/// let sweden = koine::country::by_alpha2("SE").unwrap();
/// assert_eq!(sweden.alpha3(), "SWE");
/// assert_eq!(sweden.name(), "Sweden");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: data::Entry,
}

impl Entry {
    /// The ISO 3166-1 alpha-2 code, uppercase.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine::country::by_alpha3("SWE").unwrap();
    /// assert_eq!(sweden.alpha2(), "SE");
    /// ```
    #[inline]
    pub fn alpha2(&self) -> &str {
        self.data.alpha2()
    }

    /// The ISO 3166-1 alpha-3 code, uppercase.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.alpha3(), "SWE");
    /// ```
    #[inline]
    pub fn alpha3(&self) -> &str {
        self.data.alpha3()
    }

    /// The ISO 3166-1 numeric code, the same as its UN M49 code. Written with
    /// three digits, as in `format!("{:03}", entry.numeric())`.
    ///
    /// # Examples
    ///
    /// ```
    /// let albania = koine::country::by_alpha2("AL").unwrap();
    /// assert_eq!(albania.numeric(), 8);
    /// assert_eq!(format!("{:03}", albania.numeric()), "008");
    /// ```
    #[inline]
    pub fn numeric(&self) -> u16 {
        self.data.numeric()
    }

    /// The English name, as CLDR spells it.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.name(), "Sweden");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.data.name()
    }

    /// The UN M49 region (Africa, Americas, Asia, Europe or Oceania), where
    /// CLDR places the country in one.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.region().unwrap().name(), Some("Europe"));
    /// ```
    #[inline]
    pub fn region(&self) -> Option<Region> {
        self.data.region().map(Region::from_table)
    }

    /// The UN M49 sub-region (for example Northern Europe or Western Africa),
    /// where CLDR places the country in one.
    ///
    /// # Examples
    ///
    /// ```
    /// let sweden = koine::country::by_alpha2("SE").unwrap();
    /// assert_eq!(sweden.sub_region().unwrap().name(), Some("Northern Europe"));
    /// ```
    #[inline]
    pub fn sub_region(&self) -> Option<Region> {
        self.data.sub_region().map(Region::from_table)
    }
}

impl fmt::Debug for Entry {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.data.fmt(f)
    }
}

/// Whether the given bytes are an ISO 3166-1 alpha-2 code in the table (two
/// uppercase ASCII letters).
///
/// # Examples
///
/// ```
/// assert!(koine::country::is_valid_alpha2(b"US"));
/// assert!(!koine::country::is_valid_alpha2(b"us"));
/// assert!(!koine::country::is_valid_alpha2(b"ZZ"));
/// ```
pub const fn is_valid_alpha2(alpha2: &[u8]) -> bool {
    data::is_valid_alpha2(alpha2)
}

/// Look up a country by its uppercase alpha-2 code.
///
/// The lookup is case-sensitive; pass an uppercase code such as `"US"`, or
/// parse a [`Country`] for any case.
///
/// # Examples
///
/// ```
/// let us = koine::country::by_alpha2("US").unwrap();
/// assert_eq!(us.name(), "United States");
///
/// assert!(koine::country::by_alpha2("us").is_none());
/// assert!(koine::country::by_alpha2("ZZ").is_none());
/// ```
pub fn by_alpha2(alpha2: &str) -> Option<Entry> {
    data::by_alpha2(alpha2).map(|data| Entry { data })
}

/// Look up a country by its uppercase alpha-3 code.
///
/// # Examples
///
/// ```
/// assert_eq!(koine::country::by_alpha3("USA").unwrap().alpha2(), "US");
/// assert!(koine::country::by_alpha3("usa").is_none());
/// ```
pub fn by_alpha3(alpha3: &str) -> Option<Entry> {
    data::by_alpha3(alpha3).map(|data| Entry { data })
}

/// Look up a country by its numeric code.
///
/// # Examples
///
/// ```
/// assert_eq!(koine::country::by_numeric(840).unwrap().alpha2(), "US");
/// assert!(koine::country::by_numeric(150).is_none(), "Europe is no country");
/// ```
pub fn by_numeric(numeric: u16) -> Option<Entry> {
    data::by_numeric(numeric).map(|data| Entry { data })
}

/// Iterate over every country, ordered by alpha-2 code.
///
/// # Examples
///
/// ```
/// assert!(koine::country::iter().any(|c| c.alpha2() == "US"));
/// assert!(koine::country::iter().is_sorted_by(|a, b| a.alpha2() < b.alpha2()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().map(|data| Entry { data })
}

/// A country identified by its ISO 3166-1 alpha-2 code, stored as four
/// bytes: the two ASCII letters followed by `0` padding.
///
/// The all-zero value is [`Country::DEFAULT`], a sentinel for "no
/// country". It is never a real country.
///
/// It displays as its uppercase alpha-2 code and parses from one in any
/// case.
///
/// # Examples
///
/// ```
/// use koine::Country;
///
/// assert_eq!("gb".parse::<Country>()?, Country::GB);
/// assert_eq!(Country::GB.to_string(), "GB");
/// assert!("".parse::<Country>().is_err());
/// assert!("ZZ".parse::<Country>().is_err());
///
/// // `DEFAULT` does not parse back, but `from_stored` reads it.
/// assert_eq!(Country::DEFAULT.to_string(), "default");
/// assert!("default".parse::<Country>().is_err());
/// assert_eq!(Country::from_stored("default"), Some(Country::DEFAULT));
/// # Ok::<_, koine::country::ParseCountryErr>(())
/// ```
///
/// The in-memory representation is the code's bytes directly. The only place the
/// bytes are turned into an integer is the `sqll` conversion, which pins the byte
/// order so the stored value is the same whatever the host's endianness; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Country {
    code: [u8; 4],
}

/// Error produced when a string cannot be parsed as a [`Country`].
///
/// [`kind`](ParseCountryErr::kind) says whether the code was unknown or
/// not a code at all.
///
/// # Examples
///
/// ```
/// use koine::Country;
/// use koine::country::ParseCountryErrKind;
///
/// let err = "ZZ".parse::<Country>().unwrap_err();
/// assert_eq!(err.kind(), ParseCountryErrKind::Unknown);
/// assert_eq!(err.to_string(), "unknown country code");
///
/// let err = "USA".parse::<Country>().unwrap_err();
/// assert_eq!(err.kind(), ParseCountryErrKind::Malformed);
/// assert_eq!(err.to_string(), "malformed country code");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseCountryErr {
    kind: ParseCountryErrKind,
}

/// How a string failed to parse as a [`Country`], from
/// [`ParseCountryErr::kind`].
///
/// # Examples
///
/// ```
/// use koine::Country;
/// use koine::country::ParseCountryErrKind;
///
/// let kind = |code: &str| code.parse::<Country>().unwrap_err().kind();
/// assert_eq!(kind("ZZ"), ParseCountryErrKind::Unknown);
/// assert_eq!(kind("USA"), ParseCountryErrKind::Malformed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseCountryErrKind {
    /// A 2-letter code that is not an assigned ISO 3166-1 alpha-2 code,
    /// such as `"ZZ"`.
    Unknown,
    /// Not a 2-letter code, such as `"USA"` or `"U1"`.
    Malformed,
}

impl ParseCountryErr {
    /// Which way the input was wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    /// use koine::country::ParseCountryErrKind;
    ///
    /// let error = "ZZ".parse::<Country>().unwrap_err();
    /// assert_eq!(error.kind(), ParseCountryErrKind::Unknown);
    /// ```
    #[inline]
    pub const fn kind(&self) -> ParseCountryErrKind {
        self.kind
    }

    #[inline]
    const fn unknown() -> Self {
        Self {
            kind: ParseCountryErrKind::Unknown,
        }
    }

    #[inline]
    const fn malformed() -> Self {
        Self {
            kind: ParseCountryErrKind::Malformed,
        }
    }
}

impl fmt::Display for ParseCountryErr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            ParseCountryErrKind::Unknown => "unknown country code",
            ParseCountryErrKind::Malformed => "malformed country code",
        })
    }
}

impl core::error::Error for ParseCountryErr {}

impl Country {
    /// The sentinel for "no value": never a real code. It displays as
    /// `"default"`, which does not parse back: read that with
    /// [`Country::from_stored`].
    pub const DEFAULT: Country = Country { code: [0; 4] };

    /// Build a country from its raw representation, in any case.
    ///
    /// If the input is not an ISO 3166-1 alpha-2 code in the table, returns
    /// [`Country::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::new(b"US"), Country::US);
    /// assert_eq!(Country::new(b"us"), Country::US);
    /// assert_eq!(Country::new(b"ZZ"), Country::DEFAULT);
    /// ```
    #[inline]
    pub const fn new(bytes: &[u8]) -> Self {
        let [a, b] = match *bytes {
            [a, b] | [a, b, 0] | [a, b, 0, 0] => [a.to_ascii_uppercase(), b.to_ascii_uppercase()],
            _ => return Self::DEFAULT,
        };

        if !is_valid_alpha2(&[a, b]) {
            return Self::DEFAULT;
        }

        Self { code: [a, b, 0, 0] }
    }

    /// Build from the raw representation checking only its shape:
    /// 2 uppercase letters followed by zero padding, or all zero for
    /// `DEFAULT`. A code missing from the current tables is kept.
    #[allow(dead_code)]
    #[inline]
    pub(crate) const fn from_raw_shape(code: [u8; 4]) -> Option<Self> {
        // `as_raw_code` relies on these being ASCII, and `Locale` on their number.
        match code {
            [0, 0, 0, 0] | [b'A'..=b'Z', b'A'..=b'Z', 0, 0] => Some(Self { code }),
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
    /// use koine::Country;
    ///
    /// assert_eq!(Country::US.to_raw(), *b"US\0\0");
    /// assert_eq!(Country::DEFAULT.to_raw(), [0; 4]);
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
    /// use koine::Country;
    ///
    /// assert_eq!(Country::DEFAULT.or(Country::US), Country::US);
    /// assert_eq!(Country::GB.or(Country::US), Country::GB);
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
    /// use koine::Country;
    ///
    /// let known = [Country::US];
    /// assert_eq!(Country::US.filter(|country| known.contains(&country)), Country::US);
    /// assert_eq!(Country::GB.filter(|country| known.contains(&country)), Country::DEFAULT);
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
    /// use koine::Country;
    ///
    /// assert_eq!(Country::US.as_str(), "US");
    /// assert_eq!(Country::DEFAULT.as_str(), "default");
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
    /// use koine::Country;
    ///
    /// assert!(Country::DEFAULT.is_default());
    /// assert!(!Country::US.is_default());
    /// ```
    #[inline]
    pub const fn is_default(self) -> bool {
        matches!(self.code, [0, 0, 0, 0])
    }

    /// As `parse`, but keeping a code of the stored form that is missing from the
    /// current tables, for reading back what was serialized with others.
    #[allow(dead_code)]
    pub(crate) fn decode(code: &str) -> Result<Self, ParseCountryErr> {
        let error = match Self::parse(code) {
            Err(error) if matches!(error.kind, ParseCountryErrKind::Unknown) => error,
            result => return result,
        };

        let mut raw = [0; 4];

        for (b, o) in code.trim().bytes().zip(&mut raw) {
            *o = b;
        }

        raw.make_ascii_uppercase();

        Self::from_raw_shape(raw).ok_or(error)
    }

    /// Copy `input` into `buf` with normalized case, or `None` if it is too long
    /// or not alphabetic.
    fn normalize<'a>(buf: &'a mut [u8; 4], input: &str) -> Option<&'a str> {
        let out = buf.get_mut(..input.len())?;
        out.copy_from_slice(input.as_bytes());

        if !out.iter().all(u8::is_ascii_alphabetic) {
            return None;
        }

        out.make_ascii_uppercase();

        str::from_utf8(out).ok()
    }
}

impl fmt::Display for Country {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// As [`Country::from_code`], but saying why on failure.
///
/// An empty string and `"default"` are errors, so [`Country::DEFAULT`] does not
/// parse back from what it displays as. [`Country::from_stored`] takes both.
impl FromStr for Country {
    type Err = ParseCountryErr;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Self::parse(s)?;

        if value.is_default() {
            return Err(ParseCountryErr::malformed());
        }

        Ok(value)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl serde::Serialize for Country {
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
impl<'de> serde::Deserialize<'de> for Country {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = Country;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a 2-letter ISO 3166-1 country code or 'default'")
            }

            #[inline]
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Country::decode(v).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::FromColumn<'_> for Country {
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
            && let Some(code) = Country::from_raw_shape(value.to_be_bytes())
        {
            return Ok(code);
        }

        Err(sqll_core::Error::mismatch("invalid stored country code"))
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::BindValue for Country {
    #[inline]
    fn bind_value<S>(&self, stmt: &mut S, index: sqll_core::Index) -> sqll_core::Result<()>
    where
        S: ?Sized + sqll_core::Parameters,
    {
        stmt.bind_integer(index, i64::from(u32::from_be_bytes(self.code)))
    }
}

impl Country {
    /// United States (`US`).
    pub const US: Country = Country::from_raw_unchecked(*b"US\0\0");

    /// United Kingdom (`GB`).
    pub const GB: Country = Country::from_raw_unchecked(*b"GB\0\0");

    /// Japan (`JP`).
    pub const JP: Country = Country::from_raw_unchecked(*b"JP\0\0");

    /// Build from a 2-letter ISO 3166-1 alpha-2 code (case-insensitive). An
    /// empty string or `"default"` maps to [`Country::DEFAULT`]. Returns
    /// `None` for anything else.
    ///
    /// Use this only to read back a stored or serialized value, where `"default"`
    /// has to round-trip. For anything else, such as user or browser input, use
    /// [`Country::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::from_stored("us"), Some(Country::US));
    /// assert_eq!(Country::from_stored(""), Some(Country::DEFAULT));
    /// assert_eq!(Country::from_stored("USA"), None);
    /// ```
    #[inline]
    pub fn from_stored(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Country::from_stored`], saying why on failure.
    pub(crate) fn parse(code: &str) -> Result<Self, ParseCountryErr> {
        let code = code.trim();

        if code.is_empty() || code.eq_ignore_ascii_case("default") {
            return Ok(Self::DEFAULT);
        }

        let mut bytes = [0u8; 4];

        let Some(upper) = Self::normalize(&mut bytes, code) else {
            return Err(ParseCountryErr::malformed());
        };

        match *upper.as_bytes() {
            [a, b] if is_valid_alpha2(&[a, b]) => Ok(Self { code: [a, b, 0, 0] }),
            [_, _] => Err(ParseCountryErr::unknown()),
            _ => Err(ParseCountryErr::malformed()),
        }
    }

    /// Build from a 2-letter ISO 3166-1 alpha-2 code (case-insensitive),
    /// like [`Country::from_stored`], but never returns [`Country::DEFAULT`]:
    /// an empty string or `"default"` gives `None`.
    ///
    /// Use this for input that must name a real country, such as user or
    /// browser input.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::from_code("us"), Some(Country::US));
    /// assert_eq!(Country::from_code(""), None);
    /// assert_eq!(Country::from_code("default"), None);
    /// assert_eq!(Country::from_code("USA"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Self> {
        Self::from_stored(code).filter(|country| !country.is_default())
    }

    /// The table [`Entry`] for this country, or `None` for
    /// [`Country::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::JP.to_iso().unwrap().alpha3(), "JPN");
    /// assert_eq!(Country::DEFAULT.to_iso(), None);
    /// ```
    #[inline]
    pub fn to_iso(&self) -> Option<Entry> {
        if self.is_default() {
            return None;
        }

        by_alpha2(self.as_raw_code())
    }

    /// The [`Region`] of this country, which a [`Locale`](crate::Locale) can be
    /// for.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Region};
    ///
    /// assert_eq!(Country::US.to_region(), Region::new(b"US"));
    /// assert_eq!(Country::DEFAULT.to_region(), Region::DEFAULT);
    /// ```
    #[inline]
    pub const fn to_region(&self) -> Region {
        Region::from_raw_unchecked(self.to_raw())
    }

    /// The English name, as CLDR spells it, or `None` for
    /// [`Country::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::US.name(), Some("United States"));
    /// assert_eq!(Country::DEFAULT.name(), None);
    /// ```
    pub fn name(&self) -> Option<&'static str> {
        Some(self.to_iso()?.name())
    }
}

/// Formats as `Country(GB)`, naming the type around the stored code.
/// [`Country::DEFAULT`] shows its stored form, `Country(default)`.
impl fmt::Debug for Country {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Country({self})")
    }
}

impl Entry {
    /// The [`Country`] of this entry, never [`Country::DEFAULT`].
    ///
    /// Every entry in the table holds a valid alpha-2 code, so unlike parsing
    /// [`Entry::alpha2`] this cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// let us = koine::country::by_alpha3("USA").unwrap();
    /// assert_eq!(us.to_country(), Country::US);
    /// assert_eq!(Country::from(us), Country::US);
    /// ```
    #[inline]
    pub fn to_country(&self) -> Country {
        match *self.alpha2().as_bytes() {
            [a, b] => Country::from_raw_unchecked([a, b, 0, 0]),
            _ => Country::DEFAULT,
        }
    }
}

impl From<Entry> for Country {
    /// The entry's country, as [`Entry::to_country`].
    #[inline]
    fn from(entry: Entry) -> Self {
        entry.to_country()
    }
}

impl PartialEq<Entry> for Country {
    #[inline]
    fn eq(&self, other: &Entry) -> bool {
        self.as_raw_code() == other.alpha2()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn constants_are_in_the_table() {
        for code in [Country::US, Country::GB, Country::JP] {
            assert_eq!(Country::new(&code.to_raw()), code);
            assert!(!code.is_default());
        }
    }

    #[test]
    fn debug_names_the_type() {
        assert_eq!(alloc::format!("{:?}", Country::US), "Country(US)");
        assert_eq!(alloc::format!("{:?}", Country::DEFAULT), "Country(default)");
    }

    use alloc::string::ToString;

    use super::*;

    #[test]
    fn every_country_round_trips() {
        for entry in iter() {
            let country = entry.to_country();
            assert!(!country.is_default(), "{entry:?}");
            assert_eq!(country, Country::new(entry.alpha2().as_bytes()));
            assert_eq!(country, entry);
            assert_eq!(country.to_iso(), Some(entry));
            assert_eq!(country.to_string().parse::<Country>(), Ok(country));
            assert_eq!(by_alpha3(entry.alpha3()), Some(entry));
            assert_eq!(by_numeric(entry.numeric()), Some(entry));
        }
    }
}

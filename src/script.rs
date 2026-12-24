//! ISO 15924 scripts: the [`Script`] value type and the table it is validated
//! against.
//!
//! The table holds every ISO 15924 script [Unicode CLDR] names in English,
//! except the private use codes. See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//!
//! # Examples
//!
//! ```
//! use koine::Script;
//!
//! let traditional: Script = "hant".parse()?;
//! assert_eq!(traditional, Script::HANT);
//! assert_eq!(traditional.to_string(), "Hant");
//! assert_eq!(traditional.name(), Some("Traditional Han"));
//! # Ok::<_, koine::script::ParseScriptErr>(())
//! ```

use core::fmt;
use core::str::FromStr;

use koine_data::script as data;

/// A single ISO 15924 script in the table.
///
/// # Examples
///
/// ```
/// let hant = koine::script::by_code("Hant").unwrap();
/// assert_eq!(hant.name(), "Traditional Han");
/// assert_eq!(hant.qualifier(), "Traditional");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: data::Entry,
}

impl Entry {
    /// The 4-letter ISO 15924 code, in title case.
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.code(), "Hant");
    /// ```
    #[inline]
    pub fn code(&self) -> &str {
        self.data.code()
    }

    /// The English name of the script on its own, as CLDR spells it, such as
    /// `Traditional Han`.
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.name(), "Traditional Han");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.data.name()
    }

    /// The English name of the script beside a language, as CLDR spells it,
    /// such as the `Traditional` of `Chinese (Traditional)`. For most scripts
    /// it is the same as [`Entry::name`].
    ///
    /// # Examples
    ///
    /// ```
    /// let hant = koine::script::by_code("Hant").unwrap();
    /// assert_eq!(hant.qualifier(), "Traditional");
    ///
    /// let latin = koine::script::by_code("Latn").unwrap();
    /// assert_eq!(latin.qualifier(), "Latin");
    /// ```
    #[inline]
    pub fn qualifier(&self) -> &'static str {
        self.data.qualifier()
    }
}

impl fmt::Debug for Entry {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.data.fmt(f)
    }
}

/// Whether the given bytes are an ISO 15924 code in the table (four ASCII
/// letters in title case).
///
/// # Examples
///
/// ```
/// assert!(koine::script::is_valid_code(b"Latn"));
/// assert!(!koine::script::is_valid_code(b"latn"));
/// assert!(!koine::script::is_valid_code(b"Abcd"));
/// ```
pub const fn is_valid_code(code: &[u8]) -> bool {
    data::is_valid_code(code)
}

/// Look up a script by its title case ISO 15924 code.
///
/// The lookup is case-sensitive; pass a title case code such as `"Latn"`, or
/// parse a [`Script`] for any case.
///
/// # Examples
///
/// ```
/// let latin = koine::script::by_code("Latn").unwrap();
/// assert_eq!(latin.name(), "Latin");
///
/// assert!(koine::script::by_code("latn").is_none());
/// assert!(koine::script::by_code("Abcd").is_none());
/// ```
pub fn by_code(code: &str) -> Option<Entry> {
    data::by_code(code).map(|data| Entry { data })
}

/// Iterate over every script, ordered by code.
///
/// # Examples
///
/// ```
/// assert!(koine::script::iter().any(|s| s.code() == "Latn"));
/// assert!(koine::script::iter().is_sorted_by(|a, b| a.code() < b.code()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().map(|data| Entry { data })
}

/// A script identified by its ISO 15924 code, stored as its four ASCII
/// letters.
///
/// The all-zero value is [`Script::DEFAULT`], a sentinel for "no script
/// given". It is never a real script.
///
/// It displays as its title case code and parses from one in any case.
///
/// # Examples
///
/// ```
/// use koine::Script;
///
/// assert_eq!("LATN".parse::<Script>()?, Script::LATN);
/// assert_eq!(Script::LATN.to_string(), "Latn");
/// assert!("".parse::<Script>().is_err());
/// assert!("Abcd".parse::<Script>().is_err());
///
/// // `DEFAULT` does not parse back, but `from_stored` reads it.
/// assert_eq!(Script::DEFAULT.to_string(), "default");
/// assert!("default".parse::<Script>().is_err());
/// assert_eq!(Script::from_stored("default"), Some(Script::DEFAULT));
/// # Ok::<_, koine::script::ParseScriptErr>(())
/// ```
///
/// The in-memory representation is the code's bytes directly. The only place the
/// bytes are turned into an integer is the `sqll` conversion, which pins the byte
/// order so the stored value is the same whatever the host's endianness; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Script {
    code: [u8; 4],
}

/// Error produced when a string cannot be parsed as a [`Script`].
///
/// [`kind`](ParseScriptErr::kind) says whether the code was unknown or
/// not a code at all.
///
/// # Examples
///
/// ```
/// use koine::Script;
/// use koine::script::ParseScriptErrKind;
///
/// let err = "Abcd".parse::<Script>().unwrap_err();
/// assert_eq!(err.kind(), ParseScriptErrKind::Unknown);
/// assert_eq!(err.to_string(), "unknown script code");
///
/// let err = "Latin".parse::<Script>().unwrap_err();
/// assert_eq!(err.kind(), ParseScriptErrKind::Malformed);
/// assert_eq!(err.to_string(), "malformed script code");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseScriptErr {
    kind: ParseScriptErrKind,
}

/// How a string failed to parse as a [`Script`], from
/// [`ParseScriptErr::kind`].
///
/// # Examples
///
/// ```
/// use koine::Script;
/// use koine::script::ParseScriptErrKind;
///
/// let kind = |code: &str| code.parse::<Script>().unwrap_err().kind();
/// assert_eq!(kind("Abcd"), ParseScriptErrKind::Unknown);
/// assert_eq!(kind("Latin"), ParseScriptErrKind::Malformed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseScriptErrKind {
    /// A 4-letter code that is not in the ISO 15924 table, such as
    /// `"Abcd"`.
    Unknown,
    /// Not a 4-letter code, such as `"Latin"` or `"Lat1"`.
    Malformed,
}

impl ParseScriptErr {
    /// Which way the input was wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    /// use koine::script::ParseScriptErrKind;
    ///
    /// let error = "Abcd".parse::<Script>().unwrap_err();
    /// assert_eq!(error.kind(), ParseScriptErrKind::Unknown);
    /// ```
    #[inline]
    pub const fn kind(&self) -> ParseScriptErrKind {
        self.kind
    }

    #[inline]
    const fn unknown() -> Self {
        Self {
            kind: ParseScriptErrKind::Unknown,
        }
    }

    #[inline]
    const fn malformed() -> Self {
        Self {
            kind: ParseScriptErrKind::Malformed,
        }
    }
}

impl fmt::Display for ParseScriptErr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            ParseScriptErrKind::Unknown => "unknown script code",
            ParseScriptErrKind::Malformed => "malformed script code",
        })
    }
}

impl core::error::Error for ParseScriptErr {}

impl Script {
    /// The sentinel for "no value": never a real code. It displays as
    /// `"default"`, which does not parse back: read that with
    /// [`Script::from_stored`].
    pub const DEFAULT: Script = Script { code: [0; 4] };

    /// Build a script from its raw representation, in any case.
    ///
    /// If the input is not an ISO 15924 code in the table, returns
    /// [`Script::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::new(b"Latn"), Script::LATN);
    /// assert_eq!(Script::new(b"latn"), Script::LATN);
    /// assert_eq!(Script::new(b"Abcd"), Script::DEFAULT);
    /// ```
    #[inline]
    pub const fn new(bytes: &[u8]) -> Self {
        let [a, b, c, d] = *bytes else {
            return Self::DEFAULT;
        };

        let code = [
            a.to_ascii_uppercase(),
            b.to_ascii_lowercase(),
            c.to_ascii_lowercase(),
            d.to_ascii_lowercase(),
        ];

        if !is_valid_code(&code) {
            return Self::DEFAULT;
        }

        Self { code }
    }

    /// Build from the raw representation checking only its shape:
    /// 4 letters in title case, or all zero for
    /// `DEFAULT`. A code missing from the current tables is kept.
    #[allow(dead_code)]
    #[inline]
    pub(crate) const fn from_raw_shape(code: [u8; 4]) -> Option<Self> {
        // `as_raw_code` relies on these being ASCII, and `Locale` on their number.
        match code {
            [0, 0, 0, 0] | [b'A'..=b'Z', b'a'..=b'z', b'a'..=b'z', b'a'..=b'z'] => {
                Some(Self { code })
            }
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
    /// use koine::Script;
    ///
    /// assert_eq!(Script::LATN.to_raw(), *b"Latn");
    /// assert_eq!(Script::DEFAULT.to_raw(), [0; 4]);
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
    /// use koine::Script;
    ///
    /// assert_eq!(Script::DEFAULT.or(Script::LATN), Script::LATN);
    /// assert_eq!(Script::CYRL.or(Script::LATN), Script::CYRL);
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
    /// use koine::Script;
    ///
    /// let known = [Script::LATN];
    /// assert_eq!(Script::LATN.filter(|script| known.contains(&script)), Script::LATN);
    /// assert_eq!(Script::CYRL.filter(|script| known.contains(&script)), Script::DEFAULT);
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
    /// use koine::Script;
    ///
    /// assert_eq!(Script::LATN.as_str(), "Latn");
    /// assert_eq!(Script::DEFAULT.as_str(), "default");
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
    /// use koine::Script;
    ///
    /// assert!(Script::DEFAULT.is_default());
    /// assert!(!Script::LATN.is_default());
    /// ```
    #[inline]
    pub const fn is_default(self) -> bool {
        matches!(self.code, [0, 0, 0, 0])
    }

    /// As `parse`, but keeping a code of the stored form that is missing from the
    /// current tables, for reading back what was serialized with others.
    #[allow(dead_code)]
    pub(crate) fn decode(code: &str) -> Result<Self, ParseScriptErr> {
        let error = match Self::parse(code) {
            Err(error) if matches!(error.kind, ParseScriptErrKind::Unknown) => error,
            result => return result,
        };

        let mut raw = [0; 4];

        for (b, o) in code.trim().bytes().zip(&mut raw) {
            *o = b;
        }

        raw.make_ascii_lowercase();
        let [first, ..] = &mut raw;
        first.make_ascii_uppercase();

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

        out.make_ascii_lowercase();

        if let [first, ..] = out {
            first.make_ascii_uppercase();
        }

        str::from_utf8(out).ok()
    }
}

impl fmt::Display for Script {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// As [`Script::from_code`], but saying why on failure.
///
/// An empty string and `"default"` are errors, so [`Script::DEFAULT`] does not
/// parse back from what it displays as. [`Script::from_stored`] takes both.
impl FromStr for Script {
    type Err = ParseScriptErr;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Self::parse(s)?;

        if value.is_default() {
            return Err(ParseScriptErr::malformed());
        }

        Ok(value)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl serde::Serialize for Script {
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
impl<'de> serde::Deserialize<'de> for Script {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = Script;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a 4-letter ISO 15924 script code or 'default'")
            }

            #[inline]
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Script::decode(v).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::FromColumn<'_> for Script {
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
            && let Some(code) = Script::from_raw_shape(value.to_be_bytes())
        {
            return Ok(code);
        }

        Err(sqll_core::Error::mismatch("invalid stored script code"))
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::BindValue for Script {
    #[inline]
    fn bind_value<S>(&self, stmt: &mut S, index: sqll_core::Index) -> sqll_core::Result<()>
    where
        S: ?Sized + sqll_core::Parameters,
    {
        stmt.bind_integer(index, i64::from(u32::from_be_bytes(self.code)))
    }
}

impl Script {
    /// Cyrillic (`Cyrl`).
    pub const CYRL: Script = Script::from_raw_unchecked(*b"Cyrl");

    /// Simplified Han (`Hans`).
    pub const HANS: Script = Script::from_raw_unchecked(*b"Hans");

    /// Traditional Han (`Hant`).
    pub const HANT: Script = Script::from_raw_unchecked(*b"Hant");

    /// Latin (`Latn`).
    pub const LATN: Script = Script::from_raw_unchecked(*b"Latn");

    /// Build from a 4-letter ISO 15924 code (case-insensitive). An empty
    /// string or `"default"` maps to [`Script::DEFAULT`]. Returns `None` for
    /// anything else.
    ///
    /// Use this only to read back a stored or serialized value, where `"default"`
    /// has to round-trip. For anything else, such as user or browser input, use
    /// [`Script::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::from_stored("latn"), Some(Script::LATN));
    /// assert_eq!(Script::from_stored(""), Some(Script::DEFAULT));
    /// assert_eq!(Script::from_stored("Latin"), None);
    /// ```
    #[inline]
    pub fn from_stored(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Script::from_stored`], saying why on failure.
    pub(crate) fn parse(code: &str) -> Result<Self, ParseScriptErr> {
        let code = code.trim();

        if code.is_empty() || code.eq_ignore_ascii_case("default") {
            return Ok(Self::DEFAULT);
        }

        let mut bytes = [0u8; 4];

        match Self::normalize(&mut bytes, code) {
            Some(title) if title.len() == 4 => {}
            _ => return Err(ParseScriptErr::malformed()),
        }

        if !is_valid_code(&bytes) {
            return Err(ParseScriptErr::unknown());
        }

        Ok(Self { code: bytes })
    }

    /// Build from a 4-letter ISO 15924 code (case-insensitive), like
    /// [`Script::from_stored`], but never returns [`Script::DEFAULT`]: an empty
    /// string or `"default"` gives `None`.
    ///
    /// Use this for input that must name a real script, such as user or
    /// browser input.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::from_code("latn"), Some(Script::LATN));
    /// assert_eq!(Script::from_code(""), None);
    /// assert_eq!(Script::from_code("default"), None);
    /// assert_eq!(Script::from_code("Latin"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Self> {
        Self::from_stored(code).filter(|script| !script.is_default())
    }

    /// The table [`Entry`] for this script, or `None` for
    /// [`Script::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::LATN.to_iso().unwrap().name(), "Latin");
    /// assert_eq!(Script::DEFAULT.to_iso(), None);
    /// ```
    #[inline]
    pub fn to_iso(&self) -> Option<Entry> {
        if self.is_default() {
            return None;
        }

        by_code(self.as_raw_code())
    }

    /// The English name of the script on its own, as CLDR spells it, or
    /// `None` for [`Script::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::CYRL.name(), Some("Cyrillic"));
    /// assert_eq!(Script::HANT.name(), Some("Traditional Han"));
    /// assert_eq!(Script::DEFAULT.name(), None);
    /// ```
    pub fn name(&self) -> Option<&'static str> {
        Some(self.to_iso()?.name())
    }
}

/// Formats as `Script(Latn)`, naming the type around the stored code.
/// [`Script::DEFAULT`] shows its stored form, `Script(default)`.
impl fmt::Debug for Script {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Script({self})")
    }
}

impl Entry {
    /// The [`Script`] of this entry, never [`Script::DEFAULT`].
    ///
    /// Every entry in the table holds a valid code, so unlike parsing
    /// [`Entry::code`] this cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// let latin = koine::script::by_code("Latn").unwrap();
    /// assert_eq!(latin.to_script(), Script::LATN);
    /// assert_eq!(Script::from(latin), Script::LATN);
    /// ```
    #[inline]
    pub fn to_script(&self) -> Script {
        match *self.code().as_bytes() {
            [a, b, c, d] => Script::from_raw_unchecked([a, b, c, d]),
            _ => Script::DEFAULT,
        }
    }
}

impl From<Entry> for Script {
    /// The entry's script, as [`Entry::to_script`].
    #[inline]
    fn from(entry: Entry) -> Self {
        entry.to_script()
    }
}

impl PartialEq<Entry> for Script {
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
        for code in [Script::CYRL, Script::HANS, Script::HANT, Script::LATN] {
            assert_eq!(Script::new(&code.to_raw()), code);
            assert!(!code.is_default());
        }
    }

    #[test]
    fn debug_names_the_type() {
        assert_eq!(alloc::format!("{:?}", Script::LATN), "Script(Latn)");
        assert_eq!(alloc::format!("{:?}", Script::DEFAULT), "Script(default)");
    }

    #[test]
    fn every_script_round_trips() {
        for entry in iter() {
            let script = entry.to_script();
            assert!(!script.is_default(), "{entry:?}");
            assert_eq!(script, Script::new(entry.code().as_bytes()));
            assert_eq!(script, entry);
            assert_eq!(script.to_iso(), Some(entry));
            assert_eq!(script.to_string().parse::<Script>(), Ok(script));
            assert_eq!(Script::from_raw_shape(script.to_raw()), Some(script));
        }
    }

    #[test]
    fn parses_any_case() {
        for code in ["hant", "HANT", "Hant", "hANT"] {
            assert_eq!(code.parse::<Script>(), Ok(Script::HANT), "{code}");
        }
    }
}

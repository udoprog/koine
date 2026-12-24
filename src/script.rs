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

use koine_data::script as data;

/// A single ISO 15924 script in the table.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: &'static data::Entry,
}

impl Entry {
    /// The 4-letter ISO 15924 code, in title case.
    #[inline]
    pub const fn code(&self) -> &'static str {
        self.data.code
    }

    /// The English name of the script on its own, as CLDR spells it, such as
    /// `Traditional Han`.
    #[inline]
    pub const fn name(&self) -> &'static str {
        self.data.name
    }

    /// The English name of the script beside a language, as CLDR spells it,
    /// such as the `Traditional` of `Chinese (Traditional)`. For most scripts
    /// it is the same as [`Entry::name`].
    #[inline]
    pub const fn qualifier(&self) -> &'static str {
        self.data.qualifier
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
/// assert!(koine::script::iter().is_sorted_by_key(|s| s.code()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().iter().map(|data| Entry { data })
}

define_code! {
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
    /// assert_eq!("default".parse::<Script>()?, Script::DEFAULT);
    /// assert!("Abcd".parse::<Script>().is_err());
    /// # Ok::<_, koine::script::ParseScriptErr>(())
    /// ```
    pub struct Script;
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
    pub struct ParseScriptErr;
    /// How a string failed to parse as a [`Script`], from
    /// [`ParseScriptErr::kind`].
    pub enum ParseScriptErrKind {
        /// A 4-letter code that is not in the ISO 15924 table, such as
        /// `"Abcd"`.
        Unknown("unknown script code"),
        /// Not a 4-letter code, such as `"Latin"` or `"Lat1"`.
        Malformed("malformed script code"),
    }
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
    const fn new valid by is_valid_code;
    letters 4;
    case to_title, is_title;
    expecting "a 4-letter ISO 15924 script code or 'default'";
    stored error "invalid stored script code";
}

impl Script {
    /// Cyrillic (`Cyrl`).
    pub const CYRL: Script = Script::new(b"Cyrl");

    /// Simplified Han (`Hans`).
    pub const HANS: Script = Script::new(b"Hans");

    /// Traditional Han (`Hant`).
    pub const HANT: Script = Script::new(b"Hant");

    /// Latin (`Latn`).
    pub const LATN: Script = Script::new(b"Latn");

    /// Build from a 4-letter ISO 15924 code (case-insensitive). An empty
    /// string or `"default"` maps to [`Script::DEFAULT`]. Returns `None` for
    /// anything else.
    ///
    /// Use this to read back a stored or serialized value, where
    /// `"default"` has to round-trip. For input that must name a real
    /// script, such as user or browser input, use [`Script::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Script;
    ///
    /// assert_eq!(Script::from_iso("latn"), Some(Script::LATN));
    /// assert_eq!(Script::from_iso(""), Some(Script::DEFAULT));
    /// assert_eq!(Script::from_iso("Latin"), None);
    /// ```
    #[inline]
    pub fn from_iso(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Script::from_iso`], saying why on failure.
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
    /// [`Script::from_iso`], but never returns [`Script::DEFAULT`]: an empty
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
        Self::from_iso(code).filter(|script| !script.is_default())
    }

    /// The table [`Entry`] for this script, or `None` for
    /// [`Script::DEFAULT`].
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
    pub const fn to_script(&self) -> Script {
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

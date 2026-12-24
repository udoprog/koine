//! ISO 639 languages: the [`Language`] value type and the ISO 639-3 table it
//! is validated against.
//!
//! The table holds every ISO 639-3 code with its ISO 639-1 and 639-2 forms,
//! scope, type and English reference name, from the code tables of
//! [SIL International], the ISO 639-3 registration authority. See
//! [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [SIL International]: https://iso639-3.sil.org
//!
//! # Examples
//!
//! ```
//! use koine::Language;
//!
//! let english: Language = "en".parse()?;
//! assert_eq!(english, Language::ENG);
//! assert_eq!(english.to_string(), "eng");
//! assert_eq!(english.to_part1(), Some("en"));
//!
//! let entry = koine::language::by_id("eng").unwrap();
//! assert_eq!(entry.name(), "English");
//! # Ok::<_, koine::language::ParseLanguageErr>(())
//! ```

use core::fmt;
use core::str::FromStr;

use koine_data::language as data;

/// The scope of an ISO 639 [`Entry`].
///
/// # Examples
///
/// ```
/// use koine::language::{self, Scope};
///
/// assert_eq!(language::by_id("deu").unwrap().scope(), Scope::Individual);
/// assert_eq!(language::by_id("zho").unwrap().scope(), Scope::Macrolanguage);
/// assert_eq!(language::by_id("und").unwrap().scope(), Scope::Special);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scope {
    /// An individual language.
    Individual,
    /// A macrolanguage that subsumes several closely related individual
    /// languages.
    Macrolanguage,
    /// A special code (for example for undetermined or multiple languages).
    Special,
}

impl Scope {
    const fn from_data(scope: data::Scope) -> Self {
        match scope {
            data::Scope::Individual => Self::Individual,
            data::Scope::Macrolanguage => Self::Macrolanguage,
            data::Scope::Special => Self::Special,
            // One from later data, which this version has no variant for.
            _ => Self::Special,
        }
    }
}

/// The type of an ISO 639 [`Entry`].
///
/// # Examples
///
/// ```
/// use koine::language::{self, Type};
///
/// assert_eq!(language::by_id("deu").unwrap().ty(), Type::Living);
/// assert_eq!(language::by_id("epo").unwrap().ty(), Type::Constructed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Type {
    /// A language still in everyday use by a living community.
    Living,
    /// A language with no remaining living speakers.
    Extinct,
    /// A language that is no longer in common use but is distinct from its
    /// modern descendants.
    Historical,
    /// An artificially created language (for example Esperanto).
    Constructed,
    /// A special-purpose code rather than a natural language.
    Special,
}

impl Type {
    const fn from_data(ty: data::Type) -> Self {
        match ty {
            data::Type::Living => Self::Living,
            data::Type::Extinct => Self::Extinct,
            data::Type::Historical => Self::Historical,
            data::Type::Constructed => Self::Constructed,
            data::Type::Special => Self::Special,
            // One from later data, which this version has no variant for.
            _ => Self::Special,
        }
    }
}

/// A single ISO 639 language in the table.
///
/// # Examples
///
/// ```
/// let german = koine::language::by_id("deu").unwrap();
/// assert_eq!(german.name(), "German");
/// assert_eq!(german.part1(), Some("de"));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: data::Entry,
}

impl Entry {
    /// The 3-letter ISO 639-3 code, the primary identifier for this language.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine::language::by_part1("de").unwrap();
    /// assert_eq!(german.id(), "deu");
    /// ```
    #[inline]
    pub fn id(&self) -> &str {
        self.data.id()
    }

    /// The 3-letter ISO 639-2/B (bibliographic) code, when one exists.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine::language::by_id("deu").unwrap();
    /// assert_eq!(german.part2b(), Some("ger"));
    /// ```
    #[inline]
    pub fn part2b(&self) -> Option<&str> {
        self.data.part2b()
    }

    /// The 3-letter ISO 639-2/T (terminological) code, when one exists.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine::language::by_id("deu").unwrap();
    /// assert_eq!(german.part2t(), Some("deu"));
    /// ```
    #[inline]
    pub fn part2t(&self) -> Option<&str> {
        self.data.part2t()
    }

    /// The 2-letter ISO 639-1 code, when one exists.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine::language::by_id("deu").unwrap();
    /// assert_eq!(german.part1(), Some("de"));
    ///
    /// let cantonese = koine::language::by_id("yue").unwrap();
    /// assert_eq!(cantonese.part1(), None);
    /// ```
    #[inline]
    pub fn part1(&self) -> Option<&str> {
        self.data.part1()
    }

    /// The scope of this entry.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::language::Scope;
    ///
    /// let chinese = koine::language::by_id("zho").unwrap();
    /// assert_eq!(chinese.scope(), Scope::Macrolanguage);
    /// ```
    #[inline]
    pub fn scope(&self) -> Scope {
        Scope::from_data(self.data.scope())
    }

    /// The type of this entry.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::language::Type;
    ///
    /// let esperanto = koine::language::by_id("epo").unwrap();
    /// assert_eq!(esperanto.ty(), Type::Constructed);
    /// ```
    #[inline]
    pub fn ty(&self) -> Type {
        Type::from_data(self.data.ty())
    }

    /// The English reference name of the language.
    ///
    /// # Examples
    ///
    /// ```
    /// let german = koine::language::by_id("deu").unwrap();
    /// assert_eq!(german.name(), "German");
    /// ```
    #[inline]
    pub fn name(&self) -> &'static str {
        self.data.name()
    }

    /// A free-form comment about the entry, when present.
    ///
    /// # Examples
    ///
    /// ```
    /// let serbo_croatian = koine::language::by_id("hbs").unwrap();
    /// assert!(serbo_croatian.comment().is_some());
    ///
    /// let german = koine::language::by_id("deu").unwrap();
    /// assert_eq!(german.comment(), None);
    /// ```
    #[inline]
    pub fn comment(&self) -> Option<&'static str> {
        self.data.comment()
    }
}

impl fmt::Debug for Entry {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.data.fmt(f)
    }
}

/// Whether the given bytes are an ISO 639-3 code in the table (three
/// lowercase ASCII letters).
///
/// # Examples
///
/// ```
/// assert!(koine::language::is_valid_id(b"eng"));
/// assert!(!koine::language::is_valid_id(b"ENG"));
/// assert!(!koine::language::is_valid_id(b"zzz"));
/// ```
pub const fn is_valid_id(id: &[u8]) -> bool {
    data::is_valid_id(id)
}

/// Look up an [`Entry`] by its 2-letter ISO 639-1 code [`Entry::part1`].
///
/// # Examples
///
/// ```
/// let english = koine::language::by_part1("en").unwrap();
/// assert_eq!(english.id(), "eng");
/// assert_eq!(english.name(), "English");
///
/// assert!(koine::language::by_part1("zz").is_none());
/// ```
pub fn by_part1(part1: &str) -> Option<Entry> {
    data::by_part1(part1).map(|data| Entry { data })
}

/// Look up an [`Entry`] by its 3-letter ISO 639-3 code [`Entry::id`].
///
/// # Examples
///
/// ```
/// let english = koine::language::by_id("eng").unwrap();
/// assert_eq!(english.part1(), Some("en"));
/// assert_eq!(english.name(), "English");
///
/// assert!(koine::language::by_id("zzz").is_none());
/// ```
pub fn by_id(id: &str) -> Option<Entry> {
    data::by_id(id).map(|data| Entry { data })
}

/// Iterate over every [`Entry`], ordered by ISO 639-3 code.
///
/// # Examples
///
/// ```
/// assert!(koine::language::iter().any(|lang| lang.id() == "eng"));
/// assert!(koine::language::iter().is_sorted_by(|a, b| a.id() < b.id()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().map(|data| Entry { data })
}

/// A language identified by its 3-letter ISO 639-3 code, stored as four
/// bytes: the three ASCII letters followed by a `0` pad.
///
/// The all-zero value is [`Language::DEFAULT`], a sentinel for "no
/// language" (an app may read it as "the original language"). It is never
/// a real language.
///
/// It displays as its ISO 639-3 code and parses from an ISO 639-1 or
/// ISO 639-3 code in any case.
///
/// # Examples
///
/// ```
/// use koine::Language;
///
/// assert_eq!("sv".parse::<Language>()?.to_string(), "swe");
/// assert_eq!("SWE".parse::<Language>()?.to_string(), "swe");
/// assert!("".parse::<Language>().is_err());
/// assert!("zz".parse::<Language>().is_err());
///
/// // `DEFAULT` does not parse back, but `from_stored` reads it.
/// assert_eq!(Language::DEFAULT.to_string(), "default");
/// assert!("default".parse::<Language>().is_err());
/// assert_eq!(Language::from_stored("default"), Some(Language::DEFAULT));
/// # Ok::<_, koine::language::ParseLanguageErr>(())
/// ```
///
/// The in-memory representation is the code's bytes directly. The only place the
/// bytes are turned into an integer is the `sqll` conversion, which pins the byte
/// order so the stored value is the same whatever the host's endianness; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Language {
    code: [u8; 4],
}

/// Error produced when a string cannot be parsed as a [`Language`].
///
/// [`kind`](ParseLanguageErr::kind) says whether the code was unknown or
/// not a code at all.
///
/// # Examples
///
/// ```
/// use koine::Language;
/// use koine::language::ParseLanguageErrKind;
///
/// let err = "zz".parse::<Language>().unwrap_err();
/// assert_eq!(err.kind(), ParseLanguageErrKind::Unknown);
/// assert_eq!(err.to_string(), "unknown language code");
///
/// let err = "english".parse::<Language>().unwrap_err();
/// assert_eq!(err.kind(), ParseLanguageErrKind::Malformed);
/// assert_eq!(err.to_string(), "malformed language code");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseLanguageErr {
    kind: ParseLanguageErrKind,
}

/// How a string failed to parse as a [`Language`], from
/// [`ParseLanguageErr::kind`].
///
/// # Examples
///
/// ```
/// use koine::Language;
/// use koine::language::ParseLanguageErrKind;
///
/// let kind = |code: &str| code.parse::<Language>().unwrap_err().kind();
/// assert_eq!(kind("zz"), ParseLanguageErrKind::Unknown);
/// assert_eq!(kind("english"), ParseLanguageErrKind::Malformed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseLanguageErrKind {
    /// A 2- or 3-letter code that is not in the ISO 639 table, such as
    /// `"zz"`.
    Unknown,
    /// Not a 2- or 3-letter code, such as `"english"` or `"e1"`.
    Malformed,
}

impl ParseLanguageErr {
    /// Which way the input was wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    /// use koine::language::ParseLanguageErrKind;
    ///
    /// let error = "zz".parse::<Language>().unwrap_err();
    /// assert_eq!(error.kind(), ParseLanguageErrKind::Unknown);
    /// ```
    #[inline]
    pub const fn kind(&self) -> ParseLanguageErrKind {
        self.kind
    }

    #[inline]
    const fn unknown() -> Self {
        Self {
            kind: ParseLanguageErrKind::Unknown,
        }
    }

    #[inline]
    const fn malformed() -> Self {
        Self {
            kind: ParseLanguageErrKind::Malformed,
        }
    }
}

impl fmt::Display for ParseLanguageErr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            ParseLanguageErrKind::Unknown => "unknown language code",
            ParseLanguageErrKind::Malformed => "malformed language code",
        })
    }
}

impl core::error::Error for ParseLanguageErr {}

impl Language {
    /// The sentinel for "no value": never a real code. It displays as
    /// `"default"`, which does not parse back: read that with
    /// [`Language::from_stored`].
    pub const DEFAULT: Language = Language { code: [0; 4] };

    /// Build a language from its raw representation, in any case.
    ///
    /// If the input is not an ISO 639-3 code in the table, returns
    /// [`Language::DEFAULT`]. Unlike [`Language::from_code`] it takes no
    /// ISO 639-1 codes, so it can be `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::new(b"eng"), Language::ENG);
    /// assert_eq!(Language::new(b"ENG"), Language::ENG);
    /// assert_eq!(Language::new(b"zzz"), Language::DEFAULT);
    /// ```
    #[inline]
    pub const fn new(bytes: &[u8]) -> Self {
        let [a, b, c] = match *bytes {
            [a, b, c] | [a, b, c, 0] => [
                a.to_ascii_lowercase(),
                b.to_ascii_lowercase(),
                c.to_ascii_lowercase(),
            ],
            _ => return Self::DEFAULT,
        };

        if !is_valid_id(&[a, b, c]) {
            return Self::DEFAULT;
        }

        Self { code: [a, b, c, 0] }
    }

    /// Build from the raw representation checking only its shape:
    /// 3 lowercase letters followed by zero padding, or all zero for
    /// `DEFAULT`. A code missing from the current tables is kept.
    #[allow(dead_code)]
    #[inline]
    pub(crate) const fn from_raw_shape(code: [u8; 4]) -> Option<Self> {
        // `as_raw_code` relies on these being ASCII, and `Locale` on their number.
        match code {
            [0, 0, 0, 0] | [b'a'..=b'z', b'a'..=b'z', b'a'..=b'z', 0] => Some(Self { code }),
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
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.to_raw(), *b"eng\0");
    /// assert_eq!(Language::DEFAULT.to_raw(), [0; 4]);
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
    /// use koine::Language;
    ///
    /// assert_eq!(Language::DEFAULT.or(Language::ENG), Language::ENG);
    /// assert_eq!(Language::new(b"swe").or(Language::ENG), Language::new(b"swe"));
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
    /// use koine::Language;
    ///
    /// let known = [Language::ENG];
    /// assert_eq!(Language::ENG.filter(|language| known.contains(&language)), Language::ENG);
    /// assert_eq!(Language::new(b"swe").filter(|language| known.contains(&language)), Language::DEFAULT);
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
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.as_str(), "eng");
    /// assert_eq!(Language::DEFAULT.as_str(), "default");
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
    /// use koine::Language;
    ///
    /// assert!(Language::DEFAULT.is_default());
    /// assert!(!Language::ENG.is_default());
    /// ```
    #[inline]
    pub const fn is_default(self) -> bool {
        matches!(self.code, [0, 0, 0, 0])
    }

    /// As `parse`, but keeping a code of the stored form that is missing from the
    /// current tables, for reading back what was serialized with others.
    #[allow(dead_code)]
    pub(crate) fn decode(code: &str) -> Result<Self, ParseLanguageErr> {
        let error = match Self::parse(code) {
            Err(error) if matches!(error.kind, ParseLanguageErrKind::Unknown) => error,
            result => return result,
        };

        let mut raw = [0; 4];

        for (b, o) in code.trim().bytes().zip(&mut raw) {
            *o = b;
        }

        raw.make_ascii_lowercase();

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

        str::from_utf8(out).ok()
    }
}

impl fmt::Display for Language {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// As [`Language::from_code`], but saying why on failure.
///
/// An empty string and `"default"` are errors, so [`Language::DEFAULT`] does not
/// parse back from what it displays as. [`Language::from_stored`] takes both.
impl FromStr for Language {
    type Err = ParseLanguageErr;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Self::parse(s)?;

        if value.is_default() {
            return Err(ParseLanguageErr::malformed());
        }

        Ok(value)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl serde::Serialize for Language {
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
impl<'de> serde::Deserialize<'de> for Language {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = Language;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a 2- or 3-letter ISO 639 language code or 'default'")
            }

            #[inline]
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Language::decode(v).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::FromColumn<'_> for Language {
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
            && let Some(code) = Language::from_raw_shape(value.to_be_bytes())
        {
            return Ok(code);
        }

        Err(sqll_core::Error::mismatch("invalid stored language code"))
    }
}

/// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::BindValue for Language {
    #[inline]
    fn bind_value<S>(&self, stmt: &mut S, index: sqll_core::Index) -> sqll_core::Result<()>
    where
        S: ?Sized + sqll_core::Parameters,
    {
        stmt.bind_integer(index, i64::from(u32::from_be_bytes(self.code)))
    }
}

impl Language {
    /// English (`eng`).
    pub const ENG: Language = Language::from_raw_unchecked(*b"eng\0");

    /// Undetermined (`und`): the ISO 639 code for a language that is not
    /// known, for example of a string handed over without saying which
    /// language it is in.
    pub const UND: Language = Language::from_raw_unchecked(*b"und\0");

    /// Build from a 2- or 3-letter ISO 639 code (case-insensitive). A 2-letter
    /// code is resolved to its 3-letter form through the table. An empty
    /// string or `"default"` maps to [`Language::DEFAULT`]. Returns `None` for
    /// anything else.
    ///
    /// Use this only to read back a stored or serialized value, where `"default"`
    /// has to round-trip. For anything else, such as user or browser input, use
    /// [`Language::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::from_stored("en"), Some(Language::ENG));
    /// assert_eq!(Language::from_stored(" Eng "), Some(Language::ENG));
    /// assert_eq!(Language::from_stored(""), Some(Language::DEFAULT));
    /// assert_eq!(Language::from_stored("english"), None);
    /// ```
    #[inline]
    pub fn from_stored(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Language::from_stored`], saying why on failure.
    pub(crate) fn parse(code: &str) -> Result<Self, ParseLanguageErr> {
        let code = code.trim();

        if code.is_empty() || code.eq_ignore_ascii_case("default") {
            return Ok(Self::DEFAULT);
        }

        let mut bytes = [0u8; 4];

        let Some(lower) = Self::normalize(&mut bytes, code) else {
            return Err(ParseLanguageErr::malformed());
        };

        let bytes = match lower.len() {
            2 => {
                let Some(&[a, b, c]) = data::by_part1(lower).map(|e| e.id().as_bytes()) else {
                    return Err(ParseLanguageErr::unknown());
                };

                [a, b, c, 0]
            }
            3 if is_valid_id(lower.as_bytes()) => bytes,
            3 => return Err(ParseLanguageErr::unknown()),
            _ => return Err(ParseLanguageErr::malformed()),
        };

        Ok(Self { code: bytes })
    }

    /// Build from a 2- or 3-letter ISO 639 code (case-insensitive), like
    /// [`Language::from_stored`], but never returns [`Language::DEFAULT`]: an
    /// empty string or `"default"` gives `None`.
    ///
    /// Use this for input that must name a real language, such as user or
    /// browser input.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::from_code("en"), Some(Language::ENG));
    /// assert_eq!(Language::from_code(" Eng "), Some(Language::ENG));
    /// assert_eq!(Language::from_code(""), None);
    /// assert_eq!(Language::from_code("default"), None);
    /// assert_eq!(Language::from_code("english"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Self> {
        Self::from_stored(code).filter(|language| !language.is_default())
    }

    /// The table [`Entry`] for this language, or `None` for
    /// [`Language::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.to_iso().map(|e| e.name()), Some("English"));
    /// assert!(Language::DEFAULT.to_iso().is_none());
    /// ```
    pub fn to_iso(&self) -> Option<Entry> {
        if self.is_default() {
            return None;
        }

        by_id(self.as_raw_code())
    }

    /// The 3-letter ISO 639-3 code, or `None` for [`Language::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.to_id(), Some("eng"));
    /// assert_eq!(Language::DEFAULT.to_id(), None);
    /// ```
    pub fn to_id(&self) -> Option<&str> {
        self.to_iso().map(|e| e.data.id())
    }

    /// The 2-letter ISO 639-1 code, or `None` for [`Language::DEFAULT`] and
    /// languages without one.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.to_part1(), Some("en"));
    /// assert_eq!(Language::UND.to_part1(), None);
    /// ```
    pub fn to_part1(&self) -> Option<&str> {
        self.to_iso()?.data.part1()
    }

    /// The short code a [`Locale`](crate::Locale) is written with: the
    /// 2-letter ISO 639-1 code where there is one, else the 3-letter ISO 639-3
    /// code, as BCP 47 language tags use. `None` for [`Language::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.to_tag(), Some("en"));
    /// assert_eq!(Language::new(b"fil").to_tag(), Some("fil"));
    /// assert_eq!(Language::DEFAULT.to_tag(), None);
    /// ```
    pub fn to_tag(&self) -> Option<&str> {
        let entry = self.to_iso()?.data;
        Some(entry.part1().unwrap_or(entry.id()))
    }

    /// The English reference name, or `None` for [`Language::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::ENG.name(), Some("English"));
    /// assert_eq!(Language::new(b"swe").name(), Some("Swedish"));
    /// assert_eq!(Language::DEFAULT.name(), None);
    /// ```
    pub fn name(&self) -> Option<&'static str> {
        Some(self.to_iso()?.name())
    }
}

/// Formats as `Language(eng)`, naming the type around the stored code.
/// [`Language::DEFAULT`] shows its stored form, `Language(default)`.
impl fmt::Debug for Language {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Language({self})")
    }
}

impl Entry {
    /// The [`Language`] of this entry, never [`Language::DEFAULT`].
    ///
    /// Every entry in the table holds a valid ISO 639-3 code, so unlike
    /// parsing [`Entry::id`] this cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// let english = koine::language::by_id("eng").unwrap();
    /// assert_eq!(english.to_language(), Language::ENG);
    /// assert_eq!(Language::from(english), Language::ENG);
    /// ```
    #[inline]
    pub fn to_language(&self) -> Language {
        match *self.id().as_bytes() {
            [a, b, c] => Language::from_raw_unchecked([a, b, c, 0]),
            _ => Language::DEFAULT,
        }
    }
}

impl From<Entry> for Language {
    /// The entry's language, as [`Entry::to_language`].
    #[inline]
    fn from(entry: Entry) -> Self {
        entry.to_language()
    }
}

impl PartialEq<Entry> for Language {
    #[inline]
    fn eq(&self, other: &Entry) -> bool {
        self.as_raw_code() == other.id()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn constants_are_in_the_table() {
        for code in [Language::ENG, Language::UND] {
            assert_eq!(Language::new(&code.to_raw()), code);
            assert!(!code.is_default());
        }
    }

    #[test]
    fn debug_names_the_type() {
        assert_eq!(alloc::format!("{:?}", Language::ENG), "Language(eng)");
        assert_eq!(
            alloc::format!("{:?}", Language::DEFAULT),
            "Language(default)"
        );
    }

    use alloc::string::ToString;

    use super::*;

    #[test]
    fn every_entry_is_its_language() {
        for entry in iter() {
            let language = entry.to_language();
            assert!(!language.is_default(), "{entry:?}");
            assert_eq!(language, Language::new(entry.id().as_bytes()));
            assert_eq!(language, entry);
            assert_eq!(language.to_iso(), Some(entry));
        }
    }

    #[test]
    fn round_trips_through_its_string() {
        for entry in iter().step_by(97) {
            let language = entry.to_language();
            assert_eq!(language.as_str(), entry.id());
            assert_eq!(language.to_string().parse::<Language>(), Ok(language));
        }

        assert_eq!(
            Language::from_stored(&Language::DEFAULT.to_string()),
            Some(Language::DEFAULT)
        );
    }
}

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

use koine_data::language as data;

/// The scope of an ISO 639 [`Entry`].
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
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: &'static data::Entry,
}

impl Entry {
    /// The 3-letter ISO 639-3 code, the primary identifier for this language.
    #[inline]
    pub const fn id(&self) -> &'static str {
        self.data.id
    }

    /// The 3-letter ISO 639-2/B (bibliographic) code, when one exists.
    #[inline]
    pub const fn part2b(&self) -> Option<&'static str> {
        self.data.part2b
    }

    /// The 3-letter ISO 639-2/T (terminological) code, when one exists.
    #[inline]
    pub const fn part2t(&self) -> Option<&'static str> {
        self.data.part2t
    }

    /// The 2-letter ISO 639-1 code, when one exists.
    #[inline]
    pub const fn part1(&self) -> Option<&'static str> {
        self.data.part1
    }

    /// The scope of this entry.
    #[inline]
    pub const fn scope(&self) -> Scope {
        Scope::from_data(self.data.scope)
    }

    /// The type of this entry.
    #[inline]
    pub const fn ty(&self) -> Type {
        Type::from_data(self.data.ty)
    }

    /// The English reference name of the language.
    #[inline]
    pub const fn name(&self) -> &'static str {
        self.data.name
    }

    /// A free-form comment about the entry, when present.
    #[inline]
    pub const fn comment(&self) -> Option<&'static str> {
        self.data.comment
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
/// assert!(koine::language::iter().is_sorted_by_key(|lang| lang.id()));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().iter().map(|data| Entry { data })
}

define_code! {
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
    /// assert_eq!("default".parse::<Language>()?, Language::DEFAULT);
    /// assert!("zz".parse::<Language>().is_err());
    /// # Ok::<_, koine::language::ParseLanguageErr>(())
    /// ```
    pub struct Language;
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
    pub struct ParseLanguageErr;
    /// How a string failed to parse as a [`Language`], from
    /// [`ParseLanguageErr::kind`].
    pub enum ParseLanguageErrKind {
        /// A 2- or 3-letter code that is not in the ISO 639 table, such as
        /// `"zz"`.
        Unknown("unknown language code"),
        /// Not a 2- or 3-letter code, such as `"english"` or `"e1"`.
        Malformed("malformed language code"),
    }
    /// Build a language from its raw representation, in any case.
    ///
    /// If the input is not an ISO 639-3 code in the table, returns
    /// [`Language::DEFAULT`]. Unlike [`Language::from_iso`] it takes no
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
    const fn new valid by is_valid_id;
    letters 3;
    case to_lower, is_lower;
    expecting "a 2- or 3-letter ISO 639 language code or 'default'";
    stored error "invalid stored language code";
}

impl Language {
    /// English (`eng`).
    pub const ENG: Language = Language::new(b"eng");

    /// Undetermined (`und`): the ISO 639 code for a language that is not
    /// known, for example of a string handed over without saying which
    /// language it is in.
    pub const UND: Language = Language::new(b"und");

    /// Build from a 2- or 3-letter ISO 639 code (case-insensitive). A 2-letter
    /// code is resolved to its 3-letter form through the table. An empty
    /// string or `"default"` maps to [`Language::DEFAULT`]. Returns `None` for
    /// anything else.
    ///
    /// Use this to read back a stored or serialized value, where
    /// `"default"` has to round-trip. For input that must name a real
    /// language, such as user or browser input, use [`Language::from_code`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// assert_eq!(Language::from_iso("en"), Some(Language::ENG));
    /// assert_eq!(Language::from_iso(" Eng "), Some(Language::ENG));
    /// assert_eq!(Language::from_iso(""), Some(Language::DEFAULT));
    /// assert_eq!(Language::from_iso("english"), None);
    /// ```
    #[inline]
    pub fn from_iso(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Language::from_iso`], saying why on failure.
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
                let Some(&[a, b, c]) = by_part1(lower).map(|e| e.id().as_bytes()) else {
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
    /// [`Language::from_iso`], but never returns [`Language::DEFAULT`]: an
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
        Self::from_iso(code).filter(|language| !language.is_default())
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
    pub fn to_id(&self) -> Option<&'static str> {
        self.to_iso().map(|e| e.id())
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
    pub fn to_part1(&self) -> Option<&'static str> {
        self.to_iso()?.part1()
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
    pub fn to_tag(&self) -> Option<&'static str> {
        let entry = self.to_iso()?;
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
    pub const fn to_language(&self) -> Language {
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
            Language::DEFAULT.to_string().parse::<Language>(),
            Ok(Language::DEFAULT)
        );
    }
}

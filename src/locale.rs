//! Locales: the [`Locale`] value type, a [`Language`] with an optional
//! [`Script`] and [`Region`], and the table of valid language and region
//! combinations.
//!
//! The table lists each language and region that a locale in
//! [Unicode CLDR]'s `common/main` combines, such as `en_US` or `sr_Latn_RS`
//! (scripts and variants dropped), where the language is in
//! [`koine::language`](crate::language) and the region in
//! [`koine::region`](crate::region). See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//!
//! # Examples
//!
//! ```
//! use koine::{Country, Language, Locale};
//!
//! let locale: Locale = "pt-BR".parse()?;
//! assert_eq!(locale.language(), Language::new(b"por"));
//! assert_eq!(locale.country(), Country::new(b"BR"));
//! assert_eq!(locale.to_string(), "pt-BR");
//!
//! assert!(koine::locale::contains("por", "BR"));
//! assert!(!koine::locale::contains("por", "SE"));
//! # Ok::<_, koine::locale::ParseLocaleErr>(())
//! ```

use core::fmt::{self, Write};
use core::num::NonZeroU64;
use core::str::FromStr;

use koine_data::locale as data;

use crate::language::{ParseLanguageErr, ParseLanguageErrKind};
use crate::region::{ParseRegionErr, ParseRegionErrKind};
use crate::script::{ParseScriptErr, ParseScriptErrKind};
use crate::{Country, Language, Region, Script};

mod flag;
pub use self::flag::Flag;

mod tag;

/// A single valid language and region combination in the table.
///
/// # Examples
///
/// ```
/// let entry = koine::locale::iter().find(|e| e.language() == "swe").unwrap();
/// assert_eq!(entry.language(), "swe");
/// assert_eq!(entry.region(), "AX");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    data: data::Entry,
}

impl Entry {
    /// The ISO 639-3 code (3 letters, lowercase), as in
    /// [`language::Entry::id`](crate::language::Entry::id).
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine::locale::iter().find(|e| e.language() == "swe").unwrap();
    /// assert_eq!(entry.language(), "swe");
    /// ```
    #[inline]
    pub fn language(&self) -> &str {
        self.data.language()
    }

    /// The code of the region, as in
    /// [`region::Entry::code`](crate::region::Entry::code).
    ///
    /// # Examples
    ///
    /// ```
    /// let entry = koine::locale::iter().find(|e| e.language() == "swe").unwrap();
    /// assert_eq!(entry.region(), "AX");
    /// ```
    #[inline]
    pub fn region(&self) -> &str {
        self.data.region()
    }
}

impl fmt::Debug for Entry {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.data.fmt(f)
    }
}

impl Entry {
    /// The [`Language`] of this entry, never [`Language::DEFAULT`].
    ///
    /// Every entry in the table holds a valid ISO 639-3 code, so unlike
    /// parsing [`Entry::language`] this cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Language;
    ///
    /// let entry = koine::locale::iter().find(|l| l.language() == "eng").unwrap();
    /// assert_eq!(entry.to_language(), Language::ENG);
    /// ```
    #[inline]
    pub fn to_language(&self) -> Language {
        match *self.language().as_bytes() {
            [a, b, c] => Language::from_raw_unchecked([a, b, c, 0]),
            _ => Language::DEFAULT,
        }
    }

    /// The [`Region`] of this entry, never [`Region::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// let entry = koine::locale::iter().find(|l| l.region() == "419").unwrap();
    /// assert_eq!(entry.to_region(), Region::LATIN_AMERICA);
    /// ```
    #[inline]
    pub fn to_region(&self) -> Region {
        Region::from_table(self.data.region())
    }

    /// The [`Country`] of this entry, or [`Country::DEFAULT`] if its region is
    /// not one.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// let entry = koine::locale::iter().find(|l| l.region() == "US").unwrap();
    /// assert_eq!(entry.to_country(), Country::US);
    /// ```
    #[inline]
    pub fn to_country(&self) -> Country {
        self.to_region().to_country()
    }

    /// The [`Locale`] of this entry: its language and region, always
    /// [listed](Locale::is_listed).
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let entry = koine::locale::iter()
    ///     .find(|l| l.language() == "eng" && l.region() == "US")
    ///     .unwrap();
    /// assert_eq!(entry.to_locale(), Locale::EN_US);
    /// assert_eq!(Locale::from(entry), Locale::EN_US);
    /// ```
    #[inline]
    pub fn to_locale(&self) -> Locale {
        Locale::from_parts(self.to_language(), Script::DEFAULT, self.to_region())
    }
}

impl From<Entry> for Locale {
    /// The entry's locale, as [`Entry::to_locale`].
    #[inline]
    fn from(entry: Entry) -> Self {
        entry.to_locale()
    }
}

/// Iterate over every valid combination, ordered by language then region.
///
/// # Examples
///
/// ```
/// assert!(koine::locale::iter().any(|l| l.language() == "eng" && l.region() == "US"));
/// ```
pub fn iter() -> impl ExactSizeIterator<Item = Entry> {
    data::entries().map(|data| Entry { data })
}

/// Iterate over the combinations of the given language, ordered by region.
///
/// Yields nothing for [`Language::DEFAULT`] and for a language that has no
/// locale in the table.
///
/// # Examples
///
/// ```
/// use koine::{Country, Language};
///
/// let portuguese = Language::new(b"por");
/// assert!(koine::locale::by_language(portuguese).any(|l| l.to_country() == Country::new(b"BR")));
/// assert!(koine::locale::by_language(portuguese).all(|l| l.to_language() == portuguese));
///
/// assert_eq!(koine::locale::by_language(Language::UND).len(), 0);
/// ```
pub fn by_language(language: Language) -> impl ExactSizeIterator<Item = Entry> {
    data::by_language(language.as_str()).map(|data| Entry { data })
}

/// Iterate over the combinations of the given region, ordered by language.
///
/// Yields nothing for [`Region::DEFAULT`] and for a region that has no locale
/// in the table. An area does not include the countries in it.
///
/// # Examples
///
/// ```
/// use koine::{Country, Language, Region};
///
/// let languages: Vec<Language> = koine::locale::by_region(Country::new(b"CH").into())
///     .map(|l| l.to_language())
///     .collect();
///
/// assert!(languages.contains(&Language::new(b"deu")));
/// assert!(languages.contains(&Language::new(b"fra")));
/// assert_eq!(koine::locale::by_region(Region::LATIN_AMERICA).count(), 1);
/// assert_eq!(koine::locale::by_region(Region::DEFAULT).count(), 0);
/// ```
pub fn by_region(region: Region) -> impl Iterator<Item = Entry> {
    iter().filter(move |e| e.to_region() == region)
}

/// Iterate over each flag in the [`Locale::flags`] of a locale whose region is not
/// a country once, in alphabetical order of their codes.
///
/// These, and those of the countries an app has locales for, are the flags it
/// needs to draw any locale. They can change from one release to another; see
/// [Stability of the data](crate#stability-of-the-data).
///
/// # Examples
///
/// ```
/// let flags: Vec<_> = koine::locale::flags().collect();
/// assert!(flags.iter().any(|flag| flag.as_str() == "US"));
/// assert!(flags.is_sorted());
/// ```
pub fn flags() -> impl ExactSizeIterator<Item = Flag> {
    koine_data::flag::regions()
        .map(Region::from_table)
        .map(Flag::from_region)
}

/// Whether the given ISO 639-3 code and uppercase region code are a valid
/// combination.
///
/// # Examples
///
/// ```
/// assert!(koine::locale::contains("eng", "US"));
/// assert!(koine::locale::contains("spa", "419"));
/// assert!(!koine::locale::contains("eng", "ZZ"));
/// assert!(!koine::locale::contains("en", "US"), "takes ISO 639-3 codes");
/// ```
pub fn contains(language: &str, region: &str) -> bool {
    data::contains(language, region)
}

/// A locale: a [`Language`] with an optional [`Script`] and [`Region`], for
/// example `en-US`, `es-419`, `zh-Hant-TW`, `sr-Latn` or a bare `en`.
///
/// It displays as a BCP 47 language tag: the language's
/// [`Language::to_tag`], its ISO 639-1 code where it has one and its
/// ISO 639-3 code otherwise, followed by `-` and the script and `-` and the
/// region when they are set. It parses from that form with either language
/// code, and [`Locale::from_tag`] takes any other language tag too, dropping
/// what a locale does not hold. [`Locale::display_name`] renders its English name instead, such as
/// `English (United States)`.
///
/// The script is kept as given: `zh-Hant-TW` and `zh-TW` are different
/// locales, although the script is implied in the second.
///
/// All three fit in eight bytes, also as a stable 64-bit integer
/// ([`Locale::to_u64`]), and an `Option<Locale>` takes no more space. Locales are
/// ordered by language, then script, then region, an unset one first.
///
/// [`Locale::DEFAULT`] (every component default) is a sentinel for "no
/// locale". A script or region is never kept without a language, so a locale
/// that is not [`Locale::DEFAULT`] always names one. A locale need not be in
/// the [table](crate::locale::contains): any language may pair with any script
/// and region.
///
/// # Examples
///
/// ```
/// use koine::{Language, Locale, Region, Script};
///
/// let locale: Locale = "zh-hant-tw".parse()?;
/// assert_eq!(locale.language(), Language::new(b"zho"));
/// assert_eq!(locale.script(), Script::HANT);
/// assert_eq!(locale.region(), Region::new(b"TW"));
/// assert_eq!(locale.to_string(), "zh-Hant-TW");
/// # Ok::<_, koine::locale::ParseLocaleErr>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Locale {
    /// One more than the packed value, so that `Option` can use zero. In that value,
    /// the language's 3 letters are in the high 24 bits, then 4 zero bits and the
    /// script in 20 (see [`pack_script`]), then the region in the low 16
    /// (see [`pack_region`]). Unset parts are zero. The derived ordering relies on this
    /// layout, which is not the one of [`Locale::to_u64`].
    bits: NonZeroU64,
}

impl Default for Locale {
    /// [`Locale::DEFAULT`].
    #[inline]
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Pack a script in 20 bits: 5 for each letter, counted from 1, the first
/// letter highest. `DEFAULT` is 0.
const fn pack_script(script: Script) -> u32 {
    let [a, b, c, d] = script.to_raw();

    // The low 5 bits of an ASCII letter in either case are its number.
    const fn letter(b: u8) -> u32 {
        (b & 0x1f) as u32
    }

    (letter(a) << 15) | (letter(b) << 10) | (letter(c) << 5) | letter(d)
}

/// The inverse of [`pack_script`], or `None` if the value is not a packed
/// script. The script need not be in the table.
const fn unpack_script(value: u32) -> Option<Script> {
    if value == 0 {
        return Some(Script::DEFAULT);
    }

    if value >> 20 != 0 {
        return None;
    }

    // Anything but 1 to 26 makes a byte that is not a letter, which
    // `from_raw_shape` rejects.
    Script::from_raw_shape([
        0x40 | (value >> 15) as u8,
        0x60 | ((value >> 10) & 0x1f) as u8,
        0x60 | ((value >> 5) & 0x1f) as u8,
        0x60 | (value & 0x1f) as u8,
    ])
}

/// Pack a region in 16 bits: 2 letters as their bytes, 3 digits as their number,
/// which is too low to be letters. `DEFAULT` is 0.
const fn pack_region(region: Region) -> u16 {
    match region.to_digits() {
        Some(number) => number,
        None => {
            let [a, b, ..] = region.to_raw();
            u16::from_be_bytes([a, b])
        }
    }
}

/// The inverse of [`pack_region`], or `None` if the value is not a packed
/// region. The region need not be in the table.
const fn unpack_region(value: u16) -> Option<Region> {
    if let 1..=999 = value {
        return Region::from_raw_shape([
            b'0' | (value / 100) as u8,
            b'0' | (value / 10 % 10) as u8,
            b'0' | (value % 10) as u8,
            0,
        ]);
    }

    let [a, b] = value.to_be_bytes();
    Region::from_raw_shape([a, b, 0, 0])
}

/// Error produced when a string cannot be parsed as a [`Locale`].
///
/// [`kind`](ParseLocaleErr::kind) says which part of the code was wrong.
///
/// # Examples
///
/// ```
/// use koine::Locale;
/// use koine::locale::ParseLocaleErrKind;
///
/// let err = "zz-US".parse::<Locale>().unwrap_err();
/// assert_eq!(err.kind(), ParseLocaleErrKind::UnknownLanguage);
/// assert_eq!(err.to_string(), "unknown language in locale code");
///
/// let err = "en-Abcd".parse::<Locale>().unwrap_err();
/// assert_eq!(err.kind(), ParseLocaleErrKind::UnknownScript);
/// assert_eq!(err.to_string(), "unknown script in locale code");
///
/// let err = "en-ZZ".parse::<Locale>().unwrap_err();
/// assert_eq!(err.kind(), ParseLocaleErrKind::UnknownRegion);
/// assert_eq!(err.to_string(), "unknown region in locale code");
///
/// let err = "en_US".parse::<Locale>().unwrap_err();
/// assert_eq!(err.kind(), ParseLocaleErrKind::Malformed);
/// assert_eq!(err.to_string(), "malformed locale code");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseLocaleErr {
    kind: ParseLocaleErrKind,
}

/// How a string failed to parse as a [`Locale`], from
/// [`ParseLocaleErr::kind`].
///
/// # Examples
///
/// ```
/// use koine::Locale;
/// use koine::locale::ParseLocaleErrKind;
///
/// let kind = |code: &str| code.parse::<Locale>().unwrap_err().kind();
/// assert_eq!(kind("zz-US"), ParseLocaleErrKind::UnknownLanguage);
/// assert_eq!(kind("en-Abcd"), ParseLocaleErrKind::UnknownScript);
/// assert_eq!(kind("en-ZZ"), ParseLocaleErrKind::UnknownRegion);
/// assert_eq!(kind("en_US"), ParseLocaleErrKind::Malformed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseLocaleErrKind {
    /// The language part is a 2- or 3-letter code that is not in the ISO 639
    /// table, such as in `"zz-US"`.
    UnknownLanguage,
    /// The script part is a 4-letter code that is not in the ISO 15924 table,
    /// such as in `"en-Abcd"`.
    UnknownScript,
    /// The region part is a code of 2 letters or 3 digits that is not in the
    /// table, such as in `"en-ZZ"`.
    UnknownRegion,
    /// Not of the form `language[-script][-region]`, such as `"en_US"`, `"en-"`,
    /// `"en-USA"` or `"default-US"`.
    Malformed,
}

impl ParseLocaleErr {
    /// Which part of the code was wrong.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::locale::ParseLocaleErrKind;
    ///
    /// let error = "en-ZZ".parse::<Locale>().unwrap_err();
    /// assert_eq!(error.kind(), ParseLocaleErrKind::UnknownRegion);
    /// ```
    #[inline]
    pub const fn kind(&self) -> ParseLocaleErrKind {
        self.kind
    }

    #[inline]
    const fn new(kind: ParseLocaleErrKind) -> Self {
        Self { kind }
    }
}

impl fmt::Display for ParseLocaleErr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            ParseLocaleErrKind::UnknownLanguage => "unknown language in locale code",
            ParseLocaleErrKind::UnknownScript => "unknown script in locale code",
            ParseLocaleErrKind::UnknownRegion => "unknown region in locale code",
            ParseLocaleErrKind::Malformed => "malformed locale code",
        })
    }
}

impl core::error::Error for ParseLocaleErr {}

impl Locale {
    /// The sentinel for "no locale": [`Language::DEFAULT`],
    /// [`Script::DEFAULT`] and [`Region::DEFAULT`]. It displays as
    /// `"default"`, which does not parse back: read that with
    /// [`Locale::from_stored`].
    pub const DEFAULT: Locale = Locale::from_packed(0);

    /// English (United States).
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale};
    ///
    /// assert_eq!(Locale::EN_US, Locale::new(Language::ENG, Country::US));
    /// assert_eq!(Locale::EN_US.to_string(), "en-US");
    /// ```
    pub const EN_US: Locale = Locale::new(Language::ENG, Country::US);

    /// The locale of a string whose language is unknown: [`Language::UND`]
    /// with no script or region.
    pub const UNKNOWN: Locale = Locale::new(Language::UND, Country::DEFAULT);

    /// Construct a locale from a language and country, with [`Script::DEFAULT`].
    /// Use [`Locale::with_script`] to give it a script, and
    /// [`Locale::with_region`] for a region that is not a country.
    ///
    /// With [`Language::DEFAULT`] this is [`Locale::DEFAULT`], whatever the
    /// country.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale};
    ///
    /// assert_eq!(Locale::new(Language::DEFAULT, Country::US), Locale::DEFAULT);
    /// ```
    #[inline]
    pub const fn new(language: Language, country: Country) -> Self {
        Self::from_parts(language, Script::DEFAULT, country.to_region())
    }

    /// Every locale is built here, so that one without a language is always
    /// `DEFAULT`.
    #[inline]
    const fn from_parts(language: Language, script: Script, region: Region) -> Self {
        if language.is_default() {
            return Self::DEFAULT;
        }

        // A language is 3 letters, so this shifts out only padding.
        let language = (u32::from_be_bytes(language.to_raw()) >> 8) as u64;
        let region = pack_region(region) as u64;
        Self::from_packed((language << 40) | ((pack_script(script) as u64) << 16) | region)
    }

    /// The top bit of the packed value is that of an ASCII letter, so adding one
    /// never saturates, and keeps the order.
    #[inline]
    const fn from_packed(packed: u64) -> Self {
        Self {
            bits: NonZeroU64::MIN.saturating_add(packed),
        }
    }

    #[inline]
    const fn packed(&self) -> u64 {
        self.bits.get().wrapping_sub(1)
    }

    /// This locale with its script replaced, or removed by
    /// [`Script::DEFAULT`]. [`Locale::DEFAULT`] has no language to give a
    /// script to and stays as it is.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale, Script};
    ///
    /// let locale = Locale::new(Language::new(b"zho"), Country::new(b"TW"));
    /// assert_eq!(locale.with_script(Script::HANT).to_string(), "zh-Hant-TW");
    /// assert_eq!(locale.with_script(Script::HANT).with_script(Script::DEFAULT), locale);
    /// assert_eq!(Locale::DEFAULT.with_script(Script::HANT), Locale::DEFAULT);
    /// ```
    #[inline]
    #[must_use]
    pub const fn with_script(self, script: Script) -> Self {
        Self::from_parts(self.language(), script, self.region())
    }

    /// This locale with its region replaced, or removed by [`Region::DEFAULT`].
    /// [`Locale::DEFAULT`] has no language to give a region to and stays as it
    /// is.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale, Region};
    ///
    /// let spanish = Locale::new(Language::new(b"spa"), Country::DEFAULT);
    /// let locale = spanish.with_region(Region::LATIN_AMERICA);
    /// assert_eq!(locale.to_string(), "es-419");
    /// assert_eq!(locale.with_region(Region::DEFAULT), spanish);
    /// assert_eq!(Locale::DEFAULT.with_region(Region::LATIN_AMERICA), Locale::DEFAULT);
    /// ```
    #[inline]
    #[must_use]
    pub const fn with_region(self, region: Region) -> Self {
        Self::from_parts(self.language(), self.script(), region)
    }

    /// The language component.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Language, Locale};
    ///
    /// assert_eq!(Locale::EN_US.language(), Language::ENG);
    /// assert_eq!(Locale::DEFAULT.language(), Language::DEFAULT);
    /// ```
    #[inline]
    pub const fn language(&self) -> Language {
        Language::from_raw_unchecked((((self.packed() >> 40) as u32) << 8).to_be_bytes())
    }

    /// The script component, [`Script::DEFAULT`] when none is given.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Locale, Script};
    ///
    /// assert_eq!("sr-Latn-RS".parse::<Locale>()?.script(), Script::LATN);
    /// assert_eq!("sr-RS".parse::<Locale>()?.script(), Script::DEFAULT);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub const fn script(&self) -> Script {
        match unpack_script((self.packed() >> 16) as u32 & 0xff_ffff) {
            Some(script) => script,
            None => Script::DEFAULT,
        }
    }

    /// The region component, [`Region::DEFAULT`] when none is given.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Locale, Region};
    ///
    /// assert_eq!("es-419".parse::<Locale>()?.region(), Region::LATIN_AMERICA);
    /// assert_eq!("es-MX".parse::<Locale>()?.region(), Country::new(b"MX").to_region());
    /// assert_eq!("es".parse::<Locale>()?.region(), Region::DEFAULT);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub const fn region(&self) -> Region {
        match unpack_region(self.packed() as u16) {
            Some(region) => region,
            None => Region::DEFAULT,
        }
    }

    /// The country that the [region](Self::region) is, [`Country::DEFAULT`] when
    /// none is given or it is not a country.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Locale};
    ///
    /// assert_eq!("es-MX".parse::<Locale>()?.country(), Country::new(b"MX"));
    /// assert_eq!("es-419".parse::<Locale>()?.country(), Country::DEFAULT);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub const fn country(&self) -> Country {
        self.region().to_country()
    }

    /// Whether this is the [`Locale::DEFAULT`] sentinel, the only locale whose
    /// language is [`Language::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// assert!(Locale::DEFAULT.is_default());
    /// assert!(!Locale::EN_US.is_default());
    /// ```
    #[inline]
    pub const fn is_default(self) -> bool {
        self.language().is_default()
    }

    /// This locale, or `other` if this is [`Locale::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let swedish: Locale = "sv".parse()?;
    /// assert_eq!(Locale::DEFAULT.or(Locale::EN_US), Locale::EN_US);
    /// assert_eq!(swedish.or(Locale::EN_US), swedish);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn or(self, other: Self) -> Self {
        if self.is_default() { other } else { self }
    }

    /// This locale, or [`Locale::DEFAULT`] if `f` returns `false` for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let listed = |code: &str| Some(code.parse::<Locale>().ok()?.filter(|l| l.is_listed()));
    /// assert_eq!(listed("en-US"), Some(Locale::EN_US));
    /// assert_eq!(listed("sv-US"), Some(Locale::DEFAULT));
    /// ```
    #[inline]
    pub fn filter(self, f: impl FnOnce(Self) -> bool) -> Self {
        if f(self) { self } else { Self::DEFAULT }
    }

    /// The primary of the [`flags`](Self::flags) that can stand for this locale:
    /// the one to show for it. `None` if it has none.
    ///
    /// It can change from one release to another, as described there.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let flag = |code: &str| Some(code.parse::<Locale>().ok()?.flag()?.to_string());
    ///
    /// assert_eq!(flag("en-US").as_deref(), Some("US"));
    /// assert_eq!(flag("en-GB").as_deref(), Some("GB"));
    /// assert_eq!(flag("sv").as_deref(), Some("SE"));
    /// assert_eq!(flag("zh-Hant").as_deref(), Some("TW"));
    /// assert_eq!(flag("es-419").as_deref(), Some("MX"));
    /// assert_eq!(flag("sq-XK").as_deref(), Some("XK"));
    /// assert_eq!(Locale::DEFAULT.flag(), None);
    /// ```
    pub fn flag(&self) -> Option<Flag> {
        self.flags().next()
    }

    /// The flags that can stand for this locale, the primary one first: the one
    /// that comes to mind when thinking of it.
    ///
    /// A locale of a [country](Self::country) has only the flag of that. Any other,
    /// such as one of `419`, has those listed for its language, script and region, or
    /// else for fewer of them, down to the language alone. Some regions which are not
    /// countries are listed with a flag of their own, such as Kosovo (`XK`).
    /// There are none for [`Locale::DEFAULT`] and a language with none listed.
    ///
    /// **The lists can change from one release to another**, their order and the
    /// primary flag included. They are maintained by hand, seeded from where a language is
    /// spoken, and not from a standard. Not every country that speaks a
    /// language is listed for it: see [Stability of the data](crate#stability-of-the-data).
    ///
    /// koine ships no flags to draw. [`koine::locale::flags`](flags) are those
    /// there can be here for a locale which is not of a country.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let german: Locale = "de".parse()?;
    /// let flags: Vec<_> = german.flags().map(|flag| flag.to_string()).collect();
    /// assert!(flags.starts_with(&["DE".to_owned()]));
    /// assert!(flags.contains(&"AT".to_owned()));
    ///
    /// let swiss_german: Locale = "de-CH".parse()?;
    /// assert!(swiss_german.flags().map(|flag| flag.to_string()).eq(["CH"]));
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    pub fn flags(&self) -> impl Iterator<Item = Flag> + use<> {
        let (language, script, region) = (self.language(), self.script(), self.region());
        let is_country = !region.to_country().is_default();

        let listed = if !is_country {
            // The code of one that is not given, `default`, is in no table.
            koine_data::flag::by_locale(
                language.as_str(),
                if script.is_default() {
                    ""
                } else {
                    script.as_str()
                },
                if region.is_default() {
                    ""
                } else {
                    region.as_str()
                },
            )
        } else {
            None
        };

        // One that is missing from the current tables has none.
        let own = (is_country && region.to_iso().is_some()).then_some(region);
        let listed = listed.into_iter().flat_map(|e| e.flags());
        own.into_iter()
            .chain(listed.map(Region::from_table))
            .map(Flag::from_region)
    }

    /// Whether this language and region are a valid combination in the
    /// [table](crate::locale::contains), whatever the script. A locale without
    /// a region is not.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Locale, Language, Country};
    ///
    /// assert!(Locale::EN_US.is_listed());
    /// assert!(!Locale::new(Language::ENG, Country::DEFAULT).is_listed());
    /// ```
    pub fn is_listed(&self) -> bool {
        let (language, region) = (self.language(), self.region());
        !region.is_default() && contains(language.as_str(), region.as_str())
    }

    /// The 64-bit integer representation: the region in the high 32 bits and
    /// the language in the low 32 bits, each its code's bytes big-endian, and
    /// the script in the bits those leave as padding.
    ///
    /// A region of digits is instead its number in the high 16 bits: `419` is
    /// `0x01a3`, which no letters are.
    ///
    /// The script takes 20 bits, 5 for each letter with `a` as 1 and the first
    /// letter highest. Its low 8 bits are bits 0 to 7 of the integer and its
    /// high 12 bits are bits 32 to 43. They are zero without a script.
    ///
    /// To compare the languages of stored integers, compare `value & 0xffff_ff00`:
    /// the lowest 8 bits belong to the script, not the language.
    ///
    /// This format is stable: what any earlier release stored reads back the same.
    /// The other way around, koine 0.4 and earlier reject a locale with a script,
    /// and koine 0.5 and earlier one with a region of digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// assert_eq!(Locale::from_u64(Locale::EN_US.to_u64()), Locale::EN_US);
    /// assert_eq!(Locale::DEFAULT.to_u64(), 0);
    ///
    /// let zh_hant_tw: Locale = "zh-Hant-TW".parse()?;
    /// assert_eq!(zh_hant_tw.to_u64(), 0x5457_0405_7a68_6fd4);
    ///
    /// let zh_tw: Locale = "zh-TW".parse()?;
    /// assert_eq!(zh_tw.to_u64() & 0xffff_ff00, zh_hant_tw.to_u64() & 0xffff_ff00);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub const fn to_u64(self) -> u64 {
        let language = u32::from_be_bytes(self.language().to_raw()) as u64;
        let region = pack_region(self.region()) as u64;
        let script = pack_script(self.script()) as u64;
        (region << 48) | ((script >> 8) << 32) | language | (script & 0xff)
    }

    /// Split the integer of [`Locale::to_u64`] into the raw language, packed
    /// script and packed region.
    #[inline]
    const fn split_u64(value: u64) -> ([u8; 4], u32, u16) {
        let high = (value >> 32) as u32;
        let low = value as u32;

        (
            (low & 0xffff_ff00).to_be_bytes(),
            ((high & 0xffff) << 8) | (low & 0xff),
            (high >> 16) as u16,
        )
    }

    /// Rebuild a locale from its 64-bit integer representation, the inverse
    /// of [`Locale::to_u64`]. A component that is not in the tables becomes
    /// its `DEFAULT`, and without a language the whole locale is
    /// [`Locale::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// assert_eq!(Locale::from_u64(0x5553_0000_656e_6700), Locale::EN_US);
    /// assert_eq!(Locale::from_u64(0), Locale::DEFAULT);
    /// ```
    #[inline]
    pub const fn from_u64(value: u64) -> Self {
        let (language, script, region) = Self::split_u64(value);

        let script = match unpack_script(script) {
            Some(script) => Script::new(&script.to_raw()),
            None => Script::DEFAULT,
        };

        let region = match unpack_region(region) {
            Some(region) => Region::new(&region.to_raw()),
            None => Region::DEFAULT,
        };

        Self::from_parts(Language::new(&language), script, region)
    }

    /// Rebuild a locale from its 64-bit integer representation like
    /// [`Locale::from_u64`], but keep a component that is missing from the
    /// current tables as long as it is well formed: a language code of 3
    /// lowercase letters, a script of 4 letters and a region code of 2
    /// uppercase letters or 3 digits, or zero. A code retired from the tables after it was
    /// stored therefore reads back intact. Returns `None` if any component is
    /// malformed, and [`Locale::DEFAULT`] if they are well formed but the
    /// language is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale};
    ///
    /// assert_eq!(Locale::from_u64_lossless(Locale::EN_US.to_u64()), Some(Locale::EN_US));
    ///
    /// // "qqq" and "QQ" are well formed but in neither table.
    /// let value = 0x5151_0000_7171_7100;
    /// assert_eq!(Locale::from_u64(value), Locale::DEFAULT);
    /// let locale = Locale::from_u64_lossless(value).unwrap();
    /// assert_eq!(locale.to_u64(), value);
    /// assert_eq!(locale.to_string(), "qqq-QQ");
    ///
    /// // Not letters.
    /// assert_eq!(Locale::from_u64_lossless(0x3132_3300), None);
    /// ```
    #[inline]
    pub const fn from_u64_lossless(value: u64) -> Option<Self> {
        let (language, script, region) = Self::split_u64(value);

        let Some(language) = Language::from_raw_shape(language) else {
            return None;
        };

        let Some(script) = unpack_script(script) else {
            return None;
        };

        let Some(region) = unpack_region(region) else {
            return None;
        };

        Some(Self::from_parts(language, script, region))
    }

    /// Build from a `language[-script][-region]` code (case-insensitive),
    /// such as `"en-US"`, `"eng-US"`, `"zh-Hant-TW"` or `"en"`. An empty
    /// string or `"default"` maps to [`Locale::DEFAULT`]. Whitespace around
    /// the whole code is ignored. Returns `None` for anything else, including
    /// a part of `"default"` and whitespace around a `-`.
    ///
    /// Use this only to read back a stored or serialized value, where `"default"`
    /// has to round-trip. For anything else use [`Locale::from_code`], or
    /// [`Locale::from_tag`] for a language tag from elsewhere, such as a browser.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// assert_eq!(Locale::from_stored("en-us"), Some(Locale::EN_US));
    /// assert_eq!(Locale::from_stored("eng-US"), Some(Locale::EN_US));
    /// assert_eq!(Locale::from_stored("default"), Some(Locale::DEFAULT));
    /// assert_eq!(Locale::from_stored("en-default"), None);
    /// assert_eq!(Locale::from_stored("en-ZZ"), None);
    /// assert_eq!(Locale::from_stored("en - US"), None);
    /// ```
    #[inline]
    pub fn from_stored(code: &str) -> Option<Self> {
        Self::parse(code).ok()
    }

    /// As [`Locale::from_stored`], saying which part was wrong on failure.
    fn parse(code: &str) -> Result<Self, ParseLocaleErr> {
        Self::parse_with(code, Language::parse, Script::parse, Region::parse)
    }

    /// As [`Locale::parse`], but keeping well-formed codes that are missing from
    /// the current tables, for reading back what was serialized with others.
    #[cfg(any(feature = "serde", test))]
    fn decode(code: &str) -> Result<Self, ParseLocaleErr> {
        Self::parse_with(code, Language::decode, Script::decode, Region::decode)
    }

    fn parse_with(
        code: &str,
        parse_language: fn(&str) -> Result<Language, ParseLanguageErr>,
        parse_script: fn(&str) -> Result<Script, ParseScriptErr>,
        parse_region: fn(&str) -> Result<Region, ParseRegionErr>,
    ) -> Result<Self, ParseLocaleErr> {
        const MALFORMED: ParseLocaleErr = ParseLocaleErr::new(ParseLocaleErrKind::Malformed);

        let code = code.trim();

        if code.is_empty() || code.eq_ignore_ascii_case("default") {
            return Ok(Self::DEFAULT);
        }

        // The parts' own parsers trim what they are given.
        if code.contains(char::is_whitespace) {
            return Err(MALFORMED);
        }

        let (language, rest) = match code.split_once('-') {
            Some((language, rest)) => (language, Some(rest)),
            None => (code, None),
        };

        // Only a script has 4 characters.
        let (script, region) = match rest {
            None => (None, None),
            Some(rest) => match rest.split_once('-') {
                Some((script, region)) => (Some(script), Some(region)),
                None if rest.len() == 4 => (Some(rest), None),
                None => (None, Some(rest)),
            },
        };

        let language = match parse_language(language) {
            Ok(language) if language.is_default() => return Err(MALFORMED),
            Ok(language) => language,
            Err(e) if e.kind() == ParseLanguageErrKind::Unknown => {
                return Err(ParseLocaleErr::new(ParseLocaleErrKind::UnknownLanguage));
            }
            Err(_) => return Err(MALFORMED),
        };

        let script = match script.map(parse_script) {
            None => Script::DEFAULT,
            Some(Ok(script)) if script.is_default() => return Err(MALFORMED),
            Some(Ok(script)) => script,
            Some(Err(e)) if e.kind() == ParseScriptErrKind::Unknown => {
                return Err(ParseLocaleErr::new(ParseLocaleErrKind::UnknownScript));
            }
            Some(Err(_)) => return Err(MALFORMED),
        };

        let region = match region.map(parse_region) {
            None => Region::DEFAULT,
            Some(Ok(region)) if region.is_default() => return Err(MALFORMED),
            Some(Ok(region)) => region,
            Some(Err(e)) if e.kind() == ParseRegionErrKind::Unknown => {
                return Err(ParseLocaleErr::new(ParseLocaleErrKind::UnknownRegion));
            }
            Some(Err(_)) => return Err(MALFORMED),
        };

        Ok(Self::from_parts(language, script, region))
    }

    /// Build from a `language[-script][-region]` code (case-insensitive),
    /// like [`Locale::from_stored`], but never returns [`Locale::DEFAULT`]: an
    /// empty string, `"default"` and a part of `"default"` all give `None`.
    ///
    /// Use this for input that must name a real locale in this form. For a
    /// language tag from elsewhere, such as a browser, use
    /// [`Locale::from_tag`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale};
    ///
    /// assert_eq!(Locale::from_code("en-us"), Some(Locale::EN_US));
    /// assert_eq!(Locale::from_code("en"), Some(Locale::new(Language::ENG, Country::DEFAULT)));
    /// assert_eq!(Locale::from_code(""), None);
    /// assert_eq!(Locale::from_code("default"), None);
    /// assert_eq!(Locale::from_code("en-default"), None);
    /// assert_eq!(Locale::from_code("default-US"), None);
    /// assert_eq!(Locale::from_code("en-ZZ"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Self> {
        Self::from_stored(code).filter(|locale| !locale.is_default())
    }

    /// Build from any well-formed BCP 47 language tag (case-insensitive), such as
    /// a browser's `navigator.language` or an entry of `Accept-Language`, keeping
    /// what a locale holds: the language, script and region.
    ///
    /// Variants (`valencia`), extensions (`u-hc-h23`) and private use parts
    /// (`x-foo`) are dropped, and so is a script or region that is not in the
    /// tables. A whole tag which is deprecated (`i-klingon`, `sgn-US`) or an
    /// extended language (`zh-yue`, `ar-arz`) gives what it stands for in IANA's
    /// language subtag registry; an extended language that is not in it is dropped.
    /// A deprecated code of a language by itself, such as `iw` for Hebrew, is not
    /// resolved.
    ///
    /// Returns `None` for a tag that is not well-formed or whose language is not
    /// in the table, and never [`Locale::DEFAULT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let from_tag = |tag| Locale::from_tag(tag).map(|locale| locale.to_string());
    ///
    /// assert_eq!(from_tag("es-419").as_deref(), Some("es-419"));
    /// assert_eq!(from_tag("en-US-u-hc-h23").as_deref(), Some("en-US"));
    /// assert_eq!(from_tag("ca-ES-valencia").as_deref(), Some("ca-ES"));
    /// assert_eq!(from_tag("de-1996").as_deref(), Some("de"));
    /// assert_eq!(from_tag("zh-yue-HK").as_deref(), Some("yue-HK"));
    /// assert_eq!(from_tag("iw"), None);
    /// assert_eq!(from_tag("en_US"), None);
    /// assert_eq!(from_tag("*"), None);
    /// ```
    pub fn from_tag(tag: &str) -> Option<Self> {
        tag::parse(tag.trim())
    }

    /// The English name of this locale for display: the language's
    /// [name](Language::name), followed in parentheses by the script's
    /// [name](crate::script::Entry::qualifier) and the region's
    /// [name](Region::name) when they are set. A code missing
    /// from its table shows as the code, and [`Locale::DEFAULT`] as
    /// `"default"`, as in its string form.
    ///
    /// It writes straight to the formatter, so it needs no allocation.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Language, Locale};
    ///
    /// assert_eq!(Locale::EN_US.display_name().to_string(), "English (United States)");
    /// assert_eq!(Locale::new(Language::ENG, Country::DEFAULT).display_name().to_string(), "English");
    /// assert_eq!(Locale::DEFAULT.display_name().to_string(), "default");
    ///
    /// let zh_hant_tw: Locale = "zh-Hant-TW".parse()?;
    /// assert_eq!(zh_hant_tw.display_name().to_string(), "Chinese (Traditional, Taiwan)");
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn display_name(&self) -> impl fmt::Display + use<> {
        DisplayName { locale: *self }
    }

    /// The string form. The longest is a 3-letter language, a 4-letter script
    /// and a region of 3 digits with `-` between, which fits the buffer.
    fn to_buf(self) -> Result<Buf, fmt::Error> {
        let mut buf = Buf::default();

        if self.is_default() {
            buf.write_str("default")?;
            return Ok(buf);
        }

        let language = self.language();
        let script = self.script();
        let region = self.region();
        buf.write_str(language.to_tag().unwrap_or(language.as_str()))?;

        if !script.is_default() {
            buf.write_str("-")?;
            buf.write_str(script.as_str())?;
        }

        if !region.is_default() {
            buf.write_str("-")?;
            buf.write_str(region.as_str())?;
        }

        Ok(buf)
    }
}

/// The [`Locale::display_name`] of a locale.
struct DisplayName {
    locale: Locale,
}

impl fmt::Display for DisplayName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let language = self.locale.language();
        let script = self.locale.script();
        let region = self.locale.region();

        if language.is_default() {
            return f.write_str("default");
        }

        f.write_str(language.name().unwrap_or(language.as_str()))?;

        let mut separator = " (";

        if !script.is_default() {
            f.write_str(separator)?;

            match script.to_iso() {
                Some(entry) => f.write_str(entry.qualifier())?,
                None => f.write_str(script.as_str())?,
            }

            separator = ", ";
        }

        if !region.is_default() {
            f.write_str(separator)?;
            f.write_str(region.name().unwrap_or(region.as_str()))?;
        }

        if !script.is_default() || !region.is_default() {
            f.write_str(")")?;
        }

        Ok(())
    }
}

impl fmt::Display for Locale {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.to_buf()?.as_str())
    }
}

/// Formats as `Locale(en-US)`, naming the type around the display form.
/// [`Locale::DEFAULT`] shows `Locale(default)`.
impl fmt::Debug for Locale {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Locale({self})")
    }
}

/// As [`Locale::from_code`], but saying why on failure.
///
/// An empty string and `"default"` are errors, so [`Locale::DEFAULT`] does not
/// parse back from what it displays as. [`Locale::from_stored`] takes both.
impl FromStr for Locale {
    type Err = ParseLocaleErr;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Self::parse(s)?;

        if value.is_default() {
            return Err(ParseLocaleErr::new(ParseLocaleErrKind::Malformed));
        }

        Ok(value)
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl serde::Serialize for Locale {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Not `collect_str`, which allocates a string by default.
        let buf = self.to_buf().map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(buf.as_str())
    }
}

/// From the string form, keeping well-formed codes that are missing from the
/// tables; see [Serialization](crate#serialization).
#[cfg(feature = "serde")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
impl<'de> serde::Deserialize<'de> for Locale {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = Locale;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a 'language[-script][-region]' locale code or 'default'")
            }

            #[inline]
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Locale::decode(v).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// A fixed buffer to format into without allocating.
#[derive(Default)]
struct Buf {
    bytes: [u8; 16],
    len: usize,
}

impl Buf {
    fn as_str(&self) -> &str {
        let bytes = self.bytes.get(..self.len).unwrap_or_default();
        core::str::from_utf8(bytes).unwrap_or_default()
    }
}

impl fmt::Write for Buf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len.checked_add(s.len()).ok_or(fmt::Error)?;
        let target = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;

        for (o, b) in target.iter_mut().zip(s.bytes()) {
            *o = b;
        }

        self.len = end;
        Ok(())
    }
}

/// Stored as the integer of [`Locale::to_u64`]; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::FromColumn<'_> for Locale {
    type Type = sqll_core::ty::Integer;

    #[inline]
    fn from_column<S>(stmt: &S, index: sqll_core::ty::Integer) -> sqll_core::Result<Self>
    where
        S: ?Sized + sqll_core::Columns,
    {
        let value = i64::from_column(stmt, index)?;

        // Only the shape is checked, so that a code missing from the current
        // tables still reads.
        Locale::from_u64_lossless(value.cast_unsigned())
            .ok_or_else(|| sqll_core::Error::mismatch("invalid stored locale"))
    }
}

/// Stored as the integer of [`Locale::to_u64`]; see
/// [Storage in SQLite](crate#storage-in-sqlite).
#[cfg(feature = "sqll")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
impl sqll_core::BindValue for Locale {
    #[inline]
    fn bind_value<S>(&self, stmt: &mut S, index: sqll_core::Index) -> sqll_core::Result<()>
    where
        S: ?Sized + sqll_core::Parameters,
    {
        stmt.bind_integer(index, self.to_u64().cast_signed())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn debug_names_the_type() {
        let en_us = Locale::new(Language::ENG, Country::US);
        assert_eq!(alloc::format!("{en_us:?}"), "Locale(en-US)");
        assert_eq!(alloc::format!("{:?}", Locale::DEFAULT), "Locale(default)");
    }

    use alloc::string::ToString;
    use alloc::vec::Vec;

    use super::*;

    /// The table is sorted by language then country, which `by_language`'s
    /// binary search relies on.
    #[test]
    fn table_is_sorted_by_language_then_region() {
        assert!(
            iter().is_sorted_by(|a, b| (a.language(), a.region()) < (b.language(), b.region()))
        );
        assert!(iter().is_sorted_by_key(|e| (e.to_language(), e.to_region())));
    }

    #[test]
    fn by_language_matches_a_full_scan() {
        for language in crate::language::iter().map(|e| e.to_language()) {
            let found = by_language(language);
            let expected = iter()
                .filter(|e| e.to_language() == language)
                .collect::<Vec<_>>();
            assert_eq!(found.len(), expected.len(), "{language:?}");
            assert!(found.eq(expected), "{language:?}");
        }

        assert_eq!(by_language(Language::DEFAULT).len(), 0);
    }

    #[test]
    fn by_region_matches_a_full_scan() {
        for region in crate::region::iter().map(|e| e.to_region()) {
            let expected = iter().filter(|e| e.region() == region.as_str());
            assert!(by_region(region).eq(expected), "{region:?}");
        }

        assert_eq!(by_region(Region::DEFAULT).count(), 0);
    }

    #[test]
    fn every_entry_is_a_listed_locale() {
        for entry in iter() {
            let language = entry.to_language();
            let region = entry.to_region();
            assert!(!language.is_default(), "{entry:?}");
            assert!(!region.is_default(), "{entry:?}");
            assert_eq!(language, Language::new(entry.language().as_bytes()));
            assert_eq!(region, Region::new(entry.region().as_bytes()));

            let locale = entry.to_locale();
            assert_eq!(
                locale,
                Locale::new(language, Country::DEFAULT).with_region(region)
            );
            assert!(locale.is_listed(), "{entry:?}");
            assert_eq!(locale.to_string().parse::<Locale>(), Ok(locale));
            assert_eq!(Locale::from_u64(locale.to_u64()), locale);
            assert_eq!(Locale::from_u64_lossless(locale.to_u64()), Some(locale));
        }
    }

    #[test]
    fn parse_errors_say_which_part_failed() {
        use ParseLocaleErrKind::*;

        let cases = [
            ("zz", UnknownLanguage),
            ("zz-US", UnknownLanguage),
            ("zzz-US", UnknownLanguage),
            ("zz-USA", UnknownLanguage),
            ("zz-Hant-TW", UnknownLanguage),
            ("zh-Abcd", UnknownScript),
            ("zh-Abcd-TW", UnknownScript),
            ("zh-Hant-ZZ", UnknownRegion),
            ("zh-Hant-", Malformed),
            ("zh--TW", Malformed),
            ("zh-TW-Hant", Malformed),
            ("zh-default-TW", Malformed),
            ("zh-Hant-TW-x", Malformed),
            ("en-999", UnknownRegion),
            ("en-840", UnknownRegion),
            ("en-41", Malformed),
            ("en-4190", Malformed),
            ("en-4A9", Malformed),
            ("419", Malformed),
            ("en-419-Latn", Malformed),
            ("de-1996", Malformed),
            ("en-ZZ", UnknownRegion),
            ("eng-zz", UnknownRegion),
            ("en_US", Malformed),
            ("en-", Malformed),
            ("-US", Malformed),
            ("en-default", Malformed),
            ("default-US", Malformed),
            ("en-USA", Malformed),
            ("en-US-x", Malformed),
            ("e", Malformed),
            ("english", Malformed),
            ("e1-US", Malformed),
            ("en - US", Malformed),
            ("en- US", Malformed),
            ("en -US", Malformed),
            ("en-\tUS", Malformed),
            ("en-\u{a0}US", Malformed),
            ("zh - Hant", Malformed),
            ("zh - Hant-TW", Malformed),
            ("zh-Hant - TW", Malformed),
            ("zh-Hant- TW", Malformed),
            ("zz - US", Malformed),
            ("en - ", Malformed),
        ];

        for (input, kind) in cases {
            let err = input.parse::<Locale>().unwrap_err();
            assert_eq!(err.kind(), kind, "{input}");
            assert_eq!(Locale::from_stored(input), None, "{input}");
        }
    }

    #[test]
    fn code_parse_errors_say_unknown_or_malformed() {
        use crate::country::ParseCountryErrKind;
        use crate::language::ParseLanguageErrKind;

        for (input, kind) in [
            ("zz", ParseLanguageErrKind::Unknown),
            ("zzz", ParseLanguageErrKind::Unknown),
            ("e", ParseLanguageErrKind::Malformed),
            ("engl", ParseLanguageErrKind::Malformed),
            ("e1", ParseLanguageErrKind::Malformed),
        ] {
            let err = input.parse::<Language>().unwrap_err();
            assert_eq!(err.kind(), kind, "{input}");
        }

        for (input, kind) in [
            ("ZZ", ParseCountryErrKind::Unknown),
            ("U", ParseCountryErrKind::Malformed),
            ("USA", ParseCountryErrKind::Malformed),
            ("U1", ParseCountryErrKind::Malformed),
        ] {
            let err = input.parse::<Country>().unwrap_err();
            assert_eq!(err.kind(), kind, "{input}");
        }
    }

    #[test]
    fn display_name_falls_back_to_codes() {
        // "qqq" and "QQ" are well formed but in neither table.
        let locale = Locale::from_u64_lossless(0x5151_0000_7171_7100).unwrap();
        assert_eq!(locale.to_string(), "qqq-QQ");
        assert_eq!(locale.display_name().to_string(), "qqq (QQ)");

        let locale = Locale::new(
            Language::new(b"swe"),
            Country::from_raw_unchecked(*b"QQ\0\0"),
        );
        assert_eq!(locale.display_name().to_string(), "Swedish (QQ)");
    }

    #[test]
    fn scripts_round_trip() {
        for entry in crate::script::iter() {
            let script = entry.to_script();
            assert_eq!(unpack_script(pack_script(script)), Some(script));

            for country in [Country::DEFAULT, Country::US] {
                let locale = Locale::new(Language::ENG, country).with_script(script);
                assert_eq!(locale.language(), Language::ENG);
                assert_eq!(locale.script(), script);
                assert_eq!(locale.country(), country);
                assert_eq!(locale.to_string().parse::<Locale>(), Ok(locale));
                assert_eq!(Locale::from_u64(locale.to_u64()), locale);
                assert_eq!(Locale::from_u64_lossless(locale.to_u64()), Some(locale));
            }
        }
    }

    #[test]
    fn parses_scripts_in_any_case() {
        for code in ["zh-Hant-TW", "zh-hant-tw", "ZH-HANT-TW", "zho-hANT-Tw"] {
            assert_eq!(code.parse::<Locale>().unwrap().to_string(), "zh-Hant-TW");
        }
    }

    #[test]
    fn regions() {
        let locale: Locale = "es-419".parse().unwrap();
        assert_eq!(locale.region(), Region::LATIN_AMERICA);
        assert_eq!(locale.country(), Country::DEFAULT);
        assert_eq!(locale.to_u64(), 0x01a3_0000_7370_6100);
        assert_eq!(locale.flag().unwrap().as_str(), "MX");
        assert!(locale.is_listed());
        assert_eq!(locale.display_name().to_string(), "Spanish (Latin America)");

        let locale: Locale = "sr-latn-xk".parse().unwrap();
        assert_eq!(locale.to_string(), "sr-Latn-XK");
        assert_eq!(locale.country(), Country::DEFAULT);
        assert!(locale.is_listed());
        assert_eq!(locale.display_name().to_string(), "Serbian (Latin, Kosovo)");

        for entry in crate::region::iter() {
            let region = entry.to_region();

            for script in [Script::DEFAULT, Script::LATN] {
                let locale = Locale::new(Language::ENG, Country::DEFAULT)
                    .with_script(script)
                    .with_region(region);
                assert_eq!(locale.language(), Language::ENG);
                assert_eq!(locale.script(), script);
                assert_eq!(locale.region(), region);
                assert_eq!(locale.to_string().parse::<Locale>(), Ok(locale));
                assert_eq!(Locale::from_u64(locale.to_u64()), locale);
                assert_eq!(Locale::from_u64_lossless(locale.to_u64()), Some(locale));
            }
        }
    }

    /// Exactly the 16 bits that are a well-formed region are kept.
    #[test]
    fn packed_regions() {
        for value in 0..=u16::MAX {
            let [a, b] = value.to_be_bytes();
            let letters = a.is_ascii_uppercase() && b.is_ascii_uppercase();
            let region = unpack_region(value);
            assert_eq!(region.is_some(), value <= 999 || letters, "{value:#x}");
            assert!(region.is_none_or(|r| pack_region(r) == value), "{value:#x}");
        }
    }

    #[test]
    fn flags_of_locales() {
        let first = |code: &str| code.parse::<Locale>().unwrap().flag();

        for (code, flag) in [
            ("en", "US"),
            ("en-US", "US"),
            ("en-GB", "GB"),
            ("en-150", "GB"),
            ("en-001", "GB"),
            ("en-Latn-001", "GB"),
            ("en-Latn", "US"),
            ("es", "ES"),
            ("es-MX", "MX"),
            ("es-419", "MX"),
            ("es-Latn-419", "MX"),
            ("zh", "CN"),
            ("zh-Hans", "CN"),
            ("zh-Hant", "TW"),
            ("zh-Hant-HK", "HK"),
            ("sq", "AL"),
            ("sq-XK", "XK"),
            ("sr", "RS"),
            ("sr-XK", "XK"),
            ("sr-Latn-XK", "XK"),
            ("en-XK", "XK"),
        ] {
            let found = first(code).unwrap();
            assert_eq!(found.as_str(), flag, "{code}");
            assert_eq!(found.region(), Region::from_code(flag), "{code}");
        }

        // One of its own is the only one.
        for (code, flag) in [("en-GB", "GB"), ("sq-XK", "XK")] {
            let locale: Locale = code.parse().unwrap();
            assert!(locale.flags().map(|f| f.to_string()).eq([flag]), "{code}");
        }

        assert!("en".parse::<Locale>().unwrap().flags().count() > 1);
        assert_eq!(Locale::DEFAULT.flags().count(), 0);
        assert_eq!(Locale::UNKNOWN.flags().count(), 0);
        // A region missing from the tables does not go by the lists.
        assert_eq!(Locale::decode("en-QQ").unwrap().flags().count(), 0);

        for flag in flags() {
            assert!(flag.region().unwrap().to_iso().is_some(), "{flag}");
            assert_eq!(alloc::format!("{flag:?}"), alloc::format!("Flag({flag})"));
        }
    }

    /// Every language with an ISO 639-1 code has a flag.
    #[test]
    fn every_part1_language_has_a_flag() {
        for entry in crate::language::iter().filter(|e| e.part1().is_some()) {
            let locale = Locale::new(entry.to_language(), Country::DEFAULT);
            assert!(locale.flag().is_some(), "{locale}");
        }
    }

    #[test]
    fn decoding_keeps_unknown_codes() {
        for code in [
            "qqq",
            "qqq-QQ",
            "en-QQ",
            "en-Qqqq-US",
            "qqq-Qqqq-999",
            "en-XK",
        ] {
            let locale = Locale::decode(code).unwrap();
            assert_eq!(locale.to_string(), code);
            assert_eq!(Locale::from_u64_lossless(locale.to_u64()), Some(locale));
        }

        assert_eq!(
            Locale::decode("QQQ-qQQQ-qq").unwrap().to_string(),
            "qqq-Qqqq-QQ"
        );
        assert_eq!(Locale::decode("sv-SE"), "sv-SE".parse());
        assert_eq!(Locale::decode("default"), Ok(Locale::DEFAULT));

        for code in [
            "zz",
            "zz-US",
            "en-",
            "en_US",
            "en-USA",
            "en-default",
            "q1q",
            "en-Q1",
            "é",
        ] {
            assert_eq!(Locale::decode(code), code.parse(), "{code}");
            assert!(Locale::decode(code).is_err(), "{code}");
        }
    }

    const _: () = assert!(size_of::<Locale>() == 8);
    const _: () = assert!(size_of::<Option<Locale>>() == 8);

    #[test]
    fn the_default_is_not_none() {
        assert_ne!(Some(Locale::DEFAULT), None);
        assert_eq!(Locale::default(), Locale::DEFAULT);
        assert_eq!(Locale::DEFAULT.to_u64(), 0);
        assert_eq!(Locale::from_u64(0), Locale::DEFAULT);
        assert_eq!(Locale::from_u64_lossless(0), Some(Locale::DEFAULT));
    }

    #[test]
    fn orders_by_language_script_country() {
        let sorted = [
            "default",
            "sr",
            "sr-BA",
            "sr-RS",
            "sr-Cyrl",
            "sr-Cyrl-RS",
            "sr-Latn",
            "sr-Latn-419",
            "sr-Latn-BA",
            "zh",
            "zh-TW",
            "zh-Hans",
            "zh-Hant",
            "zh-Hant-HK",
        ]
        .map(|code| Locale::from_stored(code).unwrap());

        assert!(sorted.is_sorted());
    }

    #[test]
    fn language_bits_of_the_integer() {
        let [with, without, other] =
            ["zh-Hant-TW", "zh-TW", "en-TW"].map(|code| code.parse::<Locale>().unwrap().to_u64());

        // The low 32 bits are not the language alone.
        assert_ne!(with as u32, without as u32);

        assert_eq!(with & 0xffff_ff00, 0x7a68_6f00);
        assert_eq!(without & 0xffff_ff00, 0x7a68_6f00);
        assert_eq!(other & 0xffff_ff00, 0x656e_6700);
    }

    /// An unknown script is dropped by `from_u64` and kept by
    /// `from_u64_lossless`; bits that are not a script are rejected.
    #[test]
    fn unknown_and_malformed_packed_scripts() {
        let en_us = Locale::EN_US.to_u64();
        // "Abcd".
        let value = en_us | (0x88 << 32) | 0x64;
        assert_eq!(Locale::from_u64(value), Locale::EN_US);
        let locale = Locale::from_u64_lossless(value).unwrap();
        assert_eq!(locale.to_string(), "en-Abcd-US");
        assert_eq!(locale.to_u64(), value);
        assert_eq!(
            locale.display_name().to_string(),
            "English (Abcd, United States)"
        );

        // One letter alone, a letter past Z, and above the 20 bits.
        for bits in [0x01, 0x0fff_0000_00ff, 0x1000_0000_0000] {
            assert_eq!(Locale::from_u64_lossless(en_us | bits), None, "{bits:#x}");
            assert_eq!(Locale::from_u64(en_us | bits), Locale::EN_US, "{bits:#x}");
        }
    }

    #[test]
    fn whitespace_around_the_whole_code_is_ignored() {
        assert_eq!(" en-US\n".parse(), Ok(Locale::EN_US));
        assert_eq!(Locale::from_stored(" default "), Some(Locale::DEFAULT));
    }

    /// Neither nothing nor the sentinel is a value to enter, but both are still read
    /// where they are stored.
    #[test]
    fn an_empty_string_and_default_do_not_parse() {
        use crate::country::ParseCountryErrKind;
        use crate::region::ParseRegionErrKind;

        for code in ["", "  ", "\n", "default", "DEFAULT", " Default\n"] {
            assert_eq!(
                code.parse::<Locale>().map_err(|e| e.kind()),
                Err(ParseLocaleErrKind::Malformed)
            );
            assert_eq!(
                code.parse::<Language>().map_err(|e| e.kind()),
                Err(ParseLanguageErrKind::Malformed)
            );
            assert_eq!(
                code.parse::<Country>().map_err(|e| e.kind()),
                Err(ParseCountryErrKind::Malformed)
            );
            assert_eq!(
                code.parse::<Region>().map_err(|e| e.kind()),
                Err(ParseRegionErrKind::Malformed)
            );
            assert_eq!(
                code.parse::<Script>().map_err(|e| e.kind()),
                Err(ParseScriptErrKind::Malformed)
            );

            assert_eq!(Locale::from_stored(code), Some(Locale::DEFAULT));
            assert_eq!(Locale::decode(code), Ok(Locale::DEFAULT));
            assert_eq!(Language::from_stored(code), Some(Language::DEFAULT));
            assert_eq!(Language::decode(code), Ok(Language::DEFAULT));
            assert_eq!(Country::from_stored(code), Some(Country::DEFAULT));
            assert_eq!(Country::decode(code), Ok(Country::DEFAULT));
            assert_eq!(Region::from_stored(code), Some(Region::DEFAULT));
            assert_eq!(Region::decode(code), Ok(Region::DEFAULT));
            assert_eq!(Script::from_stored(code), Some(Script::DEFAULT));
            assert_eq!(Script::decode(code), Ok(Script::DEFAULT));
        }
    }

    #[test]
    fn no_language_is_always_the_default() {
        // "US", "Latn", both, and "QQ", which is not in the table.
        let us = 0x5553_0000_0000_0000;
        let latn = Locale::new(Language::ENG, Country::DEFAULT)
            .with_script(Script::LATN)
            .to_u64()
            & !0xffff_ff00;
        let stored = [us, latn, us | latn, 0x5151_0000_0000_0000]
            .map(|value| Locale::from_u64_lossless(value).unwrap());

        let built = [
            Locale::new(Language::DEFAULT, Country::US),
            Locale::new(Language::DEFAULT, Country::US).with_script(Script::LATN),
            Locale::DEFAULT.with_script(Script::LATN),
            Locale::from_u64(us),
            Locale::from_u64(latn),
            // "qqq-US", whose language is not in the table.
            Locale::from_u64(us | 0x7171_7100),
        ];

        for locale in stored.into_iter().chain(built) {
            assert!(locale.is_default());
            assert_eq!(locale, Locale::DEFAULT);
            assert_eq!(locale.script(), Script::DEFAULT);
            assert_eq!(locale.country(), Country::DEFAULT);
            assert_eq!(locale.flag(), None);
            assert_eq!(locale.to_u64(), 0);
            assert_eq!(Locale::from_stored(&locale.to_string()), Some(locale));
        }

        // Malformed components are still rejected without a language.
        assert_eq!(Locale::from_u64_lossless(0x3132_0000_0000_0000), None);
        assert_eq!(Locale::from_u64_lossless(0x01), None);
    }

    #[test]
    fn display_honours_width_and_precision() {
        use alloc::format;

        assert_eq!(format!("{:>6}|", Language::ENG), "   eng|");
        assert_eq!(format!("{:<6}|", Country::US), "US    |");
        assert_eq!(format!("{:^6}|", Script::LATN), " Latn |");
        assert_eq!(format!("{:->9}|", Country::DEFAULT), "--default|");
        assert_eq!(format!("{:>8}|", Locale::EN_US), "   en-US|");
        assert_eq!(format!("{:.2}|", Locale::EN_US), "en|");
        assert_eq!(format!("{:<9}|", Locale::DEFAULT), "default  |");

        let longest: Locale = "yue-Hant-HK".parse().unwrap();
        assert_eq!(format!("{longest:>13}|"), "  yue-Hant-HK|");
        assert_eq!(format!("{longest:>4}|"), "yue-Hant-HK|");
    }

    #[test]
    fn contains_rejects_long_keys() {
        assert!(!contains("english", "US"));
        assert!(!contains("eng", "USA"));
    }
}

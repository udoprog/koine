//! Date and time patterns of locales, from [Unicode CLDR]: the full, long,
//! medium and short formats of each locale, as the pattern strings of
//! [UTS #35] with their quotes intact (`M/d/yy`, `h:mm a`, `'kl'. HH.mm`).
//!
//! A locale without patterns of its own gets those of its language, in its
//! script where one is given (`sr-Latn`) or implied by the region (`zh-TW`
//! is `zh-Hant-TW`, and `sr-ME`, written in two, is `sr-Latn-ME`, the
//! likelier). A locale CLDR lacks altogether (including
//! [`Locale::DEFAULT`]) gets the ones of `root`, which are ISO 8601 style.
//! See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! The month, weekday and AM/PM names the patterns' name fields stand for
//! come from the same locale ([`Locale::month_name`],
//! [`Locale::weekday_name`], [`Locale::day_period`]), in the [`Context`] and
//! [`Width`] a field asks for, resolved the same way.
//!
//! A [`Pattern`] parses a pattern string. With the `jiff` feature it also
//! formats jiff dates and times in a locale, names, day periods and eras
//! included, and converts to a jiff `strtime` format as long as it only has
//! numeric fields. It formats every locale's own patterns but the full and long
//! times, which have a zone, and writes numbers in Latin digits for all of
//! them.
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//! [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Format_Patterns
//!
//! # Examples
//!
//! ```
//! use koine::Locale;
//! use koine::dates::FormatLength;
//!
//! let en_us: Locale = "en-US".parse()?;
//! assert_eq!(en_us.date_pattern(FormatLength::Short), "M/d/yy");
//!
//! let de_de: Locale = "de-DE".parse()?;
//! assert_eq!(de_de.date_pattern(FormatLength::Short), "dd.MM.yy");
//! assert_eq!(de_de.time_pattern(FormatLength::Short), "HH:mm");
//!
//! use koine::dates::{Context, Width};
//! assert_eq!(de_de.month_name(3, Context::Format, Width::Wide), Some("März"));
//! # Ok::<_, koine::locale::ParseLocaleErr>(())
//! ```

use koine_data::dates as data;

use crate::Locale;

pub use self::names::{Context, DayPeriod, Width};
pub use crate::weekday::Weekday;

mod names;

mod pattern;
pub use self::pattern::{Error, Pattern, Token, Tokens};

#[cfg(feature = "jiff")]
mod strtime;

/// How long a date or time format is.
///
/// # Examples
///
/// ```
/// use koine::Locale;
/// use koine::dates::FormatLength;
///
/// let pattern = |length| Locale::EN_US.date_pattern(length);
/// assert_eq!(pattern(FormatLength::Full), "EEEE, MMMM d, y");
/// assert_eq!(pattern(FormatLength::Long), "MMMM d, y");
/// assert_eq!(pattern(FormatLength::Medium), "MMM d, y");
/// assert_eq!(pattern(FormatLength::Short), "M/d/yy");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FormatLength {
    /// The most complete form, such as `EEEE, MMMM d, y`.
    Full,
    /// A long form, such as `MMMM d, y`.
    Long,
    /// A medium form, such as `MMM d, y`.
    Medium,
    /// The shortest form, such as `M/d/yy`.
    Short,
}

impl FormatLength {
    const fn to_data(self) -> data::Length {
        match self {
            Self::Full => data::Length::Full,
            Self::Long => data::Length::Long,
            Self::Medium => data::Length::Medium,
            Self::Short => data::Length::Short,
        }
    }
}

/// The tag koine-data has a locale's patterns and names under.
fn tag(locale: &Locale) -> data::Tag {
    let [a, b, c, _] = locale.language().to_raw();
    let [d, e, f, _] = locale.region().to_raw();
    data::Tag::new([a, b, c], locale.script().to_raw(), [d, e, f])
}

#[cfg_attr(koine_docsrs, doc(cfg(feature = "dates")))]
impl Locale {
    /// The date pattern of this locale at `length`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::FormatLength;
    ///
    /// let en_au: Locale = "en-AU".parse()?;
    /// assert_eq!(en_au.date_pattern(FormatLength::Short), "d/M/yy");
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    pub fn date_pattern(&self, length: FormatLength) -> &'static str {
        data::date_pattern(tag(self), length.to_data())
    }

    /// The time pattern of this locale at `length`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::FormatLength;
    ///
    /// assert_eq!(Locale::EN_US.time_pattern(FormatLength::Short), "h:mm\u{202f}a");
    /// ```
    pub fn time_pattern(&self, length: FormatLength) -> &'static str {
        data::time_pattern(tag(self), length.to_data())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(code: &str) -> Locale {
        code.parse().unwrap()
    }

    #[test]
    fn known_values() {
        use FormatLength::*;

        assert_eq!(l("en-US").date_pattern(Short), "M/d/yy");
        assert_eq!(l("en-US").date_pattern(Full), "EEEE, MMMM d, y");
        assert_eq!(l("de-DE").date_pattern(Short), "dd.MM.yy");
        assert_eq!(l("de-DE").date_pattern(Medium), "dd.MM.y");
        assert_eq!(l("de-DE").time_pattern(Full), "HH:mm:ss zzzz");

        // en_AU goes through en_001, which differs from en.
        assert_eq!(l("en-AU").date_pattern(Short), "d/M/yy");
        assert_eq!(l("en-AU").date_pattern(Long), "d MMMM y");

        // es_MX has patterns of its own; es_419 is its parent.
        assert_eq!(l("es-MX").date_pattern(Short), "dd/MM/yy");
        assert_eq!(l("es-ES").date_pattern(Short), "d/M/yy");
        assert_eq!(l("es-MX").date_pattern(Long), "d 'de' MMMM 'de' y");

        // A language without a country, and a country CLDR has no locale for.
        assert_eq!(l("de").date_pattern(Short), "dd.MM.yy");
        assert_eq!(l("de-NO").date_pattern(Short), "dd.MM.yy");

        // CLDR's zh_TW is zh_Hant_TW.
        assert_eq!(l("zh-TW").date_pattern(Short), "y/M/d");
        assert_eq!(l("zh").date_pattern(Short), "y/M/d");
    }

    #[test]
    fn scripts() {
        use FormatLength::*;

        // Given, implied by the country, and without a country.
        for code in ["zh-Hant-TW", "zh-TW", "zh-Hant"] {
            assert_eq!(l(code).date_pattern(Medium), "y年M月d日", "{code}");
            assert_eq!(l(code).time_pattern(Short), "Bh:mm", "{code}");
        }

        assert_eq!(l("zh-Hans-TW").time_pattern(Short), "HH:mm");

        // CLDR has these in several scripts, and the country's likely one is
        // not always the language's.
        for (code, script) in [
            ("zh-CN", "zh-Hans-CN"),
            ("zh-HK", "zh-Hant-HK"),
            ("zh-MO", "zh-Hant-MO"),
            ("sr-RS", "sr-Cyrl-RS"),
            ("sr-ME", "sr-Latn-ME"),
            ("pa-PK", "pa-Arab-PK"),
        ] {
            let (plain, scripted) = (l(code), l(script));

            for length in [Full, Long, Medium, Short] {
                assert_eq!(plain.date_pattern(length), scripted.date_pattern(length));
                assert_eq!(plain.time_pattern(length), scripted.time_pattern(length));
            }

            for month in 1..=12 {
                assert_eq!(
                    plain.month_name(month, Context::Format, Width::Wide),
                    scripted.month_name(month, Context::Format, Width::Wide),
                    "{code}"
                );
            }
        }

        assert_eq!(l("zh-HK").date_pattern(Short), "d/M/y");
        assert_eq!(l("zh-HK").time_pattern(Short), "ah:mm");
        assert_eq!(l("zh-CN").date_pattern(Short), "y/M/d");
        assert_eq!(l("zh-CN").time_pattern(Short), "HH:mm");

        let january = |code, name| {
            let locale = l(code);
            assert_eq!(
                locale.month_name(1, Context::Format, Width::Wide),
                Some(name)
            );
        };

        january("sr-ME", "januar");
        january("sr-RS", "јануар");

        // A script CLDR has no locale for, which is the language's own.
        assert_eq!(l("en-Latn-US"), l("en-US").with_script(crate::Script::LATN));
        assert_eq!(l("en-Latn-US").date_pattern(Short), "M/d/yy");
        assert_eq!(l("en-Latn-AU").date_pattern(Short), "d/M/yy");

        // Somali is not usually in Arabic, so it does not use Somali's.
        assert_eq!(l("so-Arab").date_pattern(Short), "y-MM-dd");
        assert_ne!(l("so").date_pattern(Short), "y-MM-dd");
    }

    #[test]
    fn regions() {
        use FormatLength::*;

        assert_eq!(l("es-419").time_pattern(Short), "h:mm\u{202f}a");
        assert_eq!(l("es-ES").time_pattern(Short), "H:mm");
        assert_eq!(l("en-001").date_pattern(Short), "dd/MM/y");
        assert_eq!(l("en-150").time_pattern(Short), "HH:mm");
        assert_eq!(l("sq-XK").time_pattern(Short), "HH:mm");
        assert_eq!(
            l("sr-XK").date_pattern(Full),
            l("sr-Cyrl-XK").date_pattern(Full)
        );

        // A region CLDR has no locale for in this language.
        assert_eq!(l("de-419").date_pattern(Short), l("de").date_pattern(Short));
    }

    #[test]
    fn root_is_the_fallback() {
        use FormatLength::*;

        assert_eq!(Locale::DEFAULT.date_pattern(Short), "y-MM-dd");
        assert_eq!(Locale::DEFAULT.time_pattern(Short), "HH:mm");
        assert_eq!(Locale::DEFAULT.date_pattern(Full), "y MMMM d, EEEE");
    }
}

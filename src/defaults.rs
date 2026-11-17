//! Regional conventions of countries and locales, from [Unicode CLDR]: the
//! first day of the week, the weekend, the minimum days in the first week of
//! the year, and the preferred hour cycle.
//!
//! A country without data of its own gets the world (`001`) value, as
//! [UTS #35] specifies, and so do [`Country::DEFAULT`] and a [`Locale`]
//! without a country. See [Data sources](crate#data-sources).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//! [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Week_Data
//!
//! ```
//! use koine::Country;
//! use koine::defaults::{HourCycle, Weekday};
//!
//! assert_eq!(Country::US.first_day_of_week(), Weekday::Sunday);
//! assert_eq!(Country::US.weekend(), (Weekday::Saturday, Weekday::Sunday));
//! assert_eq!(Country::US.hour_cycle(), HourCycle::H12);
//!
//! let germany = Country::new(b"DE");
//! assert_eq!(germany.first_day_of_week(), Weekday::Monday);
//! assert_eq!(germany.min_days_in_first_week(), 4);
//! assert_eq!(germany.hour_cycle(), HourCycle::H23);
//! ```

#[cfg(feature = "locale")]
use crate::Locale;
use crate::country::Country;

#[allow(clippy::match_like_matches_macro)]
#[rustfmt::skip]
mod generated;

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

/// How a clock counts the hours of the day, named as in [UTS #35] and
/// ECMA-402.
///
/// CLDR's day-period forms (`hb`, `hB`, as in "3 in the afternoon") are
/// [`HourCycle::H12`].
///
/// [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum HourCycle {
    /// 0 to 11, with AM and PM (pattern symbol `K`).
    H11,
    /// 1 to 12, with AM and PM (pattern symbol `h`).
    H12,
    /// 0 to 23 (pattern symbol `H`).
    H23,
    /// 1 to 24 (pattern symbol `k`).
    H24,
}

impl HourCycle {
    /// Whether this is a 12-hour clock with AM and PM.
    ///
    /// ```
    /// use koine::defaults::HourCycle;
    ///
    /// assert!(HourCycle::H12.is_12_hour());
    /// assert!(!HourCycle::H23.is_12_hour());
    /// ```
    #[inline]
    pub const fn is_12_hour(self) -> bool {
        matches!(self, Self::H11 | Self::H12)
    }
}

const fn alpha2(country: Country) -> [u8; 2] {
    let [a, b, ..] = country.to_raw();
    [a, b]
}

#[cfg_attr(koine_docsrs, doc(cfg(feature = "defaults")))]
impl Country {
    /// The first day of the week.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Country::GB.first_day_of_week(), Weekday::Monday);
    /// assert_eq!(Country::US.first_day_of_week(), Weekday::Sunday);
    /// ```
    #[inline]
    pub const fn first_day_of_week(&self) -> Weekday {
        generated::first_day(&alpha2(*self))
    }

    /// The minimum number of days of a week in a year for it to count as
    /// that year's first week: 4 gives ISO 8601 week numbers, 1 makes the
    /// week holding January 1st the first.
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::GB.min_days_in_first_week(), 4);
    /// assert_eq!(Country::US.min_days_in_first_week(), 1);
    /// ```
    #[inline]
    pub const fn min_days_in_first_week(&self) -> u8 {
        generated::min_days(&alpha2(*self))
    }

    /// The first and last day of the weekend.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::Weekday;
    ///
    /// let saudi_arabia = Country::new(b"SA");
    /// assert_eq!(saudi_arabia.weekend(), (Weekday::Friday, Weekday::Saturday));
    /// ```
    #[inline]
    pub const fn weekend(&self) -> (Weekday, Weekday) {
        let alpha2 = alpha2(*self);
        (
            generated::weekend_start(&alpha2),
            generated::weekend_end(&alpha2),
        )
    }

    /// The preferred hour cycle.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::HourCycle;
    ///
    /// assert_eq!(Country::JP.hour_cycle(), HourCycle::H23);
    /// assert_eq!(Country::US.hour_cycle(), HourCycle::H12);
    /// ```
    #[inline]
    pub const fn hour_cycle(&self) -> HourCycle {
        generated::hour_cycle(&alpha2(*self))
    }
}

#[cfg(feature = "locale")]
#[cfg_attr(koine_docsrs, doc(cfg(all(feature = "defaults", feature = "locale"))))]
impl Locale {
    /// The first day of the week of the locale's country.
    #[inline]
    pub const fn first_day_of_week(&self) -> Weekday {
        self.country().first_day_of_week()
    }

    /// The minimum days in the first week of the year of the locale's
    /// country, as [`Country::min_days_in_first_week`].
    #[inline]
    pub const fn min_days_in_first_week(&self) -> u8 {
        self.country().min_days_in_first_week()
    }

    /// The first and last day of the weekend of the locale's country.
    #[inline]
    pub const fn weekend(&self) -> (Weekday, Weekday) {
        self.country().weekend()
    }

    /// The preferred hour cycle: the locale's own where CLDR gives one, else
    /// its country's.
    ///
    /// ```
    /// use koine::{Country, Locale};
    /// use koine::defaults::HourCycle;
    ///
    /// let fr_ca: Locale = "fr-CA".parse()?;
    /// let en_ca: Locale = "en-CA".parse()?;
    /// assert_eq!(fr_ca.hour_cycle(), HourCycle::H23);
    /// assert_eq!(en_ca.hour_cycle(), HourCycle::H12);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub const fn hour_cycle(&self) -> HourCycle {
        let [a, b, c, _] = self.language().to_raw();

        match generated::locale_hour_cycle(&[a, b, c], &alpha2(self.country())) {
            Some(cycle) => cycle,
            None => self.country().hour_cycle(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        let c = |code: &[u8]| Country::new(code);

        assert_eq!(c(b"US").first_day_of_week(), Weekday::Sunday);
        assert_eq!(c(b"US").weekend(), (Weekday::Saturday, Weekday::Sunday));
        assert_eq!(c(b"US").min_days_in_first_week(), 1);
        assert_eq!(c(b"US").hour_cycle(), HourCycle::H12);

        assert_eq!(c(b"DE").first_day_of_week(), Weekday::Monday);
        assert_eq!(c(b"DE").min_days_in_first_week(), 4);
        assert_eq!(c(b"DE").hour_cycle(), HourCycle::H23);

        assert_eq!(c(b"SA").weekend(), (Weekday::Friday, Weekday::Saturday));
        assert_eq!(c(b"AE").weekend(), (Weekday::Saturday, Weekday::Sunday));
        assert_eq!(c(b"IR").weekend(), (Weekday::Friday, Weekday::Friday));

        // Not listed in weekData, so the world values.
        assert_eq!(c(b"AQ").first_day_of_week(), Weekday::Monday);
        assert_eq!(Country::DEFAULT.first_day_of_week(), Weekday::Monday);
        assert_eq!(Country::DEFAULT.hour_cycle(), HourCycle::H23);
    }

    #[cfg(feature = "locale")]
    #[test]
    fn locale_hour_cycle() {
        let l = |code: &str| code.parse::<Locale>().unwrap();

        assert_eq!(l("fr-FR").hour_cycle(), HourCycle::H23);
        assert_eq!(l("fr-CA").hour_cycle(), HourCycle::H23);
        assert_eq!(l("en-CA").hour_cycle(), HourCycle::H12);
        assert_eq!(l("en-IL").hour_cycle(), HourCycle::H23);
        assert_eq!(l("he-IL").hour_cycle(), HourCycle::H23);
        assert_eq!(l("hi-IN").hour_cycle(), HourCycle::H12);
        assert_eq!(l("en").hour_cycle(), HourCycle::H23);
        assert_eq!(l("en-US").first_day_of_week(), Weekday::Sunday);
    }
}

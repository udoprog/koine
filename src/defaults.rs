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
//! use koine::defaults::{HourCycle, MeasurementSystem, PaperSize, Weekday};
//!
//! assert_eq!(Country::US.first_day_of_week(), Weekday::Sunday);
//! assert_eq!(Country::US.weekend(), (Weekday::Saturday, Weekday::Sunday));
//! assert_eq!(Country::US.hour_cycle(), HourCycle::H12);
//!
//! let germany = Country::new(b"DE");
//! assert_eq!(germany.first_day_of_week(), Weekday::Monday);
//! assert_eq!(germany.min_days_in_first_week(), 4);
//! assert_eq!(germany.hour_cycle(), HourCycle::H23);
//! assert_eq!(germany.measurement_system(), MeasurementSystem::Metric);
//! assert_eq!(germany.paper_size(), PaperSize::A4);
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

/// A system of measurement.
///
/// CLDR marks its `measurementSystem` data as to be replaced by unit
/// preferences, but it is still present in release 48.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum MeasurementSystem {
    /// The metric system (SI).
    Metric,
    /// United States customary units.
    Us,
    /// United Kingdom units: metric with miles and pints.
    Uk,
}

/// A paper size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum PaperSize {
    /// ISO 216 A4, 210 by 297 mm.
    A4,
    /// US Letter, 8.5 by 11 inches.
    UsLetter,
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

    /// The measurement system.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// assert_eq!(Country::US.measurement_system(), MeasurementSystem::Us);
    /// assert_eq!(Country::GB.measurement_system(), MeasurementSystem::Uk);
    /// assert_eq!(Country::new(b"DE").measurement_system(), MeasurementSystem::Metric);
    /// ```
    #[inline]
    pub const fn measurement_system(&self) -> MeasurementSystem {
        generated::measurement_system(&alpha2(*self))
    }

    /// The system used for temperatures, which CLDR overrides for some
    /// countries: Liberia and Myanmar use Celsius, Belize and the Bahamas
    /// Fahrenheit.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// let liberia = Country::new(b"LR");
    /// assert_eq!(liberia.measurement_system(), MeasurementSystem::Us);
    /// assert_eq!(liberia.temperature_system(), MeasurementSystem::Metric);
    /// ```
    #[inline]
    pub const fn temperature_system(&self) -> MeasurementSystem {
        generated::temperature_system(&alpha2(*self))
    }

    /// The paper size.
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::PaperSize;
    ///
    /// assert_eq!(Country::US.paper_size(), PaperSize::UsLetter);
    /// assert_eq!(Country::new(b"DE").paper_size(), PaperSize::A4);
    /// ```
    #[inline]
    pub const fn paper_size(&self) -> PaperSize {
        generated::paper_size(&alpha2(*self))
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

    /// The measurement system of the locale's country.
    #[inline]
    pub const fn measurement_system(&self) -> MeasurementSystem {
        self.country().measurement_system()
    }

    /// The temperature system of the locale's country, as
    /// [`Country::temperature_system`].
    #[inline]
    pub const fn temperature_system(&self) -> MeasurementSystem {
        self.country().temperature_system()
    }

    /// The paper size of the locale's country.
    #[inline]
    pub const fn paper_size(&self) -> PaperSize {
        self.country().paper_size()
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

        assert_eq!(c(b"US").measurement_system(), MeasurementSystem::Us);
        assert_eq!(c(b"US").temperature_system(), MeasurementSystem::Us);
        assert_eq!(c(b"US").paper_size(), PaperSize::UsLetter);
        assert_eq!(c(b"GB").measurement_system(), MeasurementSystem::Uk);
        assert_eq!(c(b"GB").paper_size(), PaperSize::A4);
        assert_eq!(c(b"LR").measurement_system(), MeasurementSystem::Us);
        assert_eq!(c(b"LR").temperature_system(), MeasurementSystem::Metric);
        assert_eq!(c(b"MM").measurement_system(), MeasurementSystem::Uk);
        assert_eq!(c(b"MM").temperature_system(), MeasurementSystem::Metric);
        assert_eq!(c(b"BS").measurement_system(), MeasurementSystem::Metric);
        assert_eq!(c(b"BS").temperature_system(), MeasurementSystem::Us);
        assert_eq!(c(b"CA").measurement_system(), MeasurementSystem::Metric);
        assert_eq!(c(b"CA").paper_size(), PaperSize::UsLetter);

        // Not listed in weekData, so the world values.
        assert_eq!(c(b"AQ").first_day_of_week(), Weekday::Monday);
        assert_eq!(Country::DEFAULT.first_day_of_week(), Weekday::Monday);
        assert_eq!(Country::DEFAULT.hour_cycle(), HourCycle::H23);
        assert_eq!(c(b"AQ").measurement_system(), MeasurementSystem::Metric);
        assert_eq!(c(b"AQ").paper_size(), PaperSize::A4);
        assert_eq!(Country::DEFAULT.paper_size(), PaperSize::A4);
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
        assert_eq!(l("en-US").paper_size(), PaperSize::UsLetter);
        assert_eq!(l("en-GB").measurement_system(), MeasurementSystem::Uk);
        assert_eq!(l("en-GB").temperature_system(), MeasurementSystem::Uk);
        assert_eq!(l("en").paper_size(), PaperSize::A4);
    }
}

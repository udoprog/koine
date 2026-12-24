//! Conventions of countries, other regions and locales, from [Unicode CLDR]: the
//! first day of the week, the weekend, the minimum days in the first week of
//! the year, the preferred hour cycle, the measurement system and the paper
//! size.
//!
//! A region without data of its own gets the world (`001`) value, as
//! [UTS #35] specifies, and so do [`Country::DEFAULT`] and a [`Locale`]
//! without a region. See [Data sources](crate#data-sources).
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).
//!
//! [Unicode CLDR]: https://cldr.unicode.org
//! [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Week_Data
//!
//! # Examples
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
use crate::{Country, Region};
use koine_data::defaults as data;

pub use crate::weekday::Weekday;

/// How a clock counts the hours of the day, named as in [UTS #35] and
/// ECMA-402.
///
/// CLDR's day-period forms (`hb`, `hB`, as in "3 in the afternoon") are
/// [`HourCycle::H12`].
///
/// [UTS #35]: https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
///
/// # Examples
///
/// ```
/// use koine::Country;
/// use koine::defaults::HourCycle;
///
/// assert_eq!(Country::US.hour_cycle(), HourCycle::H12);
/// assert_eq!(Country::GB.hour_cycle(), HourCycle::H23);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    const fn from_data(cycle: data::HourCycle) -> Self {
        match cycle {
            data::HourCycle::H11 => Self::H11,
            data::HourCycle::H12 => Self::H12,
            data::HourCycle::H23 => Self::H23,
            data::HourCycle::H24 => Self::H24,
            // One from later data, which this version has no variant for: the
            // value of the world.
            _ => Self::H23,
        }
    }

    /// Whether this is a 12-hour clock with AM and PM.
    ///
    /// # Examples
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
/// preferences, but it is still present in release 49.
///
/// # Examples
///
/// ```
/// use koine::Country;
/// use koine::defaults::MeasurementSystem;
///
/// assert_eq!(Country::JP.measurement_system(), MeasurementSystem::Metric);
/// assert_eq!(Country::US.measurement_system(), MeasurementSystem::Us);
/// assert_eq!(Country::GB.measurement_system(), MeasurementSystem::Uk);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeasurementSystem {
    /// The metric system (SI).
    Metric,
    /// United States customary units.
    Us,
    /// United Kingdom units: metric with miles and pints.
    Uk,
}

impl MeasurementSystem {
    const fn from_data(system: data::MeasurementSystem) -> Self {
        match system {
            data::MeasurementSystem::Metric => Self::Metric,
            data::MeasurementSystem::Us => Self::Us,
            data::MeasurementSystem::Uk => Self::Uk,
            // One from later data, which this version has no variant for: the
            // value of the world.
            _ => Self::Metric,
        }
    }
}

/// A paper size.
///
/// # Examples
///
/// ```
/// use koine::Country;
/// use koine::defaults::PaperSize;
///
/// assert_eq!(Country::GB.paper_size(), PaperSize::A4);
/// assert_eq!(Country::US.paper_size(), PaperSize::UsLetter);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PaperSize {
    /// ISO 216 A4, 210 by 297 mm.
    A4,
    /// US Letter, 8.5 by 11 inches.
    UsLetter,
}

impl PaperSize {
    const fn from_data(size: data::PaperSize) -> Self {
        match size {
            data::PaperSize::A4 => Self::A4,
            data::PaperSize::UsLetter => Self::UsLetter,
            // One from later data, which this version has no variant for: the
            // value of the world.
            _ => Self::A4,
        }
    }
}

/// Call `$f` with the code of a region, empty for `DEFAULT`.
macro_rules! by_code {
    ($region:expr, $f:expr $(, $part:expr)*) => {
        match $region.to_raw() {
            [0, ..] => $f($($part,)* &[]),
            [a, b, 0, _] => $f($($part,)* &[a, b]),
            [a, b, c, _] => $f($($part,)* &[a, b, c]),
        }
    };
}

#[cfg_attr(koine_docsrs, doc(cfg(feature = "defaults")))]
impl Region {
    /// The first day of the week.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Region::WORLD.first_day_of_week(), Weekday::Monday);
    /// assert_eq!(Region::new(b"US").first_day_of_week(), Weekday::Sunday);
    /// ```
    #[inline]
    pub fn first_day_of_week(&self) -> Weekday {
        Weekday::from_data(by_code!(self, data::first_day))
    }

    /// The minimum days in the first week of the year, as
    /// [`Country::min_days_in_first_week`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    ///
    /// assert_eq!(Region::WORLD.min_days_in_first_week(), 1);
    /// assert_eq!(Region::new(b"SE").min_days_in_first_week(), 4);
    /// ```
    #[inline]
    pub fn min_days_in_first_week(&self) -> u8 {
        by_code!(self, data::min_days)
    }

    /// The first and last day of the weekend.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Region::WORLD.weekend(), (Weekday::Saturday, Weekday::Sunday));
    /// ```
    #[inline]
    pub fn weekend(&self) -> (Weekday, Weekday) {
        (
            Weekday::from_data(by_code!(self, data::weekend_start)),
            Weekday::from_data(by_code!(self, data::weekend_end)),
        )
    }

    /// The preferred hour cycle.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::HourCycle;
    ///
    /// assert_eq!(Region::LATIN_AMERICA.hour_cycle(), HourCycle::H12);
    /// assert_eq!(Region::WORLD.hour_cycle(), HourCycle::H23);
    /// ```
    #[inline]
    pub fn hour_cycle(&self) -> HourCycle {
        HourCycle::from_data(by_code!(self, data::hour_cycle))
    }

    /// The measurement system.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// assert_eq!(Region::WORLD.measurement_system(), MeasurementSystem::Metric);
    /// assert_eq!(Region::new(b"US").measurement_system(), MeasurementSystem::Us);
    /// ```
    #[inline]
    pub fn measurement_system(&self) -> MeasurementSystem {
        MeasurementSystem::from_data(by_code!(self, data::measurement_system))
    }

    /// The system used for temperatures, as [`Country::temperature_system`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// assert_eq!(Region::WORLD.temperature_system(), MeasurementSystem::Metric);
    /// assert_eq!(Region::new(b"US").temperature_system(), MeasurementSystem::Us);
    /// ```
    #[inline]
    pub fn temperature_system(&self) -> MeasurementSystem {
        MeasurementSystem::from_data(by_code!(self, data::temperature_system))
    }

    /// The paper size.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Region;
    /// use koine::defaults::PaperSize;
    ///
    /// assert_eq!(Region::WORLD.paper_size(), PaperSize::A4);
    /// assert_eq!(Region::new(b"US").paper_size(), PaperSize::UsLetter);
    /// ```
    #[inline]
    pub fn paper_size(&self) -> PaperSize {
        PaperSize::from_data(by_code!(self, data::paper_size))
    }
}

#[cfg_attr(koine_docsrs, doc(cfg(feature = "defaults")))]
impl Country {
    /// The first day of the week.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Country::GB.first_day_of_week(), Weekday::Monday);
    /// assert_eq!(Country::US.first_day_of_week(), Weekday::Sunday);
    /// ```
    #[inline]
    pub fn first_day_of_week(&self) -> Weekday {
        self.to_region().first_day_of_week()
    }

    /// The minimum number of days of a week in a year for it to count as
    /// that year's first week: 4 gives ISO 8601 week numbers, 1 makes the
    /// week holding January 1st the first.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    ///
    /// assert_eq!(Country::GB.min_days_in_first_week(), 4);
    /// assert_eq!(Country::US.min_days_in_first_week(), 1);
    /// ```
    #[inline]
    pub fn min_days_in_first_week(&self) -> u8 {
        self.to_region().min_days_in_first_week()
    }

    /// The first and last day of the weekend.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::Weekday;
    ///
    /// let saudi_arabia = Country::new(b"SA");
    /// assert_eq!(saudi_arabia.weekend(), (Weekday::Friday, Weekday::Saturday));
    /// ```
    #[inline]
    pub fn weekend(&self) -> (Weekday, Weekday) {
        self.to_region().weekend()
    }

    /// The preferred hour cycle.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::HourCycle;
    ///
    /// assert_eq!(Country::JP.hour_cycle(), HourCycle::H23);
    /// assert_eq!(Country::US.hour_cycle(), HourCycle::H12);
    /// ```
    #[inline]
    pub fn hour_cycle(&self) -> HourCycle {
        self.to_region().hour_cycle()
    }

    /// The measurement system.
    ///
    /// # Examples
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
    pub fn measurement_system(&self) -> MeasurementSystem {
        self.to_region().measurement_system()
    }

    /// The system used for temperatures, which CLDR overrides for some
    /// countries: Liberia and Myanmar use Celsius, Belize and the Bahamas
    /// Fahrenheit.
    ///
    /// # Examples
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
    pub fn temperature_system(&self) -> MeasurementSystem {
        self.to_region().temperature_system()
    }

    /// The paper size.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Country;
    /// use koine::defaults::PaperSize;
    ///
    /// assert_eq!(Country::US.paper_size(), PaperSize::UsLetter);
    /// assert_eq!(Country::new(b"DE").paper_size(), PaperSize::A4);
    /// ```
    #[inline]
    pub fn paper_size(&self) -> PaperSize {
        self.to_region().paper_size()
    }
}

#[cfg(feature = "locale")]
#[cfg_attr(koine_docsrs, doc(cfg(all(feature = "defaults", feature = "locale"))))]
impl Locale {
    /// The first day of the week of the locale's region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Locale::EN_US.first_day_of_week(), Weekday::Sunday);
    ///
    /// let swedish: Locale = "sv-SE".parse()?;
    /// assert_eq!(swedish.first_day_of_week(), Weekday::Monday);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn first_day_of_week(&self) -> Weekday {
        self.region().first_day_of_week()
    }

    /// The minimum days in the first week of the year of the locale's
    /// region, as [`Country::min_days_in_first_week`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// assert_eq!(Locale::EN_US.min_days_in_first_week(), 1);
    ///
    /// let swedish: Locale = "sv-SE".parse()?;
    /// assert_eq!(swedish.min_days_in_first_week(), 4);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn min_days_in_first_week(&self) -> u8 {
        self.region().min_days_in_first_week()
    }

    /// The first and last day of the weekend of the locale's region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::defaults::Weekday;
    ///
    /// assert_eq!(Locale::EN_US.weekend(), (Weekday::Saturday, Weekday::Sunday));
    /// ```
    #[inline]
    pub fn weekend(&self) -> (Weekday, Weekday) {
        self.region().weekend()
    }

    /// The measurement system of the locale's region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// assert_eq!(Locale::EN_US.measurement_system(), MeasurementSystem::Us);
    ///
    /// let swedish: Locale = "sv-SE".parse()?;
    /// assert_eq!(swedish.measurement_system(), MeasurementSystem::Metric);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn measurement_system(&self) -> MeasurementSystem {
        self.region().measurement_system()
    }

    /// The temperature system of the locale's region, as
    /// [`Country::temperature_system`].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::defaults::MeasurementSystem;
    ///
    /// assert_eq!(Locale::EN_US.temperature_system(), MeasurementSystem::Us);
    ///
    /// let swedish: Locale = "sv-SE".parse()?;
    /// assert_eq!(swedish.temperature_system(), MeasurementSystem::Metric);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn temperature_system(&self) -> MeasurementSystem {
        self.region().temperature_system()
    }

    /// The paper size of the locale's region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::defaults::PaperSize;
    ///
    /// assert_eq!(Locale::EN_US.paper_size(), PaperSize::UsLetter);
    ///
    /// let swedish: Locale = "sv-SE".parse()?;
    /// assert_eq!(swedish.paper_size(), PaperSize::A4);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn paper_size(&self) -> PaperSize {
        self.region().paper_size()
    }

    /// The preferred hour cycle: the locale's own where CLDR gives one, else
    /// its region's.
    ///
    /// Without a region it is that of the one CLDR gives as the most likely for
    /// the language and script, to match the time patterns of the language. The
    /// other conventions do not assume a region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Country, Locale};
    /// use koine::defaults::HourCycle;
    ///
    /// let fr_ca: Locale = "fr-CA".parse()?;
    /// let en_ca: Locale = "en-CA".parse()?;
    /// assert_eq!(fr_ca.hour_cycle(), HourCycle::H23);
    /// assert_eq!(en_ca.hour_cycle(), HourCycle::H12);
    ///
    /// let en: Locale = "en".parse()?;
    /// let fr: Locale = "fr".parse()?;
    /// assert_eq!(en.hour_cycle(), HourCycle::H12);
    /// assert_eq!(fr.hour_cycle(), HourCycle::H23);
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn hour_cycle(&self) -> HourCycle {
        let [a, b, c, _] = self.language().to_raw();

        // Zeros, for no script, are no more in the table than an empty code.
        let script = self.script().to_raw();

        match by_code!(self.region(), data::locale_hour_cycle, &[a, b, c], &script) {
            Some(cycle) => HourCycle::from_data(cycle),
            None => self.region().hour_cycle(),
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
        assert_eq!(l("en").hour_cycle(), HourCycle::H12);
        assert_eq!(l("en-Shaw").hour_cycle(), HourCycle::H23);
        assert_eq!(l("zh").hour_cycle(), HourCycle::H23);
        assert_eq!(l("zh-Hant").hour_cycle(), HourCycle::H12);
        assert_eq!(Locale::DEFAULT.hour_cycle(), HourCycle::H23);
        assert_eq!(l("en").first_day_of_week(), Weekday::Monday);
        assert_eq!(l("es-419").hour_cycle(), HourCycle::H12);
        assert_eq!(l("es-ES").hour_cycle(), HourCycle::H23);
        assert_eq!(l("en-001").hour_cycle(), HourCycle::H12);
        assert_eq!(l("en-150").hour_cycle(), HourCycle::H23);
        assert_eq!(l("en-US").first_day_of_week(), Weekday::Sunday);
        assert_eq!(l("en-US").paper_size(), PaperSize::UsLetter);
        assert_eq!(l("en-GB").measurement_system(), MeasurementSystem::Uk);
        assert_eq!(l("en-GB").temperature_system(), MeasurementSystem::Uk);
        assert_eq!(l("en").paper_size(), PaperSize::A4);
    }

    /// Without a region, the hour cycle is that of the language's time patterns,
    /// where it has any but those of `root`.
    #[cfg(feature = "dates")]
    #[test]
    fn hour_cycles_match_the_patterns() {
        use crate::Country;
        use crate::dates::FormatLength::Short;

        let root = Locale::DEFAULT.time_pattern(Short);
        let mut twelve = 0;

        for entry in crate::language::iter() {
            let locale = Locale::new(entry.to_language(), Country::DEFAULT);
            let pattern = locale.time_pattern(Short);

            // Every other part is quoted text, such as the 'hodź' of hsb.
            let mut fields = pattern.split('\'').step_by(2);

            if fields.any(|part| part.contains(['h', 'K'])) {
                assert_eq!(locale.hour_cycle(), HourCycle::H12, "{locale}: {pattern}");
                twelve += 1;
            } else if pattern != root {
                assert_eq!(locale.hour_cycle(), HourCycle::H23, "{locale}: {pattern}");
            }
        }

        assert!(twelve > 50, "{twelve}");
    }
}

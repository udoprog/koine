//! The regional conventions of countries and other regions.
//!
//! The functions take the code of a region, 2 uppercase letters or 3 digits, and
//! give the value of the world for one without a value of its own.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

#[allow(clippy::match_like_matches_macro)]
#[rustfmt::skip]
mod generated;

pub use crate::weekday::Weekday;

/// An hour cycle.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{HourCycle, hour_cycle};
///
/// assert_eq!(hour_cycle(b"US"), HourCycle::H12);
/// assert_eq!(hour_cycle(b"SE"), HourCycle::H23);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HourCycle {
    /// 0 to 11.
    H11,
    /// 1 to 12.
    H12,
    /// 0 to 23.
    H23,
    /// 1 to 24.
    H24,
}

/// A system of measurement.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{MeasurementSystem, measurement_system};
///
/// assert_eq!(measurement_system(b"SE"), MeasurementSystem::Metric);
/// assert_eq!(measurement_system(b"GB"), MeasurementSystem::Uk);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MeasurementSystem {
    /// Metric.
    Metric,
    /// United States.
    Us,
    /// United Kingdom.
    Uk,
}

/// A paper size.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{PaperSize, paper_size};
///
/// assert_eq!(paper_size(b"SE"), PaperSize::A4);
/// assert_eq!(paper_size(b"US"), PaperSize::UsLetter);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PaperSize {
    /// A4.
    A4,
    /// US Letter.
    UsLetter,
}

/// The first day of the week.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{Weekday, first_day};
///
/// assert_eq!(first_day(b"SE"), Weekday::Monday);
/// assert_eq!(first_day(b"US"), Weekday::Sunday);
/// ```
pub fn first_day(region: &[u8]) -> Weekday {
    generated::first_day(region)
}

/// The minimum days of a week in a year for it to be the year's first: 4 in
/// ISO 8601.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::min_days;
///
/// assert_eq!(min_days(b"SE"), 4);
/// assert_eq!(min_days(b"US"), 1);
/// ```
pub fn min_days(region: &[u8]) -> u8 {
    generated::min_days(region)
}

/// The first day of the weekend.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{Weekday, weekend_start};
///
/// assert_eq!(weekend_start(b"SE"), Weekday::Saturday);
/// assert_eq!(weekend_start(b"SA"), Weekday::Friday);
/// ```
pub fn weekend_start(region: &[u8]) -> Weekday {
    generated::weekend_start(region)
}

/// The last day of the weekend.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{Weekday, weekend_end};
///
/// assert_eq!(weekend_end(b"SE"), Weekday::Sunday);
/// assert_eq!(weekend_end(b"SA"), Weekday::Saturday);
/// ```
pub fn weekend_end(region: &[u8]) -> Weekday {
    generated::weekend_end(region)
}

/// The preferred hour cycle.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{HourCycle, hour_cycle};
///
/// assert_eq!(hour_cycle(b"SE"), HourCycle::H23);
/// assert_eq!(hour_cycle(b"419"), HourCycle::H12);
/// ```
pub fn hour_cycle(region: &[u8]) -> HourCycle {
    generated::hour_cycle(region)
}

/// The measurement system.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{MeasurementSystem, measurement_system};
///
/// assert_eq!(measurement_system(b"SE"), MeasurementSystem::Metric);
/// assert_eq!(measurement_system(b"US"), MeasurementSystem::Us);
/// ```
pub fn measurement_system(region: &[u8]) -> MeasurementSystem {
    generated::measurement_system(region)
}

/// The measurement system for temperatures.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{MeasurementSystem, temperature_system};
///
/// assert_eq!(temperature_system(b"LR"), MeasurementSystem::Metric);
/// assert_eq!(temperature_system(b"US"), MeasurementSystem::Us);
/// ```
pub fn temperature_system(region: &[u8]) -> MeasurementSystem {
    generated::temperature_system(region)
}

/// The paper size.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{PaperSize, paper_size};
///
/// assert_eq!(paper_size(b"SE"), PaperSize::A4);
/// assert_eq!(paper_size(b"US"), PaperSize::UsLetter);
/// ```
pub fn paper_size(region: &[u8]) -> PaperSize {
    generated::paper_size(region)
}

/// The preferred hour cycle of an ISO 639-3 language in a region, where it is
/// not that of the region.
///
/// Without a region, which is an empty one, it is that of the region the
/// language is most likely for, in the ISO 15924 script if one is given, where
/// it is not that of the world.
///
/// # Examples
///
/// ```
/// use koine_data::defaults::{HourCycle, hour_cycle, locale_hour_cycle};
///
/// assert_eq!(hour_cycle(b"CA"), HourCycle::H12);
/// assert_eq!(locale_hour_cycle(b"fra", b"", b"CA"), Some(HourCycle::H23));
/// assert_eq!(locale_hour_cycle(b"eng", b"", b"CA"), None);
///
/// // Most likely American, and most likely French.
/// assert_eq!(locale_hour_cycle(b"eng", b"", b""), Some(HourCycle::H12));
/// assert_eq!(locale_hour_cycle(b"fra", b"", b""), None);
/// ```
pub fn locale_hour_cycle(language: &[u8], script: &[u8], region: &[u8]) -> Option<HourCycle> {
    match region {
        [] => generated::likely_hour_cycle(language, script),
        _ => generated::locale_hour_cycle(language, region),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        assert_eq!(first_day(b"MV"), Weekday::Friday);
        assert_eq!(first_day(b"EG"), Weekday::Saturday);
        assert_eq!(min_days(b"DE"), 4);
        assert_eq!(
            (weekend_start(b"IR"), weekend_end(b"IR")),
            (Weekday::Friday, Weekday::Friday)
        );
        assert_eq!(hour_cycle(b"US"), HourCycle::H12);
        assert_eq!(hour_cycle(b"419"), HourCycle::H12);
        assert_eq!(hour_cycle(b"XK"), HourCycle::H23);
        assert_eq!(measurement_system(b"GB"), MeasurementSystem::Uk);
        assert_eq!(temperature_system(b"BS"), MeasurementSystem::Us);
        assert_eq!(measurement_system(b"BS"), MeasurementSystem::Metric);
        assert_eq!(paper_size(b"CA"), PaperSize::UsLetter);
        assert_eq!(locale_hour_cycle(b"eng", b"", b"001"), Some(HourCycle::H12));
    }

    /// What is not a region of its own gets the values of the world.
    #[test]
    fn the_world_is_the_fallback() {
        for region in [b"001".as_slice(), b"ZZ", b"us", b"", b"\0\0", b"USA"] {
            assert_eq!(first_day(region), Weekday::Monday);
            assert_eq!(min_days(region), 1);
            assert_eq!(weekend_start(region), Weekday::Saturday);
            assert_eq!(weekend_end(region), Weekday::Sunday);
            assert_eq!(hour_cycle(region), HourCycle::H23);
            assert_eq!(measurement_system(region), MeasurementSystem::Metric);
            assert_eq!(temperature_system(region), MeasurementSystem::Metric);
            assert_eq!(paper_size(region), PaperSize::A4);
            assert_eq!(locale_hour_cycle(b"fra", b"", region), None);
        }
    }

    #[test]
    fn likely_hour_cycles() {
        let likely = |language: &[u8; 3], script: &[u8]| locale_hour_cycle(language, script, b"");

        for language in [b"eng", b"hin", b"ara", b"kor"] {
            assert_eq!(likely(language, b""), Some(HourCycle::H12));
        }

        for language in [b"swe", b"deu", b"jpn", b"spa", b"zzz"] {
            assert_eq!(likely(language, b""), None);
        }

        assert_eq!(likely(b"eng", b"Latn"), Some(HourCycle::H12));
        // Shavian is most likely British.
        assert_eq!(likely(b"eng", b"Shaw"), Some(HourCycle::H23));
        // It is only for a locale without a region.
        assert_eq!(locale_hour_cycle(b"eng", b"", b"GB"), None);
    }
}

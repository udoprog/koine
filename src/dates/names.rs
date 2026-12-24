#[cfg(feature = "jiff")]
use jiff::civil::Era;

use koine_data::dates as data;

use super::tag;
use crate::Locale;
use crate::weekday::Weekday;

/// Whether a name is used inside a date (`format`, "2 January") or on its own
/// (`stand-alone`, a calendar heading "January"). Some languages inflect the
/// two differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Context {
    /// Inside a date pattern, as the `MMMM`, `EEEE` and `a` fields use.
    Format,
    /// On its own, as the `LLLL` and `cccc` fields use.
    StandAlone,
}

/// How long a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Width {
    /// An abbreviation, such as `Jan` or `Mon`.
    Abbreviated,
    /// The full name, such as `January` or `Monday`.
    Wide,
    /// The shortest form, often a single letter such as `J` or `M`.
    Narrow,
}

/// One half of a 12-hour clock's day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DayPeriod {
    /// Before noon.
    Am,
    /// From noon.
    Pm,
}

impl Context {
    const fn to_data(self) -> data::Context {
        match self {
            Self::Format => data::Context::Format,
            Self::StandAlone => data::Context::StandAlone,
        }
    }
}

impl Width {
    const fn to_data(self) -> data::Width {
        match self {
            Self::Abbreviated => data::Width::Abbreviated,
            Self::Wide => data::Width::Wide,
            Self::Narrow => data::Width::Narrow,
        }
    }
}

impl DayPeriod {
    const fn to_data(self) -> data::DayPeriod {
        match self {
            Self::Am => data::DayPeriod::Am,
            Self::Pm => data::DayPeriod::Pm,
        }
    }
}

/// The name of the flexible day period (the `B` field) which `hour` is in, or
/// where `exact`, and the language has one, that of midnight or noon itself.
#[cfg(feature = "jiff")]
pub(super) fn flexible_day_period(
    locale: &Locale,
    hour: u8,
    exact: bool,
    width: Width,
) -> &'static str {
    data::flexible_day_period(tag(locale), hour, exact, width.to_data()).unwrap_or_default()
}

/// The abbreviated name of `era`.
#[cfg(feature = "jiff")]
pub(super) fn era_name(locale: &Locale, era: Era) -> &'static str {
    let era = match era {
        Era::BCE => data::Era::Bce,
        Era::CE => data::Era::Ce,
    };

    data::era(tag(locale), era)
}

#[cfg_attr(koine_docsrs, doc(cfg(feature = "dates")))]
impl Locale {
    /// The name of `month` (1 to 12) in this locale, or `None` for any other
    /// month.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{Context, Width};
    ///
    /// assert_eq!(Locale::EN_US.month_name(1, Context::Format, Width::Wide), Some("January"));
    /// assert_eq!(Locale::EN_US.month_name(13, Context::Format, Width::Wide), None);
    /// ```
    pub fn month_name(&self, month: u8, context: Context, width: Width) -> Option<&str> {
        data::month(tag(self), month, context.to_data(), width.to_data())
    }

    /// The name of `weekday` in this locale.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{Context, Weekday, Width};
    ///
    /// let de_de: Locale = "de-DE".parse()?;
    /// assert_eq!(de_de.weekday_name(Weekday::Monday, Context::Format, Width::Wide), "Montag");
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    pub fn weekday_name(&self, weekday: Weekday, context: Context, width: Width) -> &str {
        let (context, width) = (context.to_data(), width.to_data());
        data::weekday(tag(self), weekday.to_data(), context, width)
    }

    /// The name of `period` (AM or PM) in this locale.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{Context, DayPeriod, Width};
    ///
    /// assert_eq!(Locale::EN_US.day_period(DayPeriod::Pm, Context::Format, Width::Abbreviated), "PM");
    /// ```
    pub fn day_period(&self, period: DayPeriod, context: Context, width: Width) -> &str {
        let (context, width) = (context.to_data(), width.to_data());
        data::day_period(tag(self), period.to_data(), context, width)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    use Context::*;
    use Width::*;

    fn l(code: &str) -> Locale {
        code.parse().unwrap()
    }

    #[test]
    fn known_values() {
        let en_us = l("en-US");
        assert_eq!(en_us.month_name(1, Format, Wide), Some("January"));
        assert_eq!(en_us.month_name(9, Format, Abbreviated), Some("Sep"));
        assert_eq!(en_us.month_name(12, StandAlone, Narrow), Some("D"));
        assert_eq!(en_us.weekday_name(Weekday::Sunday, Format, Wide), "Sunday");
        assert_eq!(
            en_us.weekday_name(Weekday::Thursday, StandAlone, Abbreviated),
            "Thu"
        );
        assert_eq!(en_us.day_period(DayPeriod::Am, Format, Abbreviated), "AM");
        assert_eq!(en_us.day_period(DayPeriod::Pm, Format, Narrow), "p");
        assert_eq!(en_us.month_name(0, Format, Wide), None);
        assert_eq!(en_us.month_name(13, Format, Wide), None);

        let de_de = l("de-DE");
        assert_eq!(de_de.month_name(3, Format, Wide), Some("März"));
        assert_eq!(de_de.month_name(3, Format, Abbreviated), Some("März"));
        assert_eq!(de_de.month_name(3, StandAlone, Abbreviated), Some("Mär"));
        assert_eq!(
            de_de.weekday_name(Weekday::Monday, Format, Abbreviated),
            "Mo."
        );
        assert_eq!(
            de_de.weekday_name(Weekday::Monday, StandAlone, Abbreviated),
            "Mo"
        );

        let fr_fr = l("fr-FR");
        assert_eq!(fr_fr.month_name(2, Format, Wide), Some("février"));
        assert_eq!(fr_fr.month_name(7, Format, Abbreviated), Some("juil."));
        assert_eq!(
            fr_fr.weekday_name(Weekday::Wednesday, Format, Wide),
            "mercredi"
        );

        let ja_jp = l("ja-JP");
        assert_eq!(ja_jp.month_name(4, Format, Wide), Some("4月"));
        assert_eq!(ja_jp.weekday_name(Weekday::Sunday, Format, Wide), "日曜日");
        assert_eq!(ja_jp.day_period(DayPeriod::Am, Format, Wide), "午前");
        assert_eq!(ja_jp.day_period(DayPeriod::Pm, StandAlone, Narrow), "午後");

        // Genitive month names in format context, nominative stand-alone.
        let ru = l("ru-RU");
        assert_eq!(ru.month_name(1, Format, Wide), Some("января"));
        assert_eq!(ru.month_name(1, StandAlone, Wide), Some("январь"));

        // en_AU goes through en_001.
        assert_eq!(
            l("en-AU").day_period(DayPeriod::Am, Format, Abbreviated),
            "am"
        );
    }

    #[test]
    fn scripts() {
        let january = |code: &str| l(code).month_name(1, Format, Wide).unwrap().to_string();

        assert_eq!(january("sr-RS"), "јануар");
        assert_eq!(january("sr-Cyrl-RS"), "јануар");
        assert_eq!(january("sr-Latn-RS"), "januar");
        assert_eq!(january("sr-Latn"), "januar");

        // Uzbek in Afghanistan implies Arabic, unless given a script.
        assert_eq!(january("uz-AF"), january("uz-Arab"));
        assert_eq!(january("uz-Latn-AF"), january("uz-UZ"));
        assert_ne!(january("uz-AF"), january("uz-UZ"));

        // Mongolian in China implies Mongolian script, not given Cyrillic.
        assert_eq!(january("mn-Cyrl-CN"), january("mn-MN"));
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn flexible_day_periods() {
        let name =
            |code: &str, hour, exact, width| flexible_day_period(&l(code), hour, exact, width);

        // The first hour of each of the rules of zh and yue.
        let periods = [
            (0, "凌晨"),
            (5, "清晨"),
            (8, "上午"),
            (12, "中午"),
            (13, "下午"),
            (19, "晚上"),
            (24, ""),
        ];

        for pair in periods.windows(2) {
            for hour in pair[0].0..pair[1].0 {
                for code in ["zh-TW", "zh-Hant", "yue-HK", "yue-MO"] {
                    let found = name(code, hour, false, Abbreviated);
                    assert_eq!(found, pair[0].1, "{code} {hour}");
                }
            }
        }

        // It has a word for midnight, but none for noon.
        assert_eq!(name("zh-TW", 0, true, Abbreviated), "午夜");
        assert_eq!(name("zh-TW", 12, true, Abbreviated), "中午");
        assert_eq!(name("zh-TW", 13, true, Abbreviated), "下午");

        // The names of zh_Hant_HK, and widths which differ.
        assert_eq!(name("zh-HK", 5, false, Abbreviated), "早上");
        assert_eq!(name("zh-CN", 5, false, Abbreviated), "早上");
        assert_eq!(name("zh-CN", 5, false, Wide), "清晨");

        assert_eq!(name("en-US", 12, true, Wide), "noon");
        assert_eq!(name("en-US", 12, true, Narrow), "n");
        assert_eq!(name("en-US", 12, false, Wide), "in the afternoon");
        assert_eq!(name("en-US", 21, false, Wide), "at night");

        // A period which goes on past midnight.
        assert_eq!(
            name("ja-JP", 23, false, Wide),
            name("ja-JP", 3, false, Wide)
        );

        // Languages without rules, and root, use AM and PM.
        for (hour, period) in [(0, DayPeriod::Am), (12, DayPeriod::Pm)] {
            for code in ["eo", "default"] {
                let locale = l(code);
                let expected = locale.day_period(period, Format, Abbreviated);
                assert_eq!(name(code, hour, true, Abbreviated), expected, "{code}");
                assert_eq!(name(code, hour, false, Abbreviated), expected, "{code}");
            }
        }
    }

    #[test]
    fn root_is_the_fallback() {
        let root = Locale::DEFAULT;
        assert_eq!(root.month_name(1, Format, Wide), Some("M01"));
        assert_eq!(root.month_name(1, StandAlone, Narrow), Some("1"));
        assert_eq!(
            root.weekday_name(Weekday::Sunday, StandAlone, Abbreviated),
            "Sun"
        );
        assert_eq!(root.day_period(DayPeriod::Pm, StandAlone, Wide), "PM");
    }
}

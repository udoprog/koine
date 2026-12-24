//! Names and patterns outlive the value they are read from.

#[cfg(feature = "language")]
#[test]
fn language() {
    use koine::language::{self, Language};

    fn name(language: Language) -> Option<&'static str> {
        language.name()
    }

    fn comment(id: &str) -> Option<&'static str> {
        language::by_id(id)?.comment()
    }

    assert_eq!(name(Language::ENG), Some("English"));
    assert_eq!(comment("eng"), None);
    assert!(language::iter().map(|e| e.name()).any(|n| n == "Swedish"));
}

#[cfg(feature = "country")]
#[test]
fn country_and_region() {
    use koine::{Country, Region, country, region};

    fn name(country: Country) -> Option<&'static str> {
        country.name()
    }

    fn region_name(region: Region) -> Option<&'static str> {
        region.name()
    }

    assert_eq!(name(Country::JP), Some("Japan"));
    assert_eq!(region_name(Region::LATIN_AMERICA), Some("Latin America"));
    assert!(country::iter().map(|e| e.name()).any(|n| n == "Sweden"));
    assert!(region::iter().map(|e| e.name()).any(|n| n == "Europe"));
}

#[cfg(feature = "script")]
#[test]
fn script() {
    use koine::script::{self, Script};

    fn name(script: Script) -> Option<&'static str> {
        script.name()
    }

    fn qualifier(code: &str) -> Option<&'static str> {
        Some(script::by_code(code)?.qualifier())
    }

    assert_eq!(name(Script::LATN), Some("Latin"));
    assert_eq!(qualifier("Hant"), Some("Traditional"));
    assert!(script::iter().map(|e| e.name()).any(|n| n == "Cyrillic"));
}

#[cfg(feature = "dates")]
#[test]
fn dates() {
    use koine::Locale;
    use koine::dates::{Context, DayPeriod, FormatLength, Weekday, Width};

    fn texts(locale: Locale) -> [&'static str; 5] {
        let (context, width) = (Context::Format, Width::Wide);

        [
            locale.month_name(1, context, width).unwrap_or_default(),
            locale.weekday_name(Weekday::Monday, context, width),
            locale.day_period(DayPeriod::Am, context, width),
            locale.date_pattern(FormatLength::Short),
            locale.time_pattern(FormatLength::Short),
        ]
    }

    let [month, weekday, period, date, time] = texts(Locale::EN_US);
    assert_eq!([month, weekday, period], ["January", "Monday", "AM"]);
    assert_eq!(date, "M/d/yy");
    assert!(time.starts_with("h:mm"));
}

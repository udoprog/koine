use alloc::string::String;
use core::fmt::Write;
use core::iter;

use jiff::civil::{Date, DateTime, Time};

use super::names::{era_name, flexible_day_period};
use super::pattern::{Error, ErrorKind, Needs, Pattern, Token};
use super::{Context, DayPeriod, Weekday, Width};
use crate::Locale;

#[cfg_attr(koine_docsrs, doc(cfg(feature = "jiff")))]
impl Pattern<'_> {
    /// Convert the pattern to a [`jiff::fmt::strtime`] format.
    ///
    /// Only numeric fields can be converted, since names and day periods
    /// depend on the language: `y`, `yy`, `yyyy`, `M`, `MM`, `L`, `LL`, `d`,
    /// `dd`, `H`, `HH`, `h`, `hh`, `m`, `mm`, `s` and `ss`. Any other field is
    /// an error naming it. To format names and day periods, use
    /// [`format_date`][Self::format_date] and its siblings.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::dates::Pattern;
    ///
    /// assert_eq!(Pattern::new("dd.MM.yy").to_strtime()?, "%d.%m.%y");
    /// assert_eq!(Pattern::new("M/d, 'at' H").to_strtime()?, "%-m/%-d, at %-H");
    /// assert_eq!(Pattern::new("d 'of' 100%").to_strtime()?, "%-d of 100%%");
    ///
    /// let error = Pattern::new("MMMM d").to_strtime().unwrap_err();
    /// assert_eq!(error.to_string(), "unsupported pattern field `MMMM`");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn to_strtime(&self) -> Result<String, Error> {
        let mut out = String::new();

        for token in self.tokens() {
            match token {
                Token::Literal(text) => {
                    for c in text.chars() {
                        if c == '%' {
                            out.push('%');
                        }

                        out.push(c);
                    }
                }
                Token::Field { letter, count } => {
                    let directive = match (letter, count) {
                        ('y', 1) => "%-Y",
                        ('y', 2) => "%y",
                        ('y', 4) => "%Y",
                        ('M' | 'L', 1) => "%-m",
                        ('M' | 'L', 2) => "%m",
                        ('d', 1) => "%-d",
                        ('d', 2) => "%d",
                        ('H', 1) => "%-H",
                        ('H', 2) => "%H",
                        ('h', 1) => "%-I",
                        ('h', 2) => "%I",
                        ('m', 1) => "%-M",
                        ('m', 2) => "%M",
                        ('s', 1) => "%-S",
                        ('s', 2) => "%S",
                        _ => return Err(unsupported(letter, count)),
                    };

                    out.push_str(directive);
                }
            }
        }

        Ok(out)
    }

    /// Format a date with the pattern, which must only have date fields,
    /// taking month and weekday names from `locale`.
    ///
    /// Besides the numeric fields of [`to_strtime`][Self::to_strtime], this
    /// supports any `y` length, month names (`MMM` to `MMMMM`, stand-alone
    /// `LLL` to `LLLLL`) and weekday names (`E` to `EEEEE`, stand-alone
    /// `ccc` to `ccccc`) and abbreviated eras (`G` to `GGG`), which make the
    /// years those of the era. Any other field is an error naming it, among
    /// them the wide and narrow eras (`GGGG` and `GGGGG`), quarters and weeks.
    ///
    /// The date patterns of every locale only have supported fields. Numbers
    /// are written in Latin digits, also in the locales where CLDR's default is
    /// others, such as `fa`, `mr`, `my`, `ne` and `ar-EG`.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{FormatLength, Pattern};
    ///
    /// let date = jiff::civil::date(2024, 7, 5);
    /// let format = |code: &str, length| {
    ///     let locale: Locale = code.parse().unwrap();
    ///     Pattern::new(locale.date_pattern(length)).format_date(&locale, date)
    /// };
    ///
    /// assert_eq!(format("en-US", FormatLength::Short)?, "7/5/24");
    /// assert_eq!(format("en-US", FormatLength::Full)?, "Friday, July 5, 2024");
    /// assert_eq!(format("de-DE", FormatLength::Long)?, "5. Juli 2024");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_date(&self, locale: &Locale, date: Date) -> Result<String, Error> {
        self.format(locale, Some(date), None)
    }

    /// Format a time with the pattern, which must only have time fields,
    /// taking the names of day periods from `locale`: AM and PM (`a` to
    /// `aaaaa`), and the flexible ones such as "in the morning" (`B` to
    /// `BBBBB`).
    ///
    /// Midnight and noon have a flexible period of their own in some
    /// languages, used where the fields of the pattern show exactly that time.
    /// A language without flexible periods uses AM and PM for them.
    ///
    /// Any other field is an error naming it, among them the zones (`z`) in the
    /// [`Full`][super::FormatLength::Full] and
    /// [`Long`][super::FormatLength::Long] time patterns of every locale, as a
    /// time has none. The shorter ones only have supported fields. Numbers are
    /// written in Latin digits, as by [`format_date`][Self::format_date].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{FormatLength, Pattern};
    ///
    /// let time = jiff::civil::time(15, 5, 0, 0);
    /// let pattern = Pattern::new(Locale::EN_US.time_pattern(FormatLength::Short));
    ///
    /// assert_eq!(pattern.format_time(&Locale::EN_US, time)?, "3:05\u{202f}PM");
    ///
    /// let zh_tw: Locale = "zh-TW".parse().unwrap();
    /// let pattern = Pattern::new(zh_tw.time_pattern(FormatLength::Short));
    ///
    /// assert_eq!(pattern.as_str(), "Bh:mm");
    /// assert_eq!(pattern.format_time(&zh_tw, time)?, "下午3:05");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_time(&self, locale: &Locale, time: Time) -> Result<String, Error> {
        self.format(locale, None, Some(time))
    }

    /// Format a date and time with the pattern, which may have the fields of
    /// both [`format_date`][Self::format_date] and
    /// [`format_time`][Self::format_time].
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::Pattern;
    ///
    /// let datetime = jiff::civil::date(2024, 7, 5).at(17, 30, 0, 0);
    /// let pattern = Pattern::new("EEE d/M/y, h:mm a");
    ///
    /// assert_eq!(pattern.format_datetime(&Locale::EN_US, datetime)?, "Fri 5/7/2024, 5:30 PM");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_datetime(&self, locale: &Locale, datetime: DateTime) -> Result<String, Error> {
        self.format(locale, Some(datetime.date()), Some(datetime.time()))
    }

    fn format(
        &self,
        locale: &Locale,
        date: Option<Date>,
        time: Option<Time>,
    ) -> Result<String, Error> {
        let mut out = String::new();

        for token in self.tokens() {
            let (letter, count) = match token {
                Token::Literal(text) => {
                    out.push_str(text);
                    continue;
                }
                Token::Field { letter, count } => (letter, count),
            };

            let missing = |needs| Error {
                kind: ErrorKind::Missing {
                    letter,
                    count,
                    needs,
                },
            };
            let date = || date.ok_or_else(|| missing(Needs::Date));
            let time = || time.ok_or_else(|| missing(Needs::Time));

            let (context, width) = match (letter, count) {
                ('y', _) => {
                    let date = date()?;

                    let year = if self.has('G') {
                        date.era_year().0
                    } else {
                        date.year()
                    };

                    let year = if count == 2 {
                        year.rem_euclid(100)
                    } else {
                        year
                    };

                    pad(&mut out, year, count);
                    continue;
                }
                ('G', 1..=3) => {
                    let (_, era) = date()?.era_year();
                    out.push_str(era_name(locale, era));
                    continue;
                }
                ('M' | 'L' | 'd' | 'H' | 'h' | 'm' | 's', 1 | 2) => {
                    let value = match letter {
                        'M' | 'L' => date()?.month(),
                        'd' => date()?.day(),
                        'H' => time()?.hour(),
                        'h' => match time()?.hour() % 12 {
                            0 => 12,
                            hour => hour,
                        },
                        'm' => time()?.minute(),
                        _ => time()?.second(),
                    };

                    pad(&mut out, value, count);
                    continue;
                }
                ('M' | 'E' | 'a' | 'B', _) => (Context::Format, count),
                ('L' | 'c', 3..) => (Context::StandAlone, count),
                _ => return Err(unsupported(letter, count)),
            };

            let width = match width {
                1..=3 => Width::Abbreviated,
                4 => Width::Wide,
                5 => Width::Narrow,
                _ => return Err(unsupported(letter, count)),
            };

            let name = match letter {
                'M' | 'L' => {
                    let month = date()?.month().unsigned_abs();
                    locale.month_name(month, context, width).unwrap_or_default()
                }
                'E' | 'c' => locale.weekday_name(weekday(date()?), context, width),
                'B' => {
                    let time = time()?;
                    let exact = (time.minute() == 0 || !self.has('m'))
                        && (time.second() == 0 || !self.has('s'));
                    let hour = time.hour().unsigned_abs();
                    flexible_day_period(locale, hour, exact, width)
                }
                _ => {
                    let period = if time()?.hour() < 12 {
                        DayPeriod::Am
                    } else {
                        DayPeriod::Pm
                    };

                    locale.day_period(period, context, width)
                }
            };

            out.push_str(name);
        }

        Ok(out)
    }

    fn has(&self, field: char) -> bool {
        self.tokens()
            .any(|token| matches!(token, Token::Field { letter, .. } if letter == field))
    }
}

fn unsupported(letter: char, count: usize) -> Error {
    Error {
        kind: ErrorKind::Unsupported { letter, count },
    }
}

/// Append `value` padded with zeros to `width` characters, its sign included.
fn pad(out: &mut String, value: impl Into<i32>, width: usize) {
    // The most digits an `i32` has.
    const DIGITS: usize = 10;

    let value = value.into();

    let width = if value < 0 {
        out.push('-');
        width.saturating_sub(1)
    } else {
        width
    };

    // `write!` panics on a runtime width above `u16::MAX`, so zeros beyond what
    // the digits can fill are pushed by hand.
    out.extend(iter::repeat_n('0', width.saturating_sub(DIGITS)));
    // Writing to a string never fails.
    _ = write!(
        out,
        "{:0width$}",
        value.unsigned_abs(),
        width = width.min(DIGITS)
    );
}

fn weekday(date: Date) -> Weekday {
    match date.weekday() {
        jiff::civil::Weekday::Monday => Weekday::Monday,
        jiff::civil::Weekday::Tuesday => Weekday::Tuesday,
        jiff::civil::Weekday::Wednesday => Weekday::Wednesday,
        jiff::civil::Weekday::Thursday => Weekday::Thursday,
        jiff::civil::Weekday::Friday => Weekday::Friday,
        jiff::civil::Weekday::Saturday => Weekday::Saturday,
        jiff::civil::Weekday::Sunday => Weekday::Sunday,
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::ToString;
    use alloc::vec::Vec;

    use jiff::civil::{date, time};

    use super::*;
    use crate::dates::FormatLength::{self, *};

    fn l(code: &str) -> Locale {
        code.parse().unwrap()
    }

    fn format_date(code: &str, length: FormatLength, d: Date) -> Result<String, Error> {
        let locale = l(code);
        Pattern::new(locale.date_pattern(length)).format_date(&locale, d)
    }

    fn format_time(code: &str, length: FormatLength, t: Time) -> Result<String, Error> {
        let locale = l(code);
        Pattern::new(locale.time_pattern(length)).format_time(&locale, t)
    }

    #[test]
    fn short_formats() {
        let d = date(2024, 7, 5);
        let t = time(9, 5, 7, 0);

        assert_eq!(format_date("en-US", Short, d).unwrap(), "7/5/24");
        assert_eq!(format_date("de-DE", Short, d).unwrap(), "05.07.24");
        assert_eq!(format_time("de-DE", Short, t).unwrap(), "09:05");
        assert_eq!(format_time("de-DE", Medium, t).unwrap(), "09:05:07");
        assert_eq!(
            Pattern::new("y-MM-dd HH:mm")
                .format_datetime(&Locale::DEFAULT, d.at(17, 3, 0, 0))
                .unwrap(),
            "2024-07-05 17:03"
        );
    }

    #[test]
    fn twelve_hour_clock() {
        let en_us = Locale::EN_US;
        let at = |pattern: &str, h| Pattern::new(pattern).format_time(&en_us, time(h, 5, 0, 0));

        assert_eq!(at("h:mm", 15).unwrap(), "3:05");
        assert_eq!(at("hh.mm", 15).unwrap(), "03.05");
        assert_eq!(at("h:mm a", 0).unwrap(), "12:05 AM");
        assert_eq!(at("h:mm a", 12).unwrap(), "12:05 PM");
        assert_eq!(at("h aaaaa", 23).unwrap(), "11 p");

        assert_eq!(
            format_time("en-US", Short, time(15, 5, 0, 0)).unwrap(),
            "3:05\u{202f}PM"
        );
        assert_eq!(
            format_time("en-US", Short, time(9, 5, 0, 0)).unwrap(),
            "9:05\u{202f}AM"
        );
        assert_eq!(
            Pattern::new("ah:mm")
                .format_time(&l("ja-JP"), time(15, 5, 0, 0))
                .unwrap(),
            "午後3:05"
        );
    }

    #[test]
    fn flexible_day_periods() {
        let at = |code: &str, h, m, s| format_time(code, Short, time(h, m, s, 0)).unwrap();

        assert_eq!(at("zh-TW", 9, 5, 0), "上午9:05");
        assert_eq!(at("zh-TW", 12, 0, 0), "中午12:00");
        assert_eq!(at("zh-TW", 15, 5, 0), "下午3:05");
        assert_eq!(at("yue-HK", 5, 0, 0), "清晨5:00");
        assert_eq!(at("yue-MO", 23, 59, 59), "晚上11:59");

        // Midnight is the time shown, whatever is left out of it.
        assert_eq!(at("zh-TW", 0, 0, 0), "午夜12:00");
        assert_eq!(at("zh-TW", 0, 0, 30), "午夜12:00");
        assert_eq!(at("zh-TW", 0, 1, 0), "凌晨12:01");
        assert_eq!(
            format_time("zh-TW", Medium, time(0, 0, 30, 0)).unwrap(),
            "凌晨12:00:30"
        );

        let en_us = |pattern: &str, h, m| {
            Pattern::new(pattern)
                .format_time(&Locale::EN_US, time(h, m, 0, 0))
                .unwrap()
        };

        assert_eq!(en_us("h:mm B", 21, 0), "9:00 at night");
        assert_eq!(en_us("h:mm B", 12, 0), "12:00 noon");
        assert_eq!(en_us("h:mm B", 12, 30), "12:30 in the afternoon");
        assert_eq!(en_us("h B", 12, 30), "12 noon");
        assert_eq!(en_us("h:mm BBBBB", 12, 0), "12:00 n");
        assert_eq!(en_us("h:mm BBBB", 18, 0), "6:00 in the evening");

        let error = Pattern::new("B")
            .format_date(&Locale::EN_US, date(2024, 7, 5))
            .unwrap_err();
        assert_eq!(error.to_string(), "pattern field `B` needs a time");
    }

    #[test]
    fn long_and_full_dates() {
        let d = date(2024, 7, 5);

        assert_eq!(format_date("en-US", Long, d).unwrap(), "July 5, 2024");
        assert_eq!(
            format_date("en-US", Full, d).unwrap(),
            "Friday, July 5, 2024"
        );
        assert_eq!(format_date("de-DE", Long, d).unwrap(), "5. Juli 2024");
        assert_eq!(
            format_date("de-DE", Full, d).unwrap(),
            "Freitag, 5. Juli 2024"
        );
        assert_eq!(format_date("fr-FR", Long, d).unwrap(), "5 juillet 2024");
        assert_eq!(
            format_date("fr-FR", Full, d).unwrap(),
            "vendredi 5 juillet 2024"
        );
        assert_eq!(format_date("ja-JP", Long, d).unwrap(), "2024年7月5日");
        assert_eq!(format_date("ja-JP", Full, d).unwrap(), "2024年7月5日金曜日");
    }

    #[test]
    fn name_widths_and_contexts() {
        let d = date(2024, 3, 4);
        let de_de = l("de-DE");
        let format = |pattern: &str| Pattern::new(pattern).format_date(&de_de, d).unwrap();

        assert_eq!(format("MMM|LLL"), "März|Mär");
        assert_eq!(format("MMMM|LLLL|MMMMM"), "März|März|M");
        assert_eq!(format("E|EE|EEE|ccc"), "Mo.|Mo.|Mo.|Mo");
        assert_eq!(format("EEEE|cccc|EEEEE|ccccc"), "Montag|Montag|M|M");

        let ru = l("ru-RU");
        let format = |pattern: &str| Pattern::new(pattern).format_date(&ru, d).unwrap();
        assert_eq!(format("d MMMM"), "4 марта");
        assert_eq!(format("LLLL"), "март");
    }

    #[test]
    fn years() {
        let format = |pattern: &str, year| {
            Pattern::new(pattern)
                .format_date(&Locale::DEFAULT, date(year, 1, 1))
                .unwrap()
        };

        assert_eq!(
            format("y|yy|yyy|yyyy|yyyyy", 2024),
            "2024|24|2024|2024|02024"
        );
        assert_eq!(format("y|yy|yyyy", 7), "7|07|0007");
        assert_eq!(format("y|yy|yyyy|yyyyy", -7), "-7|93|-007|-0007");
    }

    #[test]
    fn eras() {
        let d = date(2024, 7, 5);

        // A gregorian pattern, so the year is not of the Buddhist era.
        assert_eq!(
            format_date("th-TH", Full, d).unwrap(),
            "วันศุกร์ที่ 5 กรกฎาคม ค.ศ. 2024"
        );
        assert_eq!(format_date("la-VA", Short, d).unwrap(), "5 7 2024 p.C.n.");

        let format = |pattern: &str, year| {
            Pattern::new(pattern)
                .format_date(&Locale::EN_US, date(year, 1, 1))
                .unwrap()
        };

        assert_eq!(format("y G|GG|GGG", 1), "1 AD|AD|AD");
        assert_eq!(format("y G", 0), "1 BC");
        assert_eq!(format("G yyyy", -43), "BC 0044");
        assert_eq!(format("yy G", -143), "44 BC");
        assert_eq!(format("y 'G'", -43), "-43 G");
    }

    #[test]
    fn long_year_fields() {
        let format = |count: usize, year| {
            Pattern::new(&"y".repeat(count))
                .format_date(&Locale::DEFAULT, date(year, 1, 1))
                .unwrap()
        };

        for count in [10, 11, 12, 65535, 65536] {
            assert_eq!(format(count, 2024), "0".repeat(count - 4) + "2024");
            assert_eq!(
                format(count, -7),
                "-".to_string() + &"0".repeat(count - 2) + "7"
            );
        }
    }

    #[test]
    fn unsupported_fields_are_errors() {
        let d = date(2024, 7, 5);
        let en_us = Locale::EN_US;
        let error = |pattern: &str| {
            Pattern::new(pattern)
                .format_datetime(&en_us, d.at(9, 0, 0, 0))
                .unwrap_err()
                .to_string()
        };

        assert_eq!(error("GGGG y"), "unsupported pattern field `GGGG`");
        assert_eq!(error("HH:mm zzzz"), "unsupported pattern field `zzzz`");
        assert_eq!(error("h BBBBBB"), "unsupported pattern field `BBBBBB`");
        assert_eq!(error("h b"), "unsupported pattern field `b`");
        assert_eq!(error("EEEEEE"), "unsupported pattern field `EEEEEE`");
        assert_eq!(error("MMMMMM"), "unsupported pattern field `MMMMMM`");
        assert_eq!(error("c"), "unsupported pattern field `c`");
        assert_eq!(error("aaaaaa"), "unsupported pattern field `aaaaaa`");
        assert_eq!(error("ddd"), "unsupported pattern field `ddd`");

        assert_eq!(
            format_time("de-DE", Full, time(9, 0, 0, 0))
                .unwrap_err()
                .to_string(),
            "unsupported pattern field `zzzz`"
        );
    }

    /// The listed locales, and those of the pattern table: languages without
    /// a country, and locales with a script.
    fn locales() -> impl Iterator<Item = Locale> {
        let listed = crate::locale::iter().map(|entry| entry.to_locale());

        let table = koine_data::dates::tags().map(|tag| {
            let mut code = str::from_utf8(&tag.language()).unwrap().to_string();

            for part in [tag.script().as_slice(), tag.region().as_slice()] {
                if part[0] != 0 {
                    code.push('-');
                    code.push_str(str::from_utf8(part).unwrap().trim_end_matches('\0'));
                }
            }

            l(&code)
        });

        listed.chain(table).chain([Locale::DEFAULT])
    }

    /// Zones are the only fields of the locales' own patterns which are an
    /// error, and they are only in the full and long times.
    #[test]
    fn every_locale_formats_its_own_patterns() {
        let mut failed = Vec::new();

        for locale in locales() {
            for length in [Full, Long, Medium, Short] {
                let pattern = locale.date_pattern(length);

                for d in [date(2024, 7, 5), date(0, 1, 31)] {
                    if let Err(error) = Pattern::new(pattern).format_date(&locale, d) {
                        failed.push(format!("{locale} {length:?} date `{pattern}`: {error}"));
                        break;
                    }
                }

                let pattern = locale.time_pattern(length);
                let zoned = matches!(length, Full | Long);

                let fields = Pattern::new(pattern)
                    .tokens()
                    .filter_map(|token| match token {
                        Token::Field { letter: 'z', .. } if zoned => None,
                        Token::Field { letter, count } => Some(letter.to_string().repeat(count)),
                        Token::Literal(_) => None,
                    })
                    .collect::<Vec<_>>()
                    .join(" ");

                for hour in 0..24 {
                    let t = time(hour, 0, 0, 0);

                    if let Err(error) = Pattern::new(&fields).format_time(&locale, t) {
                        failed.push(format!("{locale} {length:?} time `{pattern}`: {error}"));
                        break;
                    }
                }
            }
        }

        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }

    #[test]
    fn names_are_errors_in_strtime() {
        let en_us = Locale::EN_US;

        let error = Pattern::new(en_us.date_pattern(Long))
            .to_strtime()
            .unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `MMMM`");

        let error = Pattern::new(en_us.date_pattern(Full))
            .to_strtime()
            .unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `EEEE`");

        let error = Pattern::new(en_us.time_pattern(Short))
            .to_strtime()
            .unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `a`");

        assert!(Pattern::new("Bh:mm").to_strtime().is_err());
        assert!(Pattern::new("MMM").to_strtime().is_err());
        assert!(Pattern::new("yyy").to_strtime().is_err());
        assert!(Pattern::new("zzzz").to_strtime().is_err());
    }

    #[test]
    fn literals() {
        let d = date(2024, 7, 5);
        let format = |pattern: &str| {
            Pattern::new(pattern)
                .format_date(&Locale::EN_US, d)
                .unwrap()
        };

        assert_eq!(
            Pattern::new("d 'de' MMMM")
                .to_strtime()
                .unwrap_err()
                .to_string(),
            "unsupported pattern field `MMMM`"
        );
        assert_eq!(
            Pattern::new("d 'de' MMMM")
                .format_date(&l("es-ES"), d)
                .unwrap(),
            "5 de julio"
        );
        assert_eq!(format("'d' d 'o''clock' '%'"), "d 5 o'clock %");
        assert_eq!(format("d''M"), "5'7");
        assert_eq!(format("d.M.'y"), "5.7.y");
    }

    #[test]
    fn missing_fields_are_errors() {
        let en_us = Locale::EN_US;

        let error = Pattern::new("HH:mm")
            .format_date(&en_us, date(2024, 7, 5))
            .unwrap_err();
        assert_eq!(error.to_string(), "pattern field `HH` needs a time");

        let error = Pattern::new("h:mm a, EEEE")
            .format_time(&en_us, time(9, 0, 0, 0))
            .unwrap_err();
        assert_eq!(error.to_string(), "pattern field `EEEE` needs a date");
    }
}

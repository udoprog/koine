use alloc::string::String;

use jiff::civil::{Date, DateTime, Time};
use jiff::fmt::strtime::{self, BrokenDownTime};

use super::pattern::{Error, ErrorKind, Pattern, Token};

#[cfg_attr(koine_docsrs, doc(cfg(feature = "jiff")))]
impl Pattern<'_> {
    /// Convert the pattern to a [`jiff::fmt::strtime`] format.
    ///
    /// Only numeric fields can be converted, since names and day periods
    /// depend on the language: `y`, `yy`, `yyyy`, `M`, `MM`, `d`, `dd`, `H`,
    /// `HH`, `h`, `hh`, `m`, `mm`, `s` and `ss`. Any other field is an error
    /// naming it.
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
                        _ => {
                            return Err(Error {
                                kind: ErrorKind::Unsupported { letter, count },
                            });
                        }
                    };

                    out.push_str(directive);
                }
            }
        }

        Ok(out)
    }

    /// Format a date with the pattern, which must only have date fields.
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{FormatLength, Pattern};
    ///
    /// let date = jiff::civil::date(2024, 7, 5);
    /// let pattern = |code: &str| {
    ///     Pattern::new(code.parse::<Locale>().unwrap().date_pattern(FormatLength::Short))
    /// };
    ///
    /// assert_eq!(pattern("en-US").format_date(date)?, "7/5/24");
    /// assert_eq!(pattern("de-DE").format_date(date)?, "05.07.24");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_date(&self, date: Date) -> Result<String, Error> {
        self.format(date)
    }

    /// Format a time with the pattern, which must only have time fields.
    ///
    /// ```
    /// use koine::Locale;
    /// use koine::dates::{FormatLength, Pattern};
    ///
    /// let time = jiff::civil::time(9, 5, 0, 0);
    /// let de_de: Locale = "de-DE".parse().unwrap();
    /// let pattern = Pattern::new(de_de.time_pattern(FormatLength::Short));
    ///
    /// assert_eq!(pattern.format_time(time)?, "09:05");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_time(&self, time: Time) -> Result<String, Error> {
        self.format(time)
    }

    /// Format a date and time with the pattern.
    ///
    /// ```
    /// use koine::dates::Pattern;
    ///
    /// let datetime = jiff::civil::date(2024, 7, 5).at(17, 30, 0, 0);
    ///
    /// assert_eq!(Pattern::new("d/M/y, HH:mm").format_datetime(datetime)?, "5/7/2024, 17:30");
    /// # Ok::<_, koine::dates::Error>(())
    /// ```
    pub fn format_datetime(&self, datetime: DateTime) -> Result<String, Error> {
        self.format(datetime)
    }

    fn format(&self, value: impl Into<BrokenDownTime>) -> Result<String, Error> {
        let format = self.to_strtime()?;

        strtime::format(format, value).map_err(|error| Error {
            kind: ErrorKind::Jiff(error),
        })
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use jiff::civil::{date, time};

    use super::*;
    use crate::Locale;
    use crate::dates::FormatLength::*;

    fn pattern(code: &str, date: bool, length: crate::dates::FormatLength) -> Pattern<'static> {
        let locale: Locale = code.parse().unwrap();

        Pattern::new(if date {
            locale.date_pattern(length)
        } else {
            locale.time_pattern(length)
        })
    }

    #[test]
    fn short_formats() {
        let d = date(2024, 7, 5);
        let t = time(9, 5, 7, 0);

        assert_eq!(
            pattern("en-US", true, Short).format_date(d).unwrap(),
            "7/5/24"
        );
        assert_eq!(
            pattern("de-DE", true, Short).format_date(d).unwrap(),
            "05.07.24"
        );
        assert_eq!(
            pattern("de-DE", false, Short).format_time(t).unwrap(),
            "09:05"
        );
        assert_eq!(
            pattern("de-DE", false, Medium).format_time(t).unwrap(),
            "09:05:07"
        );
        assert_eq!(
            Pattern::new("y-MM-dd HH:mm")
                .format_datetime(d.at(17, 3, 0, 0))
                .unwrap(),
            "2024-07-05 17:03"
        );
    }

    #[test]
    fn twelve_hour_clock() {
        let t = time(15, 5, 0, 0);
        assert_eq!(Pattern::new("h:mm").format_time(t).unwrap(), "3:05");
        assert_eq!(Pattern::new("hh.mm").format_time(t).unwrap(), "03.05");

        // en-US has a day period, which is language dependent.
        let error = pattern("en-US", false, Short).format_time(t).unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `a`");
    }

    #[test]
    fn names_are_errors() {
        let d = date(2024, 7, 5);

        let error = pattern("en-US", true, Long).format_date(d).unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `MMMM`");

        let error = pattern("en-US", true, Full).to_strtime().unwrap_err();
        assert_eq!(error.to_string(), "unsupported pattern field `EEEE`");

        assert!(Pattern::new("MMM").to_strtime().is_err());
        assert!(Pattern::new("yyy").to_strtime().is_err());
        assert!(Pattern::new("zzzz").to_strtime().is_err());
    }

    #[test]
    fn literals() {
        let d = date(2024, 7, 5);

        assert_eq!(
            Pattern::new("d 'de' MMMM")
                .to_strtime()
                .unwrap_err()
                .to_string(),
            "unsupported pattern field `MMMM`"
        );
        assert_eq!(
            Pattern::new("'d' d 'o''clock' '%'").format_date(d).unwrap(),
            "d 5 o'clock %"
        );
        assert_eq!(Pattern::new("d''M").format_date(d).unwrap(), "5'7");
        assert_eq!(Pattern::new("d.M.'y").format_date(d).unwrap(), "5.7.y");
    }

    #[test]
    fn missing_fields_are_errors() {
        let error = Pattern::new("HH:mm")
            .format_date(date(2024, 7, 5))
            .unwrap_err();
        assert!(!error.to_string().is_empty());
    }
}

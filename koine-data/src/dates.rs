//! The date and time patterns of locales, and the names they use.
//!
//! A [`Tag`] without data of its own gets that of the tag without its region,
//! without its script, or of its language alone, and else that of `root`.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use crate::phf::Index;

#[rustfmt::skip]
mod generated;
mod names;

pub use self::names::{day_period, era, flexible_day_period, month, weekday};
pub use crate::weekday::Weekday;

/// The language, script and region of a locale, as their codes' ASCII bytes,
/// all zeros where not given.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Length, Tag, date_pattern};
///
/// let tag = Tag::new(*b"zho", *b"Hant", *b"TW\0");
/// assert_eq!(date_pattern(tag, Length::Short), "y/M/d");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag {
    language: [u8; 3],
    script: [u8; 4],
    region: [u8; 3],
}

impl Tag {
    /// The tag of a language, script and region.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::dates::Tag;
    ///
    /// let zh_hant_tw = Tag::new(*b"zho", *b"Hant", *b"TW\0");
    /// assert_eq!(zh_hant_tw.script(), *b"Hant");
    ///
    /// let es_419 = Tag::new(*b"spa", [0; 4], *b"419");
    /// assert_eq!(es_419.region(), *b"419");
    /// ```
    pub const fn new(language: [u8; 3], script: [u8; 4], region: [u8; 3]) -> Self {
        Self {
            language,
            script,
            region,
        }
    }

    /// The ISO 639-3 code, lowercase.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::dates::Tag;
    ///
    /// let tag = Tag::new(*b"zho", *b"Hant", *b"TW\0");
    /// assert_eq!(tag.language(), *b"zho");
    /// ```
    pub const fn language(&self) -> [u8; 3] {
        self.language
    }

    /// The ISO 15924 code, in title case.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::dates::Tag;
    ///
    /// let tag = Tag::new(*b"zho", *b"Hant", *b"TW\0");
    /// assert_eq!(tag.script(), *b"Hant");
    /// ```
    pub const fn script(&self) -> [u8; 4] {
        self.script
    }

    /// The code of the region: 2 uppercase letters and a zero, or 3 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine_data::dates::Tag;
    ///
    /// let tag = Tag::new(*b"zho", *b"Hant", *b"TW\0");
    /// assert_eq!(tag.region(), *b"TW\0");
    /// ```
    pub const fn region(&self) -> [u8; 3] {
        self.region
    }
}

/// How long a date or time pattern is.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Length, Tag, date_pattern};
///
/// let en = Tag::new(*b"eng", [0; 4], [0; 3]);
/// assert_eq!(date_pattern(en, Length::Long), "MMMM d, y");
/// assert_eq!(date_pattern(en, Length::Short), "M/d/yy");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Length {
    /// Full.
    Full,
    /// Long.
    Long,
    /// Medium.
    Medium,
    /// Short.
    Short,
}

/// Whether a name is used inside a date or on its own.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, Tag, Width, month};
///
/// // In "5 listopada", and as a heading.
/// let pl = Tag::new(*b"pol", [0; 4], [0; 3]);
/// assert_eq!(month(pl, 11, Context::Format, Width::Wide), Some("listopada"));
/// assert_eq!(month(pl, 11, Context::StandAlone, Width::Wide), Some("listopad"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Context {
    /// Inside a date.
    Format,
    /// On its own.
    StandAlone,
}

/// How long a name is.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, Tag, Width, month};
///
/// let en = Tag::new(*b"eng", [0; 4], [0; 3]);
/// assert_eq!(month(en, 11, Context::Format, Width::Wide), Some("November"));
/// assert_eq!(month(en, 11, Context::Format, Width::Abbreviated), Some("Nov"));
/// assert_eq!(month(en, 11, Context::Format, Width::Narrow), Some("N"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Width {
    /// Abbreviated.
    Abbreviated,
    /// Wide.
    Wide,
    /// Narrow.
    Narrow,
}

/// One half of a 12-hour clock's day.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, DayPeriod, Tag, Width, day_period};
///
/// let en = Tag::new(*b"eng", [0; 4], [0; 3]);
/// let name = |period| day_period(en, period, Context::Format, Width::Wide);
/// assert_eq!(name(DayPeriod::Am), "AM");
/// assert_eq!(name(DayPeriod::Pm), "PM");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DayPeriod {
    /// Before noon.
    Am,
    /// From noon.
    Pm,
}

/// An era of the gregorian calendar.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Era, Tag, era};
///
/// let en = Tag::new(*b"eng", [0; 4], [0; 3]);
/// assert_eq!(era(en, Era::Bce), "BC");
/// assert_eq!(era(en, Era::Ce), "AD");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Era {
    /// Before year 1.
    Bce,
    /// From year 1.
    Ce,
}

/// An entry of a generated table: a language, script and region, zeros where
/// not given, and the set they use.
type Entry = ([u8; 3], [u8; 4], [u8; 3], u16);

/// The set a locale uses in a generated table: its own, else the one without
/// its region, without its script, or of its language alone, else set 0
/// (`root`'s).
fn entry(tag: Tag, index: &Index<'_>, entries: &[Entry]) -> u16 {
    let Tag {
        language,
        script,
        region,
    } = tag;

    let script = if script == [0; 4] {
        generated::BY_LANGUAGE_REGION
            .find_code(&[language.as_slice(), region.as_slice()])
            .and_then(|position| generated::SCRIPTS.get(position))
            .filter(|(l, c, _)| (l, c) == (&language, &region))
            .map_or([0; 4], |e| e.2)
    } else {
        script
    };

    let find = |script: [u8; 4], region: [u8; 3]| {
        index
            .find_code(&[language.as_slice(), script.as_slice(), region.as_slice()])
            .and_then(|position| entries.get(position))
            .filter(|(l, s, c, _)| (l, s, c) == (&language, &script, &region))
            .map(|e| e.3)
    };

    find(script, region)
        .or_else(|| find(script, [0; 3]))
        .or_else(|| find([0; 4], region))
        .or_else(|| find([0; 4], [0; 3]))
        .unwrap_or(0)
}

/// The pattern in `slot` of the set the locale uses: the date formats by
/// [`Length`], then the time formats.
fn pattern(tag: Tag, slot: usize) -> &'static str {
    let set = entry(tag, &generated::BY_TAG, &generated::ENTRIES);

    generated::SETS
        .get(usize::from(set))
        .and_then(|set| set.get(slot))
        .and_then(|&i| generated::PATTERNS.get(usize::from(i)))
        .copied()
        .unwrap_or_default()
}

/// The date pattern of a locale, in the syntax of UTS #35.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Length, Tag, date_pattern};
///
/// let sv_se = Tag::new(*b"swe", [0; 4], *b"SE\0");
/// assert_eq!(date_pattern(sv_se, Length::Short), "y-MM-dd");
/// assert_eq!(date_pattern(sv_se, Length::Long), "d MMMM y");
/// ```
pub fn date_pattern(tag: Tag, length: Length) -> &'static str {
    pattern(tag, length as usize)
}

/// The time pattern of a locale, in the syntax of UTS #35.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Length, Tag, time_pattern};
///
/// let de = Tag::new(*b"deu", [0; 4], [0; 3]);
/// assert_eq!(time_pattern(de, Length::Short), "HH:mm");
/// ```
pub fn time_pattern(tag: Tag, length: Length) -> &'static str {
    pattern(tag, (length as usize).saturating_add(4))
}

/// The locales with patterns of their own: those a lookup finds without falling
/// back to another or to `root`.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Tag, tags};
///
/// assert!(tags().any(|tag| tag == Tag::new(*b"eng", [0; 4], *b"GB\0")));
/// ```
pub fn tags() -> impl ExactSizeIterator<Item = Tag> {
    generated::ENTRIES
        .iter()
        .map(|&(language, script, region, _)| Tag::new(language, script, region))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENGTHS: [Length; 4] = [Length::Full, Length::Long, Length::Medium, Length::Short];
    const NO_SCRIPT: [u8; 4] = [0; 4];
    const NO_REGION: [u8; 3] = [0; 3];

    #[test]
    fn known_values() {
        let en_us = Tag::new(*b"eng", NO_SCRIPT, *b"US\0");
        assert_eq!(
            LENGTHS.map(|length| date_pattern(en_us, length)),
            ["EEEE, MMMM d, y", "MMMM d, y", "MMM d, y", "M/d/yy"]
        );
        assert_eq!(time_pattern(en_us, Length::Short), "h:mm\u{202f}a");

        let es = Tag::new(*b"spa", NO_SCRIPT, *b"ES\0");
        let es_419 = Tag::new(*b"spa", NO_SCRIPT, *b"419");
        assert_eq!(time_pattern(es, Length::Short), "H:mm");
        assert_eq!(time_pattern(es_419, Length::Short), "h:mm\u{202f}a");
    }

    /// A region, then a script, that there is nothing for are left out, and a
    /// language there is nothing for gets the patterns of `root`.
    #[test]
    fn falls_back() {
        for length in LENGTHS {
            for pattern in [date_pattern, time_pattern] {
                let root = pattern(Tag::new([0; 3], NO_SCRIPT, NO_REGION), length);
                let de = pattern(Tag::new(*b"deu", NO_SCRIPT, NO_REGION), length);

                assert_eq!(pattern(Tag::new(*b"deu", NO_SCRIPT, *b"419"), length), de);
                assert_eq!(pattern(Tag::new(*b"deu", *b"Latn", *b"DE\0"), length), de);
                assert_eq!(pattern(Tag::new(*b"zzz", *b"Latn", *b"DE\0"), length), root);
                assert_eq!(
                    pattern(Tag::new(*b"DEU", *b"\xff\xff\xff\xff", *b"zz9"), length),
                    root
                );
            }
        }

        assert_eq!(
            date_pattern(Tag::new([0; 3], NO_SCRIPT, NO_REGION), Length::Short),
            "y-MM-dd"
        );
    }

    /// A region implies the script its language is written in there.
    #[test]
    fn implied_scripts() {
        for (language, script, region) in [
            (b"zho", b"Hant", b"TW\0"),
            (b"zho", b"Hans", b"CN\0"),
            (b"srp", b"Cyrl", b"XK\0"),
        ] {
            let plain = Tag::new(*language, NO_SCRIPT, *region);
            let scripted = Tag::new(*language, *script, *region);

            for length in LENGTHS {
                assert_eq!(date_pattern(plain, length), date_pattern(scripted, length));
                assert_eq!(time_pattern(plain, length), time_pattern(scripted, length));
            }
        }
    }

    #[test]
    fn every_tag_is_found() {
        assert!(tags().len() > 0);
        assert!(tags().is_sorted_by(|a, b| a < b));

        for (tag, entry) in tags().zip(&generated::ENTRIES) {
            assert_eq!(
                super::entry(tag, &generated::BY_TAG, &generated::ENTRIES),
                entry.3
            );

            for length in LENGTHS {
                assert!(!date_pattern(tag, length).is_empty(), "{tag:?}");
                assert!(!time_pattern(tag, length).is_empty(), "{tag:?}");
            }
        }
    }
}

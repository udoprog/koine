use super::{Context, DayPeriod, Era, Tag, Weekday, Width};

#[rustfmt::skip]
mod generated;

fn name(index: u16) -> Option<&'static str> {
    let index = usize::from(index);

    let start = match index.checked_sub(1) {
        Some(previous) => *generated::ENDS.get(previous)?,
        None => 0,
    };

    let end = *generated::ENDS.get(index)?;
    generated::NAMES.get(start as usize..end as usize)
}

/// The name at `index` of the group in `table` which the locale uses for
/// `context` and `width`, its set listing the groups of `table` from `offset`.
fn lookup<const N: usize>(
    tag: Tag,
    table: &[[u16; N]],
    offset: usize,
    context: Context,
    width: Width,
    index: usize,
) -> Option<&'static str> {
    let set = super::entry(tag, &generated::BY_TAG, &generated::ENTRIES);
    let slot = (context as usize)
        .checked_mul(3)?
        .checked_add(width as usize)?
        .checked_add(offset)?;
    let group = generated::SETS.get(usize::from(set))?.get(slot)?;
    name(*table.get(usize::from(*group))?.get(index)?)
}

/// The name of a month, 1 to 12. `None` for any other.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, Tag, Width, month};
///
/// let pl = Tag::new(*b"pol", [0; 4], [0; 3]);
/// assert_eq!(month(pl, 1, Context::Format, Width::Wide), Some("stycznia"));
/// assert_eq!(month(pl, 1, Context::StandAlone, Width::Wide), Some("styczeń"));
/// assert_eq!(month(pl, 13, Context::Format, Width::Wide), None);
/// ```
pub fn month(tag: Tag, month: u8, context: Context, width: Width) -> Option<&'static str> {
    let index = usize::from(month.checked_sub(1)?);
    lookup(tag, &generated::MONTHS, 0, context, width, index)
}

/// The name of a day of the week.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, Tag, Weekday, Width, weekday};
///
/// let de = Tag::new(*b"deu", [0; 4], [0; 3]);
/// assert_eq!(weekday(de, Weekday::Monday, Context::Format, Width::Wide), "Montag");
/// ```
pub fn weekday(tag: Tag, day: Weekday, context: Context, width: Width) -> &'static str {
    let index = day as usize;
    lookup(tag, &generated::DAYS, 6, context, width, index).unwrap_or_default()
}

/// The name of AM or PM.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Context, DayPeriod, Tag, Width, day_period};
///
/// let ja = Tag::new(*b"jpn", [0; 4], [0; 3]);
/// assert_eq!(day_period(ja, DayPeriod::Am, Context::Format, Width::Wide), "午前");
/// ```
pub fn day_period(tag: Tag, period: DayPeriod, context: Context, width: Width) -> &'static str {
    let index = period as usize;
    lookup(tag, &generated::DAY_PERIODS, 12, context, width, index).unwrap_or_default()
}

/// The name, inside a date, of the flexible day period which `hour` (0 to 23) is
/// in, or where `exact`, and the language has one, that of midnight or noon
/// itself. AM or PM in a language without flexible day periods. `None` for any
/// other hour.
///
/// # Examples
///
/// ```
/// use koine_data::dates::{Tag, Width, flexible_day_period};
///
/// let en = Tag::new(*b"eng", [0; 4], [0; 3]);
/// assert_eq!(flexible_day_period(en, 12, true, Width::Wide), Some("noon"));
/// assert_eq!(flexible_day_period(en, 12, false, Width::Wide), Some("in the afternoon"));
/// assert_eq!(flexible_day_period(en, 24, false, Width::Wide), None);
/// ```
pub fn flexible_day_period(tag: Tag, hour: u8, exact: bool, width: Width) -> Option<&'static str> {
    let index = match hour {
        0 if exact => 24,
        12 if exact => 25,
        0..24 => usize::from(hour),
        _ => return None,
    };

    let table = &generated::FLEXIBLE_DAY_PERIODS;
    lookup(tag, table, 18, Context::Format, width, index)
}

/// The abbreviated name of an era, inside a date.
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
pub fn era(tag: Tag, era: Era) -> &'static str {
    let (context, width) = (Context::Format, Width::Abbreviated);
    let index = era as usize;
    lookup(tag, &generated::ERAS, 21, context, width, index).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    // A lookup gives no name or an empty one for a bad index, so check that the
    // generated tables have none.
    #[test]
    fn every_table_index_resolves() {
        use super::super::generated as patterns;

        let names = generated::MONTHS
            .iter()
            .flatten()
            .chain(generated::DAYS.iter().flatten())
            .chain(generated::DAY_PERIODS.iter().flatten())
            .chain(generated::FLEXIBLE_DAY_PERIODS.iter().flatten())
            .chain(generated::ERAS.iter().flatten());

        for &index in names {
            assert!(name(index).is_some(), "name {index}");
        }

        let tables = [
            (0..6, generated::MONTHS.len()),
            (6..12, generated::DAYS.len()),
            (12..18, generated::DAY_PERIODS.len()),
            (18..21, generated::FLEXIBLE_DAY_PERIODS.len()),
            (21..22, generated::ERAS.len()),
        ];

        for set in &generated::SETS {
            for (range, len) in &tables {
                for &group in &set[range.clone()] {
                    assert!(usize::from(group) < *len, "group {group} at {range:?}");
                }
            }
        }

        for &(.., set) in &generated::ENTRIES {
            assert!(usize::from(set) < generated::SETS.len(), "set {set}");
        }

        for &index in patterns::SETS.iter().flatten() {
            let index = usize::from(index);
            assert!(index < patterns::PATTERNS.len(), "pattern {index}");
        }

        for &(.., set) in &patterns::ENTRIES {
            assert!(usize::from(set) < patterns::SETS.len(), "set {set}");
        }
    }

    const EN: Tag = Tag::new(*b"eng", [0; 4], [0; 3]);
    const ROOT: Tag = Tag::new([0; 3], [0; 4], [0; 3]);
    const CONTEXTS: [Context; 2] = [Context::Format, Context::StandAlone];
    const WIDTHS: [Width; 3] = [Width::Abbreviated, Width::Wide, Width::Narrow];
    const DAYS: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    #[test]
    fn known_values() {
        let (format, alone) = (Context::Format, Context::StandAlone);

        assert_eq!(month(EN, 1, format, Width::Wide), Some("January"));
        assert_eq!(month(EN, 12, format, Width::Abbreviated), Some("Dec"));
        assert_eq!(month(EN, 12, alone, Width::Narrow), Some("D"));

        for number in [0, 13, u8::MAX] {
            assert_eq!(month(EN, number, format, Width::Wide), None);
        }

        assert_eq!(
            DAYS.map(|day| weekday(EN, day, format, Width::Abbreviated)),
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        );

        assert_eq!(
            day_period(EN, DayPeriod::Am, format, Width::Abbreviated),
            "AM"
        );
        assert_eq!(day_period(EN, DayPeriod::Pm, format, Width::Narrow), "p");
        assert_eq!((era(EN, Era::Bce), era(EN, Era::Ce)), ("BC", "AD"));

        assert_eq!(month(ROOT, 1, format, Width::Wide), Some("M01"));
        assert_eq!(weekday(ROOT, Weekday::Sunday, alone, Width::Wide), "Sun");
    }

    #[test]
    fn flexible_day_periods() {
        let en = |hour, exact| flexible_day_period(EN, hour, exact, Width::Wide);

        assert_eq!(en(0, true), Some("midnight"));
        assert_eq!(en(0, false), Some("in the morning"));
        assert_eq!(en(9, true), Some("in the morning"));
        assert_eq!(en(12, true), Some("noon"));
        assert_eq!(en(12, false), Some("in the afternoon"));
        assert_eq!(en(23, false), Some("at night"));

        for hour in [24, 25, u8::MAX] {
            assert_eq!((en(hour, false), en(hour, true)), (None, None), "{hour}");
        }

        // `root` has none.
        for (hour, period) in [(0, DayPeriod::Am), (12, DayPeriod::Pm)] {
            for width in WIDTHS {
                let expected = day_period(ROOT, period, Context::Format, width);
                assert_eq!(flexible_day_period(ROOT, hour, true, width), Some(expected));
            }
        }
    }

    #[test]
    fn every_locale_has_every_name() {
        let own = generated::ENTRIES
            .iter()
            .map(|&(language, script, region, _)| Tag::new(language, script, region));

        for tag in own.chain(crate::dates::tags()).chain([ROOT]) {
            for width in WIDTHS {
                for context in CONTEXTS {
                    for number in 1..=12 {
                        assert!(month(tag, number, context, width).is_some_and(|n| !n.is_empty()));
                    }

                    for day in DAYS {
                        assert!(!weekday(tag, day, context, width).is_empty(), "{tag:?}");
                    }

                    for period in [DayPeriod::Am, DayPeriod::Pm] {
                        assert!(
                            !day_period(tag, period, context, width).is_empty(),
                            "{tag:?}"
                        );
                    }
                }

                for hour in 0..24 {
                    for exact in [false, true] {
                        let name = flexible_day_period(tag, hour, exact, width);
                        assert!(name.is_some_and(|n| !n.is_empty()), "{tag:?}");
                    }
                }
            }

            assert!(!era(tag, Era::Bce).is_empty() && !era(tag, Era::Ce).is_empty());
        }
    }
}

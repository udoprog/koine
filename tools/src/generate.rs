//! Turning the vendored source data into the generated table modules.
//!
//! Every function here is pure: it takes the contents of the data files and
//! returns the module source, so the same inputs always produce the same bytes.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use because::Context;
use serde::Deserialize;

use crate::cldr::{self, Country, DayPeriodRules};
use crate::error::{Message, Result};
use crate::index;
use crate::registry::{self, Registry};

/// Where `data/language/iso-639-3.tab` is downloaded from (SIL International,
/// the ISO 639-3 registration authority).
pub const LANGUAGES_URL: &str =
    "https://iso639-3.sil.org/sites/iso639-3/files/downloads/iso-639-3.tab";

/// The regions a locale can have, from [`cldr::regions`].
pub type Regions = BTreeMap<String, String>;

/// Generate `koine-data/src/tag/generated.rs`: the `ENTRIES` table ordered by
/// tag.
pub fn tag_module(registry: &Registry) -> Result<String> {
    let mut o = String::new();
    write_header(
        &mut o,
        &[&format!(
            "data/language/language-subtag-registry, the IANA language subtag registry of {} ({})",
            registry.date,
            registry::URL
        )],
    )?;

    writeln!(o, "use super::Row;")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENTRIES: &[Row] = &[")?;

    for (tag, preferred) in &registry.aliases {
        writeln!(o, "    Row {{ tag: {tag:?}, preferred: {preferred:?} }},")?;
    }

    writeln!(o, "];")?;
    Ok(o)
}

#[derive(Debug)]
struct LanguageRow {
    id: String,
    part2b: Option<String>,
    part2t: Option<String>,
    part1: Option<String>,
    scope: Scope,
    ty: Type,
    name: String,
    comment: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scope {
    Individual,
    Macrolanguage,
    Special,
}

impl Scope {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "I" => Ok(Self::Individual),
            "M" => Ok(Self::Macrolanguage),
            "S" => Ok(Self::Special),
            _ => Err(Message::UnknownScope(value.to_owned()).into()),
        }
    }

    fn rust_variant(self) -> &'static str {
        match self {
            Self::Individual => "Individual",
            Self::Macrolanguage => "Macrolanguage",
            Self::Special => "Special",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Type {
    Living,
    Extinct,
    Historical,
    Constructed,
    Special,
}

impl Type {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "L" => Ok(Self::Living),
            "E" => Ok(Self::Extinct),
            "H" => Ok(Self::Historical),
            "C" => Ok(Self::Constructed),
            "S" => Ok(Self::Special),
            _ => Err(Message::UnknownLanguageType(value.to_owned()).into()),
        }
    }

    fn rust_variant(self) -> &'static str {
        match self {
            Self::Living => "Living",
            Self::Extinct => "Extinct",
            Self::Historical => "Historical",
            Self::Constructed => "Constructed",
            Self::Special => "Special",
        }
    }
}

#[derive(Debug, Deserialize)]
struct RawLanguageRow {
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "Part2b", deserialize_with = "deserialize_optional")]
    part2b: Option<String>,
    #[serde(rename = "Part2t", deserialize_with = "deserialize_optional")]
    part2t: Option<String>,
    #[serde(rename = "Part1", deserialize_with = "deserialize_optional")]
    part1: Option<String>,
    #[serde(rename = "Scope")]
    scope: String,
    #[serde(rename = "Language_Type")]
    ty: String,
    #[serde(rename = "Ref_Name")]
    name: String,
    #[serde(rename = "Comment", deserialize_with = "deserialize_optional")]
    comment: Option<String>,
}

/// A row of the hand-maintained flags: a locale, and the regions whose flags can
/// stand for it, separated by spaces with the primary one first. One of `und` and
/// a region, such as `und-XK`, is for any language in it. A line which starts with
/// `#` is a comment.
#[derive(Debug, Deserialize)]
struct FlagRow {
    locale: String,
    flags: String,
}

/// Generate `koine-data/src/language/generated.rs`: the `ENTRIES` table and the
/// `BY_ID` and `BY_PART1` indexes.
pub fn language_module(tab: &str) -> Result<String> {
    let entries = parse_rows(tab)?;

    let mut o = String::new();
    write_header(
        &mut o,
        &[&format!(
            "data/language/iso-639-3.tab, downloaded from {LANGUAGES_URL}"
        )],
    )?;
    writeln!(o, "use super::{{Row, Scope, Type}};")?;
    writeln!(o)?;

    write_entries(&mut o, &entries)?;
    language_maps(&mut o, &entries)?;
    Ok(o)
}

/// The language, script and region of a locale, the last two empty if it has none.
type FlagKey = (String, String, String);

/// The name of a locale, and flags of it.
type LocaleFlags = (String, Vec<String>);

/// What the rows of `data/locale-flags.csv` are checked against.
pub struct FlagCodes {
    pub languages: LanguageCodes,
    pub scripts: BTreeSet<String>,
    pub regions: Regions,
    pub countries: BTreeSet<String>,
}

/// Parse the rows of `data/locale-flags.csv`: the name of each locale as it is
/// written there, and its flags.
///
/// A locale of a country is an error, as it always has the flag of that.
fn parse_flags(csv: &str, codes: &FlagCodes) -> Result<BTreeMap<FlagKey, LocaleFlags>> {
    let FlagCodes {
        languages,
        scripts,
        regions,
        countries,
    } = codes;
    let mut entries = BTreeMap::new();
    // A comment which ends the file without a newline is read as a row.
    let csv = format!("{csv}\n");
    let mut reader = csv::ReaderBuilder::new()
        .comment(Some(b'#'))
        .from_reader(csv.as_bytes());

    for (index, row) in reader.deserialize::<FlagRow>().enumerate() {
        let FlagRow { locale, flags } = row.context(Message::ReadingFlags(index))?;

        let mut parts = locale.split('-').peekable();
        let language = parts.next().and_then(|part| languages.resolve(part));
        let script = parts.next_if(|part| scripts.contains(*part));
        let region =
            parts.next_if(|part| regions.contains_key(*part) && !countries.contains(*part));

        let (Some(language), None) = (language, parts.next()) else {
            return Err(Message::FlagLocale(locale).into());
        };

        let flags = flags
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();

        for region in &flags {
            // An area of digits has no flag.
            if region.len() != 2 || !regions.contains_key(region) {
                return Err(Message::UnknownFlag {
                    locale,
                    region: region.clone(),
                }
                .into());
            }

            if !seen.insert(region) {
                return Err(Message::FlagTwice {
                    locale,
                    region: region.clone(),
                }
                .into());
            }
        }

        if flags.is_empty() {
            return Err(Message::NoFlags(locale).into());
        }

        let key = (
            language.to_owned(),
            script.unwrap_or_default().to_owned(),
            region.unwrap_or_default().to_owned(),
        );

        if entries.insert(key, (locale.clone(), flags)).is_some() {
            return Err(Message::SameLocale(locale).into());
        }
    }

    Ok(entries)
}

/// Add the flags from CLDR which `data/locale-flags.csv` lacks for each language
/// with an ISO 639-1 code: the country it is most likely to be from, followed by
/// those it is official in, by speakers.
///
/// They are added to the end of the row of the language, or as a new row after the
/// last which sorts before it. Everything already there is kept as it is, comments
/// and the order of rows and flags included.
///
/// Returns the new file, and each language added to with what it was given.
pub fn seed_flags(
    csv: &str,
    supplemental_xml: &str,
    likely_xml: &str,
    codes: &FlagCodes,
) -> Result<(String, Vec<LocaleFlags>)> {
    let likely = cldr::likely_regions(likely_xml)?;
    let official = cldr::official_territories(supplemental_xml)?;
    let mut entries = parse_flags(csv, codes)?;
    let mut lines = csv.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut added = Vec::new();

    for (code, id) in &codes.languages.by_part1 {
        let (locale, flags) = entries
            .entry((id.clone(), String::new(), String::new()))
            .or_insert_with(|| (code.clone(), Vec::new()));
        let mut missing = Vec::new();

        for country in likely
            .get(code)
            .into_iter()
            .chain(official.get(code).into_iter().flatten())
        {
            if codes.countries.contains(country)
                && !flags.contains(country)
                && !missing.contains(country)
            {
                missing.push(country.clone());
            }
        }

        flags.extend(missing.iter().cloned());

        if flags.is_empty() {
            return Err(Message::NoFlagsToSeed(code.clone()).into());
        }

        if missing.is_empty() {
            continue;
        }

        let row = lines.iter_mut().find(|l| flag_locale(l) == Some(locale));

        if let Some(row) = row {
            row.truncate(row.trim_end().len());
            write!(row, " {}", missing.join(" "))?;
        } else {
            let before = |l: &String| flag_locale(l).is_some_and(|l| l < locale.as_str());

            // The header is the first line which is not a comment.
            let after = lines
                .iter()
                .rposition(before)
                .or_else(|| lines.iter().position(|l| !l.starts_with('#')));

            let at = after.map_or(lines.len(), |i| i.saturating_add(1));
            lines.insert(at, format!("{locale},{}", missing.join(" ")));
        }

        added.push((locale.clone(), missing));
    }

    let mut o = lines.join("\n");
    o.push('\n');
    Ok((o, added))
}

/// The locale of a line of `data/locale-flags.csv`, `None` for the header, a comment
/// and an empty line.
fn flag_locale(line: &str) -> Option<&str> {
    let (locale, _) = line.split_once(',')?;
    (!line.starts_with('#') && locale != "locale").then_some(locale)
}

/// Generate `koine-data/src/flag/generated.rs`: the `ENTRIES` table ordered by
/// language, script and region, with `BY_LOCALE` to find them, and the distinct
/// `REGIONS`.
///
/// Every language with an ISO 639-1 code must have a row in `csv`.
pub fn flag_module(csv: &str, codes: &FlagCodes) -> Result<String> {
    let entries = parse_flags(csv, codes)?;

    for (code, id) in &codes.languages.by_part1 {
        if !entries.contains_key(&(id.clone(), String::new(), String::new())) {
            return Err(Message::FlagsMissing(code.clone()).into());
        }
    }

    let distinct = entries
        .values()
        .flat_map(|(_, flags)| flags)
        .collect::<BTreeSet<_>>();

    let mut o = String::new();
    write_header(
        &mut o,
        &["data/locale-flags.csv, maintained by hand in this repository"],
    )?;
    writeln!(o, "use super::Row;")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENTRIES: &[Row] = &[")?;

    let mut by_locale = Vec::new();

    for (i, ((language, script, region), (_, flags))) in entries.iter().enumerate() {
        writeln!(
            o,
            "    Row {{ language: {language:?}, script: {script:?}, region: {region:?}, flags: &{flags:?} }},"
        )?;

        let key = index::code(&[language, &padded(script, 4), &padded(region, 3)])?;
        by_locale.push((key, i));
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static REGIONS: &[&str] = &[")?;

    for region in &distinct {
        writeln!(o, "    {region:?},")?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    index::write(&mut o, "BY_LOCALE", &by_locale)?;
    Ok(o)
}

fn write_entries(out: &mut String, entries: &[LanguageRow]) -> Result<()> {
    writeln!(out, "pub(super) static ENTRIES: &[Row] = &[")?;

    for row in entries {
        writeln!(out, "    Row {{")?;
        writeln!(out, "        id: {:?},", row.id)?;
        writeln!(out, "        part2b: {},", optional(row.part2b.as_deref()))?;
        writeln!(out, "        part2t: {},", optional(row.part2t.as_deref()))?;
        writeln!(out, "        part1: {},", optional(row.part1.as_deref()))?;
        writeln!(out, "        scope: Scope::{},", row.scope.rust_variant())?;
        writeln!(out, "        ty: Type::{},", row.ty.rust_variant())?;
        writeln!(out, "        name: {:?},", row.name)?;
        writeln!(
            out,
            "        comment: {},",
            optional(row.comment.as_deref())
        )?;
        writeln!(out, "    }},")?;
    }

    writeln!(out, "];")?;
    writeln!(out)?;

    Ok(())
}

fn language_maps(out: &mut String, rows: &[LanguageRow]) -> Result<()> {
    let mut by_id = Vec::new();
    let mut by_part1 = Vec::new();

    for (i, row) in rows.iter().enumerate() {
        by_id.push((index::code(&[&row.id])?, i));

        if let Some(part1) = &row.part1 {
            by_part1.push((index::code(&[part1])?, i));
        }
    }

    index::write(out, "BY_PART1", &by_part1)?;
    writeln!(out)?;
    index::write(out, "BY_ID", &by_id)
}

/// Generate `koine-data/src/country/generated.rs`: the `ENTRIES`
/// table ordered by alpha-2 code, and its `BY_ALPHA2`, `BY_ALPHA3`
/// and `BY_NUMERIC` indexes.
pub fn country_module(countries: &[Country]) -> Result<String> {
    let mut alpha3 = BTreeSet::new();

    if let Some(c) = countries.iter().find(|c| !alpha3.insert(&c.alpha3)) {
        return Err(Message::DuplicateAlpha3(c.alpha3.clone()).into());
    }

    let mut o = String::new();
    write_header(
        &mut o,
        &[&format!(
            "data/cldr/{{{}, {}, {}}}, from Unicode CLDR {} ({})",
            cldr::REGION_VALIDITY,
            cldr::SUPPLEMENTAL_DATA,
            cldr::ENGLISH,
            cldr::VERSION,
            cldr::url()
        )],
    )?;

    writeln!(o, "use super::Row;")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENTRIES: &[Row] = &[")?;

    for c in countries {
        writeln!(o, "    Row {{")?;
        writeln!(o, "        alpha2: {:?},", c.alpha2)?;
        writeln!(o, "        alpha3: {:?},", c.alpha3)?;
        writeln!(o, "        numeric: {},", c.numeric)?;
        writeln!(o, "        name: {:?},", c.name)?;
        writeln!(o, "        region: {},", region(c.region.as_ref()))?;
        writeln!(o, "        sub_region: {},", region(c.sub_region.as_ref()))?;
        writeln!(o, "    }},")?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;

    let mut by_alpha2 = Vec::new();
    let mut by_alpha3 = Vec::new();
    let mut by_numeric = Vec::new();

    for (i, c) in countries.iter().enumerate() {
        by_alpha2.push((index::code(&[&c.alpha2])?, i));
        by_alpha3.push((index::code(&[&c.alpha3])?, i));
        by_numeric.push((u64::from(c.numeric), i));
    }

    index::write(&mut o, "BY_ALPHA2", &by_alpha2)?;
    writeln!(o)?;
    index::write(&mut o, "BY_ALPHA3", &by_alpha3)?;
    writeln!(o)?;
    index::write(&mut o, "BY_NUMERIC", &by_numeric)?;
    Ok(o)
}

fn region(region: Option<&cldr::Region>) -> String {
    match region {
        Some(r) => format!("Some(\"{:03}\")", r.code),
        None => String::from("None"),
    }
}

/// Generate `koine-data/src/region/generated.rs`: the `ENTRIES` table ordered
/// by code, and its `BY_CODE` index.
pub fn region_module(regions: &Regions) -> Result<String> {
    let mut o = String::new();
    write_header(
        &mut o,
        &[&format!(
            "data/cldr/{{{}, {}}}, from Unicode CLDR {} ({})",
            cldr::REGION_VALIDITY,
            cldr::ENGLISH,
            cldr::VERSION,
            cldr::url()
        )],
    )?;

    writeln!(o, "use super::Row;")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENTRIES: &[Row] = &[")?;

    let mut by_code = Vec::new();

    for (i, (code, name)) in regions.iter().enumerate() {
        writeln!(o, "    Row {{ code: {code:?}, name: {name:?} }},")?;
        by_code.push((index::code(&[code])?, i));
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    index::write(&mut o, "BY_CODE", &by_code)?;
    Ok(o)
}

/// Generate `koine-data/src/script/generated.rs`.
pub fn script_module(scripts: &[cldr::Script]) -> Result<String> {
    let mut o = String::new();
    write_header(
        &mut o,
        &[&format!(
            "data/cldr/{}, from Unicode CLDR {} ({})",
            cldr::ENGLISH,
            cldr::VERSION,
            cldr::url()
        )],
    )?;

    writeln!(o, "use super::Row;")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENTRIES: &[Row] = &[")?;

    let mut by_code = Vec::new();

    for (i, s) in scripts.iter().enumerate() {
        writeln!(
            o,
            "    Row {{ code: {:?}, name: {:?}, qualifier: {:?} }},",
            s.code, s.name, s.qualifier
        )?;
        by_code.push((index::code(&[&s.code])?, i));
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    index::write(&mut o, "BY_CODE", &by_code)?;
    Ok(o)
}

/// The ISO 639-3 ids of the language table, and the ISO 639-1 code -> id map.
pub struct LanguageCodes {
    ids: BTreeSet<String>,
    by_part1: BTreeMap<String, String>,
}

impl LanguageCodes {
    /// Resolve a CLDR language subtag: ISO 639-1 where one exists, else
    /// ISO 639-3.
    fn resolve(&self, code: &str) -> Option<&str> {
        match code.len() {
            2 => self.by_part1.get(code).map(String::as_str),
            3 => self.ids.get(code).map(String::as_str),
            _ => None,
        }
    }
}

/// The codes of the language dataset.
pub fn language_codes(tab: &str) -> Result<LanguageCodes> {
    let rows = parse_rows(tab)?;

    Ok(LanguageCodes {
        by_part1: rows
            .iter()
            .filter_map(|r| Some((r.part1.clone()?, r.id.clone())))
            .collect(),
        ids: rows.into_iter().map(|r| r.id).collect(),
    })
}

/// Generate `koine-data/src/locale/generated.rs` (`ENTRIES` and `BY_CODES`): one entry per
/// language and country of the CLDR `common/main` locales that have a
/// territory, where the language is in the ISO 639-3 table and the territory
/// is an ISO 3166-1 country. Script and variant subtags are dropped, so
/// `sr_Cyrl_RS` and `sr_Latn_RS` are one entry, `srp`-`RS`.
pub fn locale_module(
    listing: &str,
    languages: &LanguageCodes,
    regions: &Regions,
) -> Result<String> {
    let mut entries = BTreeSet::new();

    for locale in cldr::main_locales(listing) {
        let Some(language) = languages.resolve(locale.language) else {
            continue;
        };

        if !regions.contains_key(locale.territory) {
            continue;
        }

        entries.insert((language.to_owned(), locale.territory.to_owned()));
    }

    if entries.is_empty() {
        return Err(Message::NoCombinations.into());
    }

    let mut out = String::new();
    write_header(
        &mut out,
        &[
            &format!(
                "data/cldr/{}, the locales in common/main of Unicode CLDR {} ({})",
                cldr::MAIN_LOCALES,
                cldr::VERSION,
                cldr::main_url()
            ),
            "filtered to the languages in data/language/iso-639-3.tab and the regions of locales",
        ],
    )?;
    writeln!(out, "use super::Row;")?;
    writeln!(out)?;
    writeln!(out, "pub(super) static ENTRIES: &[Row] = &[")?;

    for (language, region) in &entries {
        writeln!(
            out,
            "    Row {{ language: {language:?}, region: {region:?} }},"
        )?;
    }

    writeln!(out, "];")?;
    writeln!(out)?;

    let by_codes = entries
        .iter()
        .enumerate()
        .map(|(i, (language, region))| Ok((index::code(&[language, region])?, i)))
        .collect::<Result<Vec<_>>>()?;

    index::write(&mut out, "BY_CODES", &by_codes)?;
    Ok(out)
}

/// Generate `koine-data/src/defaults/generated.rs`: a const fn per `weekData` field, for
/// the preferred hour cycle, the measurement and temperature systems and the
/// paper size, from the code of a region to its value, with the
/// `001` (world) value as the fallback arm; and `locale_hour_cycle` for the
/// locale-keyed `timeData` entries that differ from their region's.
///
/// Keys that no koine region or locale can name are skipped: those of a
/// region that is not in the region table, or of a language that is not in the
/// language table.
///
/// `likely_hour_cycle` is for a locale without a region: the hour cycle of the
/// most likely one, for the languages which `common/main` has locales of. What
/// has none there has the time patterns of `root`, which are those of the world.
pub fn defaults_module(
    supplemental_xml: &str,
    likely_xml: &str,
    listing: &str,
    languages: &LanguageCodes,
    regions: &Regions,
) -> Result<String> {
    let week = cldr::week_data(supplemental_xml)?;
    let time = cldr::time_data(supplemental_xml)?;
    let measurement = cldr::measurement_data(supplemental_xml)?;

    let mut hours = BTreeMap::new();
    let mut locale_hours = BTreeMap::new();

    for entry in &time {
        let cycle = hour_cycle(&entry.preferred)?;

        let duplicate = if let Some((language, region)) = entry.key.split_once('_') {
            let Some(language) = languages.resolve(language) else {
                continue;
            };

            if !regions.contains_key(region) {
                continue;
            }

            locale_hours.insert((language, region), cycle).is_some()
        } else {
            hours.insert(entry.key.clone(), cycle).is_some()
        };

        if duplicate {
            return Err(Message::ListedTwice {
                name: "timeData".to_owned(),
                territory: entry.key.clone(),
            }
            .into());
        }
    }

    let mut o = String::new();
    write_header(
        &mut o,
        &[
            &format!(
                "data/cldr/{{{} (weekData, timeData, measurementData), {}}}, from Unicode CLDR {} ({})",
                cldr::SUPPLEMENTAL_DATA,
                cldr::LIKELY_SUBTAGS,
                cldr::VERSION,
                cldr::url()
            ),
            "filtered to the regions of locales and the languages in data/language/iso-639-3.tab",
            "measurementSystem is to be replaced by unit preferences in CLDR; it is still present in 49",
        ],
    )?;
    writeln!(
        o,
        "use super::{{HourCycle, MeasurementSystem, PaperSize, Weekday}};"
    )?;

    let weekdays = |map: &BTreeMap<String, String>| -> Result<BTreeMap<String, String>> {
        map.iter()
            .map(|(k, day)| Ok((k.clone(), weekday(day)?.to_owned())))
            .collect()
    };

    let min_days = week
        .min_days
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();

    by_region(
        &mut o,
        "first_day",
        "Weekday",
        &weekdays(&week.first_day)?,
        regions,
    )?;
    by_region(&mut o, "min_days", "u8", &min_days, regions)?;
    by_region(
        &mut o,
        "weekend_start",
        "Weekday",
        &weekdays(&week.weekend_start)?,
        regions,
    )?;
    by_region(
        &mut o,
        "weekend_end",
        "Weekday",
        &weekdays(&week.weekend_end)?,
        regions,
    )?;

    let world_hours = by_region(&mut o, "hour_cycle", "HourCycle", &hours, regions)?;

    let system = measurement
        .system
        .iter()
        .map(|(k, v)| Ok((k.clone(), measurement_system(v)?.to_owned())))
        .collect::<Result<BTreeMap<_, _>>>()?;

    // The temperature system is the region's measurement system unless
    // CLDR overrides it.
    let mut temperature = system.clone();

    for (k, v) in &measurement.temperature {
        temperature.insert(k.clone(), measurement_system(v)?.to_owned());
    }

    let paper = measurement
        .paper_size
        .iter()
        .map(|(k, v)| {
            let paper = match v.as_str() {
                "A4" => "PaperSize::A4",
                "US-Letter" => "PaperSize::UsLetter",
                _ => return Err(Message::UnknownPaperSize(v.clone()).into()),
            };

            Ok((k.clone(), paper.to_owned()))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

    by_region(
        &mut o,
        "measurement_system",
        "MeasurementSystem",
        &system,
        regions,
    )?;
    by_region(
        &mut o,
        "temperature_system",
        "MeasurementSystem",
        &temperature,
        regions,
    )?;
    by_region(&mut o, "paper_size", "PaperSize", &paper, regions)?;

    writeln!(o)?;
    writeln!(
        o,
        "pub(super) const fn locale_hour_cycle(language: &[u8], region: &[u8]) -> Option<HourCycle> {{"
    )?;
    writeln!(o, "    match (language, region) {{")?;

    for ((language, region), cycle) in &locale_hours {
        let territory = hours.get(*region).unwrap_or(&world_hours);

        if cycle != territory {
            writeln!(
                o,
                "        (b\"{language}\", b\"{region}\") => Some({cycle}),"
            )?;
        }
    }

    writeln!(o, "        _ => None,")?;
    writeln!(o, "    }}")?;
    writeln!(o, "}}")?;

    let listed = cldr::main_locales(listing)
        .into_iter()
        .filter_map(|locale| languages.resolve(locale.language))
        .collect::<BTreeSet<_>>();

    let likely_regions = cldr::likely_regions(likely_xml)?;

    // By language, then script, an empty one last as it stands for any.
    let mut likely = BTreeMap::new();

    for (key, region) in &likely_regions {
        let (language, script) = key.split_once('_').unwrap_or((key, ""));

        let Some(language) = languages.resolve(language).filter(|l| listed.contains(l)) else {
            continue;
        };

        let cycle = locale_hours
            .get(&(language, region.as_str()))
            .or_else(|| hours.get(region))
            .unwrap_or(&world_hours);

        likely.insert((language, Reverse(script)), cycle);
    }

    writeln!(o)?;
    writeln!(
        o,
        "pub(super) const fn likely_hour_cycle(language: &[u8], script: &[u8]) -> Option<HourCycle> {{"
    )?;
    writeln!(o, "    match (language, script) {{")?;

    for (&(language, Reverse(script)), &cycle) in &likely {
        let any = likely
            .get(&(language, Reverse("")))
            .copied()
            .unwrap_or(&world_hours);

        if script.is_empty() {
            if *cycle != world_hours {
                writeln!(o, "        (b\"{language}\", _) => Some({cycle}),")?;
            }
        } else if cycle != any {
            writeln!(
                o,
                "        (b\"{language}\", b\"{script}\") => Some({cycle}),"
            )?;
        }
    }

    writeln!(o, "        _ => None,")?;
    writeln!(o, "    }}")?;
    writeln!(o, "}}")?;
    Ok(o)
}

/// Write `const fn {name}(region: &[u8]) -> {ty}` over the regions whose
/// value differs from the world's (`001`), which is the fallback arm.
/// Returns the world value.
fn by_region(
    o: &mut String,
    name: &str,
    ty: &str,
    values: &BTreeMap<String, String>,
    regions: &Regions,
) -> Result<String> {
    let world = values
        .get("001")
        .with_context(|| Message::NoWorldValue(name.to_owned()))?;

    let mut groups = BTreeMap::<&str, Vec<&str>>::new();

    for (territory, value) in values {
        if value != world && regions.contains_key(territory) {
            groups.entry(value).or_default().push(territory);
        }
    }

    writeln!(o)?;
    writeln!(o, "pub(super) const fn {name}(region: &[u8]) -> {ty} {{")?;
    writeln!(o, "    match region {{")?;

    for (value, territories) in groups {
        let lines = territories
            .chunks(8)
            .map(|chunk| {
                chunk
                    .iter()
                    .map(|t| format!("b\"{t}\""))
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect::<Vec<_>>();

        writeln!(o, "        {} => {value},", lines.join("\n        | "))?;
    }

    writeln!(o, "        _ => {world},")?;
    writeln!(o, "    }}")?;
    writeln!(o, "}}")?;
    Ok(world.clone())
}

fn measurement_system(system: &str) -> Result<&'static str> {
    Ok(match system {
        "metric" => "MeasurementSystem::Metric",
        "US" => "MeasurementSystem::Us",
        "UK" => "MeasurementSystem::Uk",
        _ => return Err(Message::UnknownMeasurementSystem(system.to_owned()).into()),
    })
}

fn weekday(day: &str) -> Result<&'static str> {
    Ok(match day {
        "mon" => "Weekday::Monday",
        "tue" => "Weekday::Tuesday",
        "wed" => "Weekday::Wednesday",
        "thu" => "Weekday::Thursday",
        "fri" => "Weekday::Friday",
        "sat" => "Weekday::Saturday",
        "sun" => "Weekday::Sunday",
        _ => return Err(Message::UnknownDay(day.to_owned()).into()),
    })
}

/// The cycle of a `timeData` hour symbol. The day-period forms `hb` and `hB`
/// are 12-hour clocks.
fn hour_cycle(symbol: &str) -> Result<String> {
    let cycle = match symbol {
        "H" => "H23",
        "h" | "hb" | "hB" => "H12",
        "K" => "H11",
        "k" => "H24",
        _ => return Err(Message::UnknownHourSymbol(symbol.to_owned()).into()),
    };

    Ok(format!("HourCycle::{cycle}"))
}

/// Check that a downloaded ISO 639-3 table parses before it replaces the
/// vendored one.
pub fn validate_languages(tab: &str) -> Result<()> {
    parse_rows(tab).map(drop)
}

fn parse_rows(input: &str) -> Result<Vec<LanguageRow>> {
    if input.trim().is_empty() {
        return Err(Message::EmptyDataset.into());
    }

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(input.trim_start_matches('\u{feff}').as_bytes());

    let mut rows = Vec::new();

    for (index, row) in reader.deserialize::<RawLanguageRow>().enumerate() {
        let line_no = index.saturating_add(2);
        let row = row.context(Message::ParsingRow(line_no))?;

        let id = row.id.trim();
        let scope = row.scope.trim();
        let ty = row.ty.trim();
        let name = row.name.trim();

        if id.len() != 3 || !id.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(Message::InvalidLanguageId {
                line: line_no,
                id: id.to_owned(),
            }
            .into());
        }

        if name.is_empty() {
            return Err(Message::EmptyRefName(line_no).into());
        }

        let scope = Scope::parse(scope).context(Message::InvalidScope(line_no))?;
        let ty = Type::parse(ty).context(Message::InvalidLanguageType(line_no))?;

        rows.push(LanguageRow {
            id: id.to_owned(),
            part2b: row.part2b,
            part2t: row.part2t,
            part1: row.part1,
            scope,
            ty,
            name: name.to_owned(),
            comment: row.comment,
        });
    }

    if rows.is_empty() {
        return Err(Message::NoDataRows.into());
    }

    rows.sort_by(|a, b| a.id.cmp(&b.id));

    let mut ids = BTreeSet::new();
    let mut part1 = BTreeSet::new();

    for row in &rows {
        if !ids.insert(&row.id) {
            return Err(Message::DuplicateLanguageCode(row.id.clone()).into());
        }

        if let Some(code) = &row.part1
            && !part1.insert(code)
        {
            return Err(Message::DuplicateLanguageCode(code.clone()).into());
        }
    }

    Ok(rows)
}

fn deserialize_optional<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;

    Ok(value.and_then(|v| {
        let v = v.trim();
        (!v.is_empty()).then(|| v.to_owned())
    }))
}

/// Generate `koine-data/src/dates/generated.rs`: the deduplicated date and time
/// patterns of CLDR's locales, each locale's eight resolved through
/// `parentLocales` and `root` here, so a lookup walks nothing.
///
/// `PATTERNS` holds each distinct pattern once, `SETS` each distinct set of
/// eight (full, long, medium and short date, then time) as indexes into it,
/// with set 0 being `root`'s, and `ENTRIES` maps a language, script and
/// region (zeros where not given) to a set, with `BY_TAG` to find them. A
/// lookup tries the locale, then without its region, then without its
/// script, then the language alone, then `root`; a locale is listed only
/// where that would not find its set anyway.
///
/// `SCRIPTS` holds the script a language and region imply when none is
/// given, where CLDR only has locales of the two with one: that of the only
/// such locale (`zh_TW` is `zh_Hant_TW`), else the one `likelySubtags.xml`
/// gives the language in that region, or else the language alone (`zh_HK`
/// is `zh_Hant_HK`). Locales with a variant, and those of a region
/// that is not in the region table, are skipped.
pub fn dates_module(
    patterns_tsv: &str,
    listing: &str,
    supplemental_xml: &str,
    likely_xml: &str,
    languages: &LanguageCodes,
    regions: &Regions,
) -> Result<String> {
    let rows = cldr::date_pattern_rows(patterns_tsv)?;
    let parents = cldr::parent_locales(supplemental_xml)?;

    let resolve = |id: &str| -> Result<[&str; 8]> {
        let mut out = [None::<&str>; 8];
        let mut current = id;

        loop {
            if let Some(row) = rows.get(current) {
                for (slot, pattern) in out.iter_mut().zip(row) {
                    if slot.is_none() {
                        *slot = pattern.as_deref();
                    }
                }
            }

            if current == "root" {
                break;
            }

            current = cldr_parent(&parents, current);
        }

        let mut resolved = [""; 8];

        for (i, (resolved, slot)) in resolved.iter_mut().zip(out).enumerate() {
            *resolved = slot.with_context(|| Message::NoPattern {
                position: i,
                id: id.to_owned(),
            })?;
        }

        Ok(resolved)
    };

    let locales = cldr_locale_ids(listing, &parents, likely_xml, languages, regions)?;

    let mut patterns = BTreeMap::<String, u16>::new();
    let mut sets = Vec::<[u16; 8]>::new();
    let mut set_index = BTreeMap::<[u16; 8], u16>::new();

    let mut intern = |resolved: [&str; 8]| -> Result<u16> {
        let mut set = [0; 8];

        for (slot, pattern) in set.iter_mut().zip(resolved) {
            let next = u16::try_from(patterns.len()).context(Message::Numbering)?;
            *slot = *patterns.entry(pattern.to_owned()).or_insert(next);
        }

        let next = u16::try_from(sets.len()).context(Message::Numbering)?;

        Ok(*set_index.entry(set).or_insert_with(|| {
            sets.push(set);
            next
        }))
    };

    let root = intern(resolve("root")?)?;
    let entries = locale_entries(&locales, root, |id| intern(resolve(id)?))?;

    let mut ordered = patterns.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|(_, index)| **index);

    let mut o = String::new();
    write_header(
        &mut o,
        &[
            &format!(
                "data/cldr/{}, the parentLocales of data/cldr/{} and data/cldr/{}, from Unicode CLDR {} ({})",
                cldr::DATE_PATTERNS,
                cldr::SUPPLEMENTAL_DATA,
                cldr::LIKELY_SUBTAGS,
                cldr::VERSION,
                cldr::url()
            ),
            "filtered to the languages in data/language/iso-639-3.tab and the regions of locales",
        ],
    )?;

    writeln!(
        o,
        "pub(super) static PATTERNS: [&str; {}] = [",
        ordered.len()
    )?;

    for (pattern, _) in &ordered {
        writeln!(o, "    {pattern:?},")?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static SETS: [[u16; 8]; {}] = [", sets.len())?;

    for set in &sets {
        writeln!(o, "    {set:?},")?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    write_locale_entries(&mut o, &entries)?;
    writeln!(o)?;
    writeln!(
        o,
        "pub(super) static SCRIPTS: [([u8; 3], [u8; 3], [u8; 4]); {}] = [",
        locales.implied.len()
    )?;

    for ((language, region), script) in &locales.implied {
        writeln!(
            o,
            "    (*b{language:?}, {}, *b{script:?}),",
            code_bytes(region, 3)
        )?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;

    let by_language_region = locales
        .implied
        .keys()
        .enumerate()
        .map(|(i, (language, region))| Ok((index::code(&[language, &padded(region, 3)])?, i)))
        .collect::<Result<Vec<_>>>()?;

    index::write(&mut o, "BY_LANGUAGE_REGION", &by_language_region)?;
    Ok(o)
}

/// Generate `koine-data/src/dates/names/generated.rs`: the gregorian month, weekday, day
/// period and era names of CLDR's locales, each resolved here through `parentLocales`,
/// `root` and root's aliases between contexts and widths, so a lookup walks
/// nothing.
///
/// `NAMES` holds each distinct name once, end to end, name `i` ending at
/// `ENDS[i]`. `MONTHS`, `DAYS` and `DAY_PERIODS`
/// hold each distinct group of 12, 7 and 2 names as indexes into it.
/// `FLEXIBLE_DAY_PERIODS` holds the ones of flexible day periods: the name for
/// each hour, then for exactly midnight and exactly noon. `ERAS` holds the
/// abbreviated names of the eras before and after year 1. `SETS` holds each
/// distinct set of a locale's groups: its 6 month groups, then 6 weekday and 6
/// day period groups, each 6 being the format then stand-alone context at the
/// abbreviated, wide and narrow width, then its 3 flexible day period groups,
/// of the format context alone, and its eras. Set 0 is `root`'s, and `ENTRIES` lists locales
/// as on [`dates_module`].
pub fn date_names_module(
    names_tsv: &str,
    day_periods_xml: &str,
    listing: &str,
    supplemental_xml: &str,
    likely_xml: &str,
    languages: &LanguageCodes,
    regions: &Regions,
) -> Result<String> {
    use cldr::{CONTEXTS, NameGroup, NameKind, WIDTHS};

    const GROUPS: usize = CONTEXTS.len() * WIDTHS.len();
    const KINDS: [(NameKind, &str); 3] = [
        (NameKind::Months, "MONTHS"),
        (NameKind::Days, "DAYS"),
        (NameKind::DayPeriods, "DAY_PERIODS"),
    ];
    const SET_LEN: usize = KINDS.len() * GROUPS + WIDTHS.len() + 1;

    let rows = cldr::date_name_rows(names_tsv)?;
    let rules = cldr::day_period_rules(day_periods_xml)?;
    let parents = cldr::parent_locales(supplemental_xml)?;

    // A name is looked up in the locale and its parents; where one of them
    // aliases the group instead, the lookup starts over at the locale with
    // the group it points at.
    let find = |id: &str, mut group: NameGroup, position: usize| -> Result<Option<&str>> {
        let mut current = id;
        let mut aliases = 0_usize;

        loop {
            let row = rows.get(current);

            if let Some(name) = row
                .and_then(|row| row.names.get(&group))
                .and_then(|names| names.get(position))
                .and_then(Option::as_deref)
            {
                return Ok(Some(name));
            }

            if let Some(&(context, width)) = row.and_then(|row| row.aliases.get(&group)) {
                aliases = aliases.saturating_add(1);

                if aliases > GROUPS {
                    return Err(Message::AliasLoop {
                        group,
                        id: id.to_owned(),
                    }
                    .into());
                }

                group = (group.0, context, width);
                current = id;
                continue;
            }

            if current == "root" {
                return Ok(None);
            }

            current = cldr_parent(&parents, current);
        }
    };

    let lookup = |id: &str, group: NameGroup, position: usize| -> Result<&str> {
        find(id, group, position)?.with_context(|| Message::NoDateName {
            position,
            group,
            id: id.to_owned(),
        })
    };

    // The names of the flexible day periods for each hour, exactly midnight and
    // exactly noon. One without a name is AM or PM, as all are in a language
    // without rules; midnight and noon are then the period of their hour.
    let flexible = |id: &str, width: usize| -> Result<Vec<&str>> {
        let rules = day_period_rules(&rules, id)?;
        let group = (NameKind::DayPeriods, 0, width);
        let mut out = Vec::new();

        for (hour, &period) in rules.hours.iter().enumerate() {
            out.push(match find(id, group, period)? {
                Some(name) => name,
                None => lookup(id, group, usize::from(hour >= 12))?,
            });
        }

        for (hour, period) in [(0, rules.midnight), (12, rules.noon)] {
            let name = match period {
                Some(period) => find(id, group, period)?,
                None => None,
            };

            out.extend(name.or_else(|| out.get(hour).copied()));
        }

        Ok(out)
    };

    let mut names = BTreeMap::<String, u16>::new();
    let mut groups = BTreeMap::<NameKind, Groups>::new();
    let mut flexible_groups = Groups::default();
    let mut eras = Groups::default();
    let mut sets = Vec::<Vec<u16>>::new();
    let mut set_index = BTreeMap::<Vec<u16>, u16>::new();

    let mut intern = |id: &str| -> Result<u16> {
        let mut set = Vec::new();

        for (kind, _) in KINDS {
            for context in 0..CONTEXTS.len() {
                for width in 0..WIDTHS.len() {
                    let mut group = Vec::new();

                    for position in 0..kind.required() {
                        group.push(lookup(id, (kind, context, width), position)?);
                    }

                    set.push(groups.entry(kind).or_default().intern(&mut names, &group)?);
                }
            }
        }

        for width in 0..WIDTHS.len() {
            set.push(flexible_groups.intern(&mut names, &flexible(id, width)?)?);
        }

        let era = |position| lookup(id, (NameKind::Eras, 0, 0), position);
        set.push(eras.intern(&mut names, &[era(0)?, era(1)?])?);

        let next = u16::try_from(sets.len()).context(Message::Numbering)?;

        Ok(*set_index.entry(set.clone()).or_insert_with(|| {
            sets.push(set);
            next
        }))
    };

    let locales = cldr_locale_ids(listing, &parents, likely_xml, languages, regions)?;
    let root = intern("root")?;
    let entries = locale_entries(&locales, root, &mut intern)?;

    let mut ordered = names.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|(_, index)| **index);

    let mut o = String::new();
    write_header(
        &mut o,
        &[
            &format!(
                "data/cldr/{}, data/cldr/{}, the parentLocales of data/cldr/{} and data/cldr/{}, from Unicode CLDR {} ({})",
                cldr::DATE_NAMES,
                cldr::DAY_PERIODS,
                cldr::SUPPLEMENTAL_DATA,
                cldr::LIKELY_SUBTAGS,
                cldr::VERSION,
                cldr::url()
            ),
            "filtered to the languages in data/language/iso-639-3.tab and the regions of locales",
        ],
    )?;

    writeln!(o, "pub(super) static NAMES: &str = concat!(")?;

    for (name, _) in &ordered {
        writeln!(o, "    {name:?},")?;
    }

    writeln!(o, ");")?;
    writeln!(o)?;
    writeln!(o, "pub(super) static ENDS: [u32; {}] = [", ordered.len())?;

    let mut end = 0_usize;

    for chunk in ordered.chunks(16) {
        let line = chunk
            .iter()
            .map(|(name, _)| {
                end = end.checked_add(name.len()).context(Message::Numbering)?;
                Ok(u32::try_from(end).context(Message::Numbering)?.to_string())
            })
            .collect::<Result<Vec<_>>>()?;

        writeln!(o, "    {},", line.join(", "))?;
    }

    writeln!(o, "];")?;

    for (kind, constant) in KINDS {
        writeln!(o)?;
        groups
            .remove(&kind)
            .unwrap_or_default()
            .write(&mut o, constant, kind.required())?;
    }

    writeln!(o)?;
    flexible_groups.write(&mut o, "FLEXIBLE_DAY_PERIODS", 26)?;
    writeln!(o)?;
    eras.write(&mut o, "ERAS", NameKind::Eras.len())?;

    writeln!(o)?;
    writeln!(
        o,
        "pub(super) static SETS: [[u16; {SET_LEN}]; {}] = [",
        sets.len()
    )?;

    for set in &sets {
        writeln!(o, "    {set:?},")?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;
    write_locale_entries(&mut o, &entries)?;
    Ok(o)
}

/// The distinct groups of names of a generated table, as indexes into its
/// names.
#[derive(Default)]
struct Groups {
    list: Vec<Vec<u16>>,
    index: BTreeMap<Vec<u16>, u16>,
}

impl Groups {
    /// The number of the group of `group`'s names, numbering any new one.
    fn intern(&mut self, names: &mut BTreeMap<String, u16>, group: &[&str]) -> Result<u16> {
        let mut indexes = Vec::new();

        for &name in group {
            let next = u16::try_from(names.len()).context(Message::Numbering)?;
            indexes.push(*names.entry(name.to_owned()).or_insert(next));
        }

        let next = u16::try_from(self.list.len()).context(Message::Numbering)?;

        Ok(*self.index.entry(indexes.clone()).or_insert_with(|| {
            self.list.push(indexes);
            next
        }))
    }

    /// Write the groups, each of `len` names, as a static.
    fn write(&self, o: &mut String, constant: &str, len: usize) -> Result<()> {
        writeln!(
            o,
            "pub(super) static {constant}: [[u16; {len}]; {}] = [",
            self.list.len()
        )?;

        for group in &self.list {
            writeln!(o, "    {group:?},")?;
        }

        writeln!(o, "];")?;
        Ok(())
    }
}

/// The day period rules of `id`: its own, else those of the locale with its
/// last subtag removed, as rules are not inherited through `parentLocales`.
fn day_period_rules<'a>(
    rules: &'a BTreeMap<String, DayPeriodRules>,
    id: &str,
) -> Result<&'a DayPeriodRules> {
    let mut current = id;

    loop {
        if let Some(rules) = rules.get(current) {
            return Ok(rules);
        }

        let Some((parent, _)) = current.rsplit_once('_') else {
            break;
        };

        current = parent;
    }

    rules
        .get("root")
        .context(Message::DayPeriodRulesWithoutRoot)
}

/// A language, script and region of the dates tables, with an empty string
/// for a script or region that is not given.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct LocaleKey {
    language: String,
    script: String,
    region: String,
}

/// The CLDR locales the dates tables are made from.
struct LocaleIds {
    /// The CLDR locale each key takes its data from.
    ids: BTreeMap<LocaleKey, String>,
    /// The script a language and region imply, as described on
    /// [`dates_module`].
    implied: BTreeMap<(String, String), String>,
}

/// Find the CLDR locales, as described on [`dates_module`].
fn cldr_locale_ids(
    listing: &str,
    parents: &BTreeMap<String, String>,
    likely_xml: &str,
    languages: &LanguageCodes,
    regions: &Regions,
) -> Result<LocaleIds> {
    let parse = |id: &str| -> Option<LocaleKey> {
        let mut parts = id.split('_');
        let language = languages.resolve(parts.next()?)?;
        let rest = parts.collect::<Vec<_>>();

        let (script, rest) = match rest.split_first() {
            Some((first, tail)) if first.len() == 4 => (*first, tail),
            _ => ("", rest.as_slice()),
        };

        let region = match rest {
            [] => "",
            [region] if regions.contains_key(*region) => region,
            _ => return None,
        };

        Some(LocaleKey {
            language: language.to_owned(),
            script: script.to_owned(),
            region: region.to_owned(),
        })
    };

    let mut ids = BTreeMap::new();

    for line in listing.lines() {
        let id = line.trim();

        if id.is_empty() || id.starts_with('#') || id == "root" {
            continue;
        }

        if let Some(key) = parse(id)
            && ids.insert(key, id.to_owned()).is_some()
        {
            return Err(Message::SameLocale(id.to_owned()).into());
        }
    }

    let likely = cldr::likely_scripts(likely_xml)?;
    let mut scripted = BTreeMap::<(String, String), Vec<(&LocaleKey, &String)>>::new();

    for (key, id) in &ids {
        if key.script.is_empty() || key.region.is_empty() {
            continue;
        }

        scripted
            .entry((key.language.clone(), key.region.clone()))
            .or_default()
            .push((key, id));
    }

    let mut implied = BTreeMap::new();

    for ((language, region), locales) in scripted {
        let plain = LocaleKey {
            language: language.clone(),
            script: String::new(),
            region: region.clone(),
        };

        if ids.contains_key(&plain) {
            continue;
        }

        let key = match locales.as_slice() {
            [(key, _)] => key,
            locales => locales
                .iter()
                .find(|(_, id)| is_likely_script(&likely, id))
                .map(|(key, _)| key)
                .with_context(|| {
                    let ids = locales.iter().map(|(_, id)| id.as_str());
                    Message::NoLikelyLocale(ids.collect::<Vec<_>>().join(", "))
                })?,
        };

        implied.insert((language, region), key.script.clone());
    }

    // A language in a script it is not usually written in inherits from root,
    // not from the language, even where CLDR has no locale for it.
    for (id, parent) in parents {
        if parent == "root"
            && let Some(key) = parse(id)
            && !key.script.is_empty()
        {
            ids.entry(key).or_insert_with(|| id.clone());
        }
    }

    Ok(LocaleIds { ids, implied })
}

/// Whether the script of `id`, an `ll_Ssss_TT` locale, is the likely one of
/// `ll_TT`, or of `ll` where that has none of its own.
fn is_likely_script(likely: &BTreeMap<String, String>, id: &str) -> bool {
    let mut parts = id.split('_');

    let (Some(language), Some(script), Some(territory)) =
        (parts.next(), parts.next(), parts.next())
    else {
        return false;
    };

    likely
        .get(&format!("{language}_{territory}"))
        .or_else(|| likely.get(language))
        .is_some_and(|likely| likely == script)
}

fn cldr_parent<'a>(parents: &'a BTreeMap<String, String>, id: &'a str) -> &'a str {
    match parents.get(id) {
        Some(parent) => parent,
        None => id.rsplit_once('_').map_or("root", |(rest, _)| rest),
    }
}

/// The entries of a table of sets, `set` giving the set of a CLDR locale,
/// sorted. A locale is left out where a lookup without it finds the same set.
fn locale_entries(
    locales: &LocaleIds,
    root: u16,
    mut set: impl FnMut(&str) -> Result<u16>,
) -> Result<BTreeMap<&LocaleKey, u16>> {
    let mut languages = BTreeMap::<(&str, &str), u16>::new();
    let mut entries = BTreeMap::new();

    for (key, id) in &locales.ids {
        if !key.region.is_empty() {
            continue;
        }

        let set = set(id)?;
        languages.insert((&key.language, &key.script), set);

        // One with a script is always listed, or a lookup could go on to a
        // region's entry that is in another script.
        if !key.script.is_empty() || set != root {
            entries.insert(key, set);
        }
    }

    for (key, id) in &locales.ids {
        if key.region.is_empty() {
            continue;
        }

        let set = set(id)?;

        let fallback = languages
            .get(&(key.language.as_str(), key.script.as_str()))
            .copied()
            .or_else(|| key.script.is_empty().then_some(root));

        if fallback != Some(set) {
            entries.insert(key, set);
        }
    }

    Ok(entries)
}

fn padded(code: &str, len: usize) -> String {
    let zeros = len.saturating_sub(code.len());
    format!("{code}{}", "\0".repeat(zeros))
}

fn code_bytes(code: &str, len: usize) -> String {
    if code.is_empty() {
        format!("[0; {len}]")
    } else {
        format!("*b{:?}", padded(code, len))
    }
}

fn write_locale_entries(o: &mut String, entries: &BTreeMap<&LocaleKey, u16>) -> Result<()> {
    writeln!(
        o,
        "pub(super) static ENTRIES: [crate::dates::Entry; {}] = [",
        entries.len()
    )?;

    for (key, set) in entries {
        writeln!(
            o,
            "    (*b{:?}, {}, {}, {set}),",
            key.language,
            code_bytes(&key.script, 4),
            code_bytes(&key.region, 3)
        )?;
    }

    writeln!(o, "];")?;
    writeln!(o)?;

    let by_tag = entries
        .keys()
        .enumerate()
        .map(|(i, key)| {
            let script = padded(&key.script, 4);
            let region = padded(&key.region, 3);
            Ok((index::code(&[&key.language, &script, &region])?, i))
        })
        .collect::<Result<Vec<_>>>()?;

    index::write(o, "BY_TAG", &by_tag)?;
    Ok(())
}

fn write_header(out: &mut String, sources: &[&str]) -> Result<()> {
    writeln!(
        out,
        "// @generated by `cargo run -p tools`; do not edit by hand."
    )?;

    for source in sources {
        writeln!(out, "// Source: {source}")?;
    }

    writeln!(out)?;
    Ok(())
}

fn optional(value: Option<&str>) -> String {
    match value {
        Some(value) => format!("Some({value:?})"),
        None => String::from("None"),
    }
}

#[cfg(test)]
#[allow(clippy::arithmetic_side_effects, clippy::string_slice)]
mod tests {
    use std::collections::BTreeSet;

    #[test]
    fn flags() {
        let countries = ["GB", "MX", "SE", "US"].map(str::to_owned).into();
        let scripts = BTreeSet::from(["Hant".to_owned()]);
        let mut regions = fixture_regions();
        regions.insert("MX".to_owned(), "Mexico".to_owned());

        let tab = include_str!("../../data/language/iso-639-3.tab");
        let tab = tab
            .lines()
            .filter(|line| {
                ["Id", "eng", "epo", "spa", "swe", "und", "zho"]
                    .contains(&line.split('\t').next().unwrap())
            })
            .collect::<Vec<_>>()
            .join("\n");
        let languages = super::language_codes(&tab).unwrap();

        let likely = r#"<supplementalData><likelySubtags>
            <likelySubtag from="en" to="en_Latn_US"/>
            <likelySubtag from="eo" to="eo_Latn_001"/>
            <likelySubtag from="es" to="es_Latn_MX"/>
            <likelySubtag from="sv" to="sv_Latn_SE"/>
            <likelySubtag from="zh" to="zh_Hans_GB"/>
        </likelySubtags></supplementalData>"#;
        let supplemental = r#"<supplementalData><territoryInfo>
            <territory type="GB" population="100">
                <languagePopulation type="en" populationPercent="99" officialStatus="official"/>
                <languagePopulation type="es" populationPercent="1"/>
            </territory>
            <territory type="IC" population="1000">
                <languagePopulation type="es" populationPercent="99" officialStatus="official"/>
            </territory>
            <territory type="US" population="10">
                <languagePopulation type="en" populationPercent="99" officialStatus="official"/>
                <languagePopulation type="es" populationPercent="9" officialStatus="official"/>
            </territory>
        </territoryInfo></supplementalData>"#;

        let codes = super::FlagCodes {
            languages,
            scripts,
            regions,
            countries,
        };
        let module = |rows: &str| super::flag_module(&format!("locale,flags\n{rows}"), &codes);
        let seed = |rows: &str| {
            super::seed_flags(
                &format!("locale,flags\n{rows}"),
                supplemental,
                likely,
                &codes,
            )
        };

        // What is missing is added last, so `en` and `sv` keep their order.
        let (seeded, added) =
            seed("en,GB\neo,SE GB\nes-419,MX\nsv,GB SE\nund-XK,XK\nzh-Hant-419,MX\n").unwrap();
        assert_eq!(
            seeded,
            "locale,flags\nen,GB US\neo,SE GB\nes,MX US\nes-419,MX\nsv,GB SE\nund-XK,XK\nzh,GB\nzh-Hant-419,MX\n"
        );
        let rows = seeded.strip_prefix("locale,flags\n").unwrap();
        assert_eq!(
            added,
            [
                ("en", vec!["US"]),
                ("es", vec!["MX", "US"]),
                ("zh", vec!["GB"])
            ]
            .map(|(locale, flags)| (
                locale.to_owned(),
                flags.into_iter().map(str::to_owned).collect::<Vec<_>>()
            ))
        );
        assert_eq!(seed(rows).unwrap(), (seeded.clone(), Vec::new()));
        assert_eq!(
            seed("").unwrap_err().to_string(),
            "CLDR has no country for eo, so add it to locale-flags.csv by hand"
        );

        // Comments, empty lines and the order of rows are kept.
        let (seeded, _) = super::seed_flags(
            "# First, a comment\nlocale,flags\n# Swedish, first\nsv,GB\n\n# en,SE\nen,GB  \neo,SE\n# Last",
            supplemental,
            likely,
            &codes,
        )
        .unwrap();
        assert_eq!(
            seeded,
            "# First, a comment\nlocale,flags\n# Swedish, first\nsv,GB SE\n\n# en,SE\nen,GB US\neo,SE\nes,MX US\nzh,GB\n# Last\n"
        );

        // A new first row goes after the header.
        let (seeded, _) = seed("# Esperanto\neo,SE\n").unwrap();
        assert!(seeded.starts_with("locale,flags\nen,US GB\n# Esperanto\neo,SE\n"));

        assert_eq!(
            super::flag_module(
                &format!("# A comment\nlocale,flags\n# Another, with a comma\n{rows}"),
                &codes
            )
            .unwrap(),
            module(rows).unwrap()
        );

        let found = module(rows).unwrap();

        let entries = found
            .lines()
            .filter(|line| line.starts_with("    Row {"))
            .map(str::trim)
            .collect::<Vec<_>>();

        assert_eq!(
            entries,
            [
                r#"Row { language: "eng", script: "", region: "", flags: &["GB", "US"] },"#,
                r#"Row { language: "epo", script: "", region: "", flags: &["SE", "GB"] },"#,
                r#"Row { language: "spa", script: "", region: "", flags: &["MX", "US"] },"#,
                r#"Row { language: "spa", script: "", region: "419", flags: &["MX"] },"#,
                r#"Row { language: "swe", script: "", region: "", flags: &["GB", "SE"] },"#,
                r#"Row { language: "und", script: "", region: "XK", flags: &["XK"] },"#,
                r#"Row { language: "zho", script: "", region: "", flags: &["GB"] },"#,
                r#"Row { language: "zho", script: "Hant", region: "419", flags: &["MX"] },"#,
            ]
        );
        assert!(
            found.contains("    \"GB\",\n    \"MX\",\n    \"SE\",\n    \"US\",\n    \"XK\",\n];")
        );

        for (rows, error) in [
            ("en,", "locale-flags.csv gives en no flags"),
            ("en,US US", "locale-flags.csv gives en the flag of US twice"),
            (
                "en,419",
                "locale-flags.csv gives en the flag of \"419\", which is not a region of 2 letters in the vendored CLDR data",
            ),
            (
                "en,us",
                "locale-flags.csv gives en the flag of \"us\", which is not a region of 2 letters in the vendored CLDR data",
            ),
            ("en,US\neng,GB", "eng names the same locale as another"),
            (
                "en,US",
                "locale-flags.csv has no flags for eo; add them with `cargo run -p tools -- seed-flags`",
            ),
        ] {
            assert_eq!(module(rows).unwrap_err().to_string(), error);
        }

        // Of a country, out of order, and of unknown parts.
        for locale in ["en-GB", "es-419-Hant", "zz", "en-Abcd", "en-999", "", "en-"] {
            assert_eq!(
                module(&format!("{locale},GB\n")).unwrap_err().to_string(),
                format!(
                    "locale-flags.csv has {locale:?}, which is not a known locale without a country"
                )
            );
        }
    }

    fn fixture(path: &str) -> &'static str {
        match path {
            crate::cldr::REGION_VALIDITY => {
                include_str!("../fixtures/cldr/common/validity/region.xml")
            }
            crate::cldr::SUPPLEMENTAL_DATA => {
                include_str!("../fixtures/cldr/common/supplemental/supplementalData.xml")
            }
            crate::cldr::LIKELY_SUBTAGS => {
                include_str!("../fixtures/cldr/common/supplemental/likelySubtags.xml")
            }
            crate::cldr::DAY_PERIODS => {
                include_str!("../fixtures/cldr/common/supplemental/dayPeriods.xml")
            }
            crate::cldr::ENGLISH => include_str!("../fixtures/cldr/common/main/en.xml"),
            crate::cldr::MAIN_LOCALES => include_str!("../fixtures/cldr/main-locales.txt"),
            crate::cldr::DATE_PATTERNS => include_str!("../fixtures/cldr/date-patterns.tsv"),
            crate::cldr::DATE_NAMES => include_str!("../fixtures/cldr/date-names.tsv"),
            path => panic!("no fixture for {path}"),
        }
    }

    fn fixture_countries() -> Vec<crate::cldr::Country> {
        crate::cldr::countries(
            fixture(crate::cldr::REGION_VALIDITY),
            fixture(crate::cldr::SUPPLEMENTAL_DATA),
            fixture(crate::cldr::ENGLISH),
        )
        .unwrap()
    }

    fn fixture_regions() -> super::Regions {
        crate::cldr::regions(
            fixture(crate::cldr::REGION_VALIDITY),
            fixture(crate::cldr::ENGLISH),
        )
        .unwrap()
    }

    /// The regular regions and macro-regions, countries or not.
    #[test]
    fn regions_from_cldr() {
        let regions = fixture_regions();

        for code in ["001", "419", "EU", "US", "XK"] {
            assert!(regions.contains_key(code), "{code}");
        }

        for code in ["AN", "XA", "XC", "ZZ"] {
            assert!(!regions.contains_key(code), "{code}");
        }

        let module = super::region_module(&regions).unwrap();
        assert!(module.contains("Row { code: \"419\", name: \"Latin America\" },"));
        assert_eq!(module.matches("Row {").count(), regions.len());
    }

    /// Regular regions with an alpha-3 and an ISO numeric code are countries;
    /// `AC` and `IC` (no numeric code) and `XK` (user-assigned 983) are not.
    #[test]
    fn countries_from_cldr() {
        let countries = fixture_countries();

        let codes = countries
            .iter()
            .map(|c| c.alpha2.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            codes,
            [
                "AD", "AQ", "BA", "CI", "DE", "FR", "GB", "JP", "NG", "SE", "US"
            ]
        );

        let find = |code: &str| countries.iter().find(|c| c.alpha2 == code).unwrap();

        let ba = find("BA");
        assert_eq!(ba.name, "Bosnia & Herzegovina");
        assert_eq!(ba.alpha3, "BIH");
        assert_eq!(ba.numeric, 70);
        assert_eq!(ba.region.as_ref().unwrap().name, "Europe");
        assert_eq!(ba.sub_region.as_ref().unwrap().code, 39);

        // Grouping containment (Sub-Saharan Africa, 202) is not the M49 tree.
        let ng = find("NG");
        assert_eq!(ng.region.as_ref().unwrap().code, 2);
        assert_eq!(ng.sub_region.as_ref().unwrap().name, "Western Africa");

        // Antarctica sits under Outlying Oceania (QO), which is not M49.
        let aq = find("AQ");
        assert_eq!(aq.region, None);
        assert_eq!(aq.sub_region, None);

        assert_eq!(find("US").name, "United States");
    }

    /// The `alt` forms other than `stand-alone` and the private use codes are
    /// left out.
    #[test]
    fn scripts_from_cldr() {
        let scripts = crate::cldr::scripts(fixture(crate::cldr::ENGLISH)).unwrap();

        let scripts = scripts
            .iter()
            .map(|s| (s.code.as_str(), s.name.as_str(), s.qualifier.as_str()))
            .collect::<Vec<_>>();

        assert_eq!(
            scripts,
            [
                ("Arab", "Arabic", "Arabic"),
                ("Hant", "Traditional Han", "Traditional"),
                ("Latn", "Latin", "Latin"),
            ]
        );
    }

    fn languages() -> super::LanguageCodes {
        super::language_codes(include_str!("../../data/language/iso-639-3.tab")).unwrap()
    }

    /// The text of `const fn {name}` in a generated module.
    fn function<'a>(module: &'a str, name: &str) -> &'a str {
        let start = module.find(&format!("fn {name}(")).unwrap();
        let end = start + module[start..].find("\n}\n").unwrap();
        &module[start..end]
    }

    /// Countries equal to the world value fall to the `_` arm; non-country
    /// keys (`AF`, `AN`, `XK`, `AC`, `419`, `en_001`) and `alt` variants are
    /// skipped; a locale key is kept only where it differs from its country.
    #[test]
    fn defaults_from_cldr() {
        let module = super::defaults_module(
            fixture(crate::cldr::SUPPLEMENTAL_DATA),
            fixture(crate::cldr::LIKELY_SUBTAGS),
            fixture(crate::cldr::MAIN_LOCALES),
            &languages(),
            &fixture_regions(),
        )
        .unwrap();

        let first_day = function(&module, "first_day");
        assert!(first_day.contains("b\"JP\" | b\"US\" => Weekday::Sunday,"));
        assert!(first_day.contains("_ => Weekday::Monday,"));
        assert!(!first_day.contains("GB") && !first_day.contains("AF"));

        let min_days = function(&module, "min_days");
        assert!(min_days.contains("b\"AD\" | b\"DE\" | b\"FR\" | b\"GB\" | b\"SE\" => 4,"));
        assert!(!min_days.contains("AN"));

        assert!(function(&module, "weekend_start").contains("_ => Weekday::Saturday,"));
        assert!(function(&module, "weekend_end").contains("_ => Weekday::Sunday,"));

        let hour_cycle = function(&module, "hour_cycle");
        assert!(hour_cycle.contains("b\"US\" => HourCycle::H12,"));
        assert!(hour_cycle.contains("_ => HourCycle::H23,"));
        assert!(hour_cycle.contains("419"), "a region that is not a country");

        let system = function(&module, "measurement_system");
        assert!(system.contains("b\"US\" => MeasurementSystem::Us,"));
        assert!(system.contains("b\"GB\" => MeasurementSystem::Uk,"));
        assert!(system.contains("_ => MeasurementSystem::Metric,"));

        // Fixture regions only: LR, MM and BZ are not among them.
        let temperature = function(&module, "temperature_system");
        assert!(temperature.contains("b\"US\" => MeasurementSystem::Us,"));
        assert!(temperature.contains("b\"GB\" => MeasurementSystem::Uk,"));
        assert!(!temperature.contains("LR") && !temperature.contains("MM"));

        let paper = function(&module, "paper_size");
        assert!(paper.contains("b\"US\" => PaperSize::UsLetter,"));
        assert!(paper.contains("_ => PaperSize::A4,"));

        let locale = function(&module, "locale_hour_cycle");
        assert!(locale.contains("(b\"eng\", b\"US\") => Some(HourCycle::H23),"));
        assert!(locale.contains("(b\"swe\", b\"SE\") => Some(HourCycle::H12),"));
        assert!(!locale.contains("deu"), "de_DE matches DE");

        // en is likely en_US, whose own is H23 as that of the world is, and
        // en_Shaw es_419, for want of another region with H12.
        let likely = function(&module, "likely_hour_cycle");
        assert!(likely.contains("(b\"eng\", b\"Shaw\") => Some(HourCycle::H12),"));
        assert!(!likely.contains("(b\"eng\", _)"));
        assert!(likely.contains("(b\"swe\", _) => Some(HourCycle::H12),"));
        assert!(!likely.contains("deu"), "not in the fixture");
        assert!(!likely.contains("tpi"), "has no locale");
    }

    #[test]
    fn locales_from_cldr() {
        let languages = languages();
        let module = super::locale_module(
            fixture(crate::cldr::MAIN_LOCALES),
            &languages,
            &fixture_regions(),
        )
        .unwrap();

        let entries = module
            .lines()
            .filter(|line| line.trim_start().starts_with("Row {"))
            .map(str::trim)
            .collect::<Vec<_>>();

        let expected = [
            ("bos", "BA"),
            ("cat", "AD"),
            ("deu", "DE"),
            ("eng", "001"),
            ("eng", "150"),
            ("eng", "GB"),
            ("eng", "US"),
            ("fra", "CI"),
            ("fra", "FR"),
            ("hau", "NG"),
            ("jpn", "JP"),
            ("pan", "GB"),
            ("spa", "419"),
            ("sqi", "XK"),
            ("srp", "BA"),
            ("swe", "SE"),
            ("zho", "GB"),
        ]
        .map(|(l, r)| format!("Row {{ language: {l:?}, region: {r:?} }},"));

        assert_eq!(entries, expected);
    }

    #[test]
    fn dates_from_cldr() {
        let module = super::dates_module(
            fixture(crate::cldr::DATE_PATTERNS),
            fixture(crate::cldr::MAIN_LOCALES),
            fixture(crate::cldr::SUPPLEMENTAL_DATA),
            fixture(crate::cldr::LIKELY_SUBTAGS),
            &languages(),
            &fixture_regions(),
        )
        .unwrap();

        let entries = module
            .lines()
            .filter(|line| line.starts_with("    (*b"))
            .map(str::trim)
            .collect::<Vec<_>>();

        // Sets are numbered in order of first use, root being 0. en_US is en
        // and de_DE is de, so neither is listed; en_GB inherits en_001's
        // through parentLocales and sv_SE (there is no sv in the listing)
        // sv's. Entries with a script are listed even with root's set, unless
        // the language and script alone have it. yue_Hant comes from
        // parentLocales alone.
        assert_eq!(
            entries,
            [
                "(*b\"deu\", [0; 4], [0; 3], 1),",
                "(*b\"eng\", [0; 4], [0; 3], 2),",
                "(*b\"eng\", [0; 4], *b\"001\", 3),",
                "(*b\"eng\", [0; 4], *b\"GB\\0\", 3),",
                "(*b\"pan\", *b\"Arab\", *b\"GB\\0\", 4),",
                "(*b\"srp\", *b\"Cyrl\", *b\"BA\\0\", 0),",
                "(*b\"srp\", *b\"Latn\", *b\"BA\\0\", 0),",
                "(*b\"swe\", [0; 4], *b\"SE\\0\", 5),",
                "(*b\"yue\", *b\"Hant\", [0; 3], 0),",
                "(*b\"zho\", *b\"Hans\", *b\"GB\\0\", 0),",
                "(*b\"zho\", *b\"Hant\", *b\"GB\\0\", 0),",
                // SCRIPTS: the only one for pa_GB, that of sr for sr_BA,
                // which has two and no likely one of its own, and that of
                // zh_GB, not of zh.
                "(*b\"pan\", *b\"GB\\0\", *b\"Arab\"),",
                "(*b\"srp\", *b\"BA\\0\", *b\"Cyrl\"),",
                "(*b\"zho\", *b\"GB\\0\", *b\"Hant\"),",
            ]
        );

        assert!(module.contains("PATTERNS: [&str; "));
        assert!(module.contains("\"dd.MM.yy\","));
        assert!(module.contains("\"'kl'. HH:mm:ss zzzz\","));
        assert_eq!(module.matches("\"HH:mm\",").count(), 1, "deduplicated");
    }

    #[test]
    fn unsettled_scripts_are_an_error() {
        let result = super::dates_module(
            fixture(crate::cldr::DATE_PATTERNS),
            fixture(crate::cldr::MAIN_LOCALES),
            fixture(crate::cldr::SUPPLEMENTAL_DATA),
            r#"<likelySubtags><likelySubtag from="sr" to="sr_Cyrl_RS"/></likelySubtags>"#,
            &languages(),
            &fixture_regions(),
        );

        assert_eq!(
            result.unwrap_err().to_string(),
            "likelySubtags.xml settles on none of zh_Hans_GB, zh_Hant_GB"
        );
    }

    #[test]
    fn date_names_from_cldr() {
        let module = super::date_names_module(
            fixture(crate::cldr::DATE_NAMES),
            fixture(crate::cldr::DAY_PERIODS),
            fixture(crate::cldr::MAIN_LOCALES),
            fixture(crate::cldr::SUPPLEMENTAL_DATA),
            fixture(crate::cldr::LIKELY_SUBTAGS),
            &languages(),
            &fixture_regions(),
        )
        .unwrap();

        let entries = module
            .lines()
            .filter(|line| line.starts_with("    (*b"))
            .map(str::trim)
            .collect::<Vec<_>>();

        // en_US is en and de_DE is de; en_GB takes en_001's AM/PM through
        // parentLocales, sv_SE has a month of its own and pa_Arab_GB none.
        assert_eq!(
            entries,
            [
                "(*b\"deu\", [0; 4], [0; 3], 1),",
                "(*b\"eng\", [0; 4], [0; 3], 2),",
                "(*b\"eng\", [0; 4], *b\"001\", 3),",
                "(*b\"eng\", [0; 4], *b\"GB\\0\", 3),",
                "(*b\"pan\", *b\"Arab\", *b\"GB\\0\", 0),",
                "(*b\"srp\", *b\"Cyrl\", *b\"BA\\0\", 0),",
                "(*b\"srp\", *b\"Latn\", *b\"BA\\0\", 0),",
                "(*b\"swe\", [0; 4], *b\"SE\\0\", 4),",
                "(*b\"yue\", *b\"Hant\", [0; 3], 0),",
                "(*b\"zho\", *b\"Hans\", *b\"GB\\0\", 0),",
                "(*b\"zho\", *b\"Hant\", *b\"GB\\0\", 0),",
            ]
        );

        let names = module
            .lines()
            .skip_while(|line| !line.starts_with("pub(super) static NAMES"))
            .skip(1)
            .take_while(|line| *line != ");")
            .map(|line| line.trim().trim_end_matches(','))
            .collect::<Vec<_>>();

        let index = |name: &str| {
            names
                .iter()
                .position(|n| *n == format!("{name:?}"))
                .unwrap_or_else(|| panic!("{name} is not in NAMES"))
        };

        let sets = |constant: &str| {
            module
                .lines()
                .skip_while(|line| !line.starts_with(&format!("pub(super) static {constant}:")))
                .skip(1)
                .take_while(|line| *line != "];")
                .map(|line| line.trim().to_owned())
                .collect::<Vec<_>>()
        };

        // root's months: wide M01..M12, abbreviated aliased to wide in both
        // contexts, narrow 1..12 in both.
        let months = sets("MONTHS");
        let m01 = index("M01");
        let one = index("1");
        assert_eq!(
            months[0],
            format!("{:?},", (m01..m01 + 12).collect::<Vec<_>>())
        );
        assert_eq!(
            months[1],
            format!("{:?},", (one..one + 12).collect::<Vec<_>>())
        );
        assert_eq!(
            sets("SETS")[0].split(", ").take(6).collect::<Vec<_>>(),
            ["[0", "0", "1", "0", "0", "1"]
        );

        // de's stand-alone abbreviated names, and the alias of its format
        // abbreviated ones to its own wide names, not root's.
        let de = sets("SETS")[1].clone();
        let de = de
            .trim_matches(|c| c == '[' || c == ']' || c == ',')
            .split(", ")
            .collect::<Vec<_>>();
        let januar = index("Januar");
        assert_eq!(
            months[de[0].parse::<usize>().unwrap()],
            months[de[1].parse::<usize>().unwrap()]
        );
        assert!(months[de[0].parse::<usize>().unwrap()].starts_with(&format!("[{januar}, ")));
        assert!(
            months[de[3].parse::<usize>().unwrap()].starts_with(&format!("[{}, ", index("Jan")))
        );

        // sv_SE inherits all but January from root.
        assert!(months.contains(&format!(
                "{:?},",
                [index("januari")]
                    .into_iter()
                    .chain(m01 + 1..m01 + 12)
                    .collect::<Vec<_>>()
            )));
        assert_eq!(module.matches("\"PM\",").count(), 1, "deduplicated");

        // de gives the name of one era, and inherits the other.
        let eras = sets("ERAS");
        let era = |set: usize| {
            let set = sets("SETS")[set].clone();
            let group = set.trim_end_matches("],").rsplit(", ").next().unwrap();
            eras[group.parse::<usize>().unwrap()].clone()
        };
        assert_eq!(era(0), format!("{:?},", [index("BCE"), index("CE")]));
        assert_eq!(era(1), format!("{:?},", [index("BCE"), index("n. Chr.")]));

        // The abbreviated flexible day periods, after the 18 other groups.
        // en's rules name night1 and midnight, which have no name, so those are
        // AM and PM; de has no rules, so all are root's.
        let periods = sets("FLEXIBLE_DAY_PERIODS");
        let period = |set: usize| {
            let set = sets("SETS")[set].clone();
            let group = set.split(", ").nth(18).unwrap().parse::<usize>();
            periods[group.unwrap()].clone()
        };
        let (am, pm) = (index("AM"), index("PM"));
        let hours = |parts: &[(usize, usize)], midnight, noon| {
            let mut names = Vec::new();

            for &(name, count) in parts {
                names.extend(std::iter::repeat_n(name, count));
            }

            names.extend([midnight, noon]);
            format!("{names:?},")
        };

        let morning = index("in the morning");
        let afternoon = index("in the afternoon");
        let evening = index("in the evening");
        assert_eq!(period(0), hours(&[(am, 12), (pm, 12)], am, pm));
        assert_eq!(period(1), period(0));
        assert_eq!(
            period(2),
            hours(
                &[(am, 6), (morning, 6), (afternoon, 6), (evening, 3), (pm, 3)],
                am,
                index("noon")
            )
        );
    }

    #[test]
    fn day_period_rules_are_those_of_the_language() {
        let rules = crate::cldr::day_period_rules(fixture(crate::cldr::DAY_PERIODS)).unwrap();
        let find = |id| super::day_period_rules(&rules, id).unwrap();

        // Not those of its parent in parentLocales, which is root.
        assert_eq!(find("en_Shaw_GB"), &rules["en"]);
        assert_eq!(find("de_DE"), &rules["root"]);
    }

    #[test]
    fn duplicate_language_codes_are_rejected() {
        let header = "Id\tPart2b\tPart2t\tPart1\tScope\tLanguage_Type\tRef_Name\tComment\n";
        let tab = |rows: &str| format!("{header}{rows}");

        let ids = tab("aaa\t\t\t\tI\tL\tOne\t\naaa\t\t\t\tI\tL\tTwo\t\n");
        assert!(super::validate_languages(&ids).is_err());

        let part1 = tab("aaa\t\t\taa\tI\tL\tOne\t\nbbb\t\t\taa\tI\tL\tTwo\t\n");
        assert!(super::validate_languages(&part1).is_err());
    }

    #[test]
    fn duplicate_alpha3_codes_are_rejected() {
        let mut countries = fixture_countries();
        countries.extend(countries.first().cloned());

        assert!(super::country_module(&countries).is_err());
    }
}

//! The Unicode CLDR release koine's country and locale tables come from: what
//! is vendored out of it, and reading those files.
//!
//! Only the handful of files the tables need are vendored, under `data/cldr/`
//! at the same paths they have in the release, plus the release's license:
//!
//! * `common/validity/region.xml`: which region codes are regular, and which
//!   are macro-regions, private use, deprecated or special.
//! * `common/supplemental/supplementalData.xml`: the alpha-3 and numeric code
//!   of each region (`codeMappings`) and the UN M49 containment tree
//!   (`territoryContainment`), and the week and hour cycle conventions of
//!   each territory (`weekData`, `timeData`, `measurementData`), and the
//!   territories each language is official in (`territoryInfo`).
//! * `common/supplemental/likelySubtags.xml`: the script a language is most
//!   likely written in, by itself and in a country, and the region it is most
//!   likely from.
//! * `common/supplemental/dayPeriods.xml`: which hours each language's day
//!   periods, such as "in the morning", cover.
//! * `common/main/en.xml`: the English names of countries, regions and
//!   scripts.
//! * `date-patterns.tsv`: the gregorian date and time patterns of each locale
//!   in `common/main`, taken from the files of the release (see
//!   [`DatePatterns`]). Like the listing below, it is a digest, not a file of
//!   the release.
//! * `date-names.tsv`: the gregorian month, weekday, day period and era names of
//!   each locale in `common/main`, and the aliases `root` gives between their
//!   contexts and widths (see [`DateNames`]). It is a digest too.
//! * `main-locales.txt`: the names of the locales in `common/main`, one per
//!   line. It is the release's file listing, not a file of the release:
//!   the locale table needs the names alone, not the 1000-odd files.
//!
//! Since release 49 `cldr-common` leaves out the locales of `common/main`
//! below Basic coverage. `cldr-exemplars-delta` has every file of
//! `cldr-common` and those locales too, but adds the 1500-odd of the
//! repository's `exemplars/main` to the same directory, with nothing in the
//! files to tell them apart. The files are therefore taken from that archive,
//! and the names of the locales from `common/main` of the release's git tag.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read as _};

use because::Context;
use quick_xml::XmlVersion;
use quick_xml::events::Event;
use serde::Deserialize;

use crate::error::{Message, Result};

/// The pinned CLDR release. Bumping it is: change this, run
/// `cargo run -p tools -- download-cldr`, regenerate, review the diff.
pub const VERSION: &str = "49";

/// Where the pinned release is downloaded from.
pub fn url() -> String {
    format!("https://unicode.org/Public/cldr/{VERSION}/cldr-exemplars-delta-{VERSION}.zip")
}

/// Where the listing of `common/main` in the pinned release is downloaded
/// from.
pub fn main_url() -> String {
    let tag = VERSION.replace('.', "-");
    format!("https://api.github.com/repos/unicode-org/cldr/git/trees/release-{tag}:{MAIN}")
}

/// The files vendored verbatim, by their path in the release.
pub const VENDORED: &[&str] = &[
    REGION_VALIDITY,
    SUPPLEMENTAL_DATA,
    LIKELY_SUBTAGS,
    DAY_PERIODS,
    ENGLISH,
];

pub const REGION_VALIDITY: &str = "common/validity/region.xml";
pub const SUPPLEMENTAL_DATA: &str = "common/supplemental/supplementalData.xml";
pub const LIKELY_SUBTAGS: &str = "common/supplemental/likelySubtags.xml";
pub const DAY_PERIODS: &str = "common/supplemental/dayPeriods.xml";
pub const ENGLISH: &str = "common/main/en.xml";

const MAIN: &str = "common/main";

/// The listing of `common/main`, written by the download.
pub const MAIN_LOCALES: &str = "main-locales.txt";

/// The date and time patterns of each locale, written by the download.
pub const DATE_PATTERNS: &str = "date-patterns.tsv";

/// The month, weekday, day period and era names of each locale, written by the
/// download.
pub const DATE_NAMES: &str = "date-names.tsv";

/// The vendored copy of the release's license (Unicode-3.0).
pub const LICENSE: &str = "LICENSE";

/// The version the vendored files were taken from.
pub const VERSION_FILE: &str = "VERSION";

/// Names the release's license file may have at its root.
const LICENSE_NAMES: &[&str] = &[
    "unicode-license.txt",
    "LICENSE",
    "LICENSE.txt",
    "license.txt",
    "LICENSE.md",
];

#[derive(Deserialize)]
struct Tree {
    tree: Vec<TreeEntry>,
    truncated: bool,
}

#[derive(Deserialize)]
struct TreeEntry {
    path: String,
}

/// The names of the locales in a downloaded listing of `common/main`.
pub fn main_names(json: &[u8]) -> Result<BTreeSet<String>> {
    let tree = serde_json::from_slice::<Tree>(json).context(Message::ParsingMainListing)?;

    if tree.truncated {
        return Err(Message::TruncatedMainListing.into());
    }

    let names = tree
        .tree
        .iter()
        .filter_map(|entry| entry.path.strip_suffix(".xml"))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();

    if names.is_empty() {
        return Err(Message::EmptyMainListing.into());
    }

    Ok(names)
}

/// Pull the vendored files out of a downloaded release archive, as pairs of
/// a path relative to `data/cldr/` and its contents. Of the archive's
/// `common/main`, only the locales in `locales` are read, and each must be
/// there.
pub fn extract(zip: &[u8], locales: &BTreeSet<String>) -> Result<Vec<(String, String)>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).context(Message::OpeningArchive)?;

    let names = archive
        .file_names()
        .map(|name| name.map(Cow::into_owned))
        .collect::<Result<BTreeSet<_>, _>>()
        .context(Message::ReadingArchiveNames)?;

    // The archive may or may not put everything in a top-level directory.
    let prefix = names
        .iter()
        .find_map(|name| name.strip_suffix(REGION_VALIDITY))
        .with_context(|| Message::ArchiveMissing(REGION_VALIDITY.to_owned()))?
        .to_owned();

    let mut files = Vec::new();

    for path in VENDORED {
        files.push((
            path.to_string(),
            read(&mut archive, &format!("{prefix}{path}"))?,
        ));
    }

    let license = LICENSE_NAMES
        .iter()
        .map(|name| format!("{prefix}{name}"))
        .find(|name| names.contains(name))
        .context(Message::ArchiveWithoutLicense(LICENSE_NAMES))?;

    files.push((LICENSE.to_owned(), read(&mut archive, &license)?));

    let mut listing = format!(
        "# The locales in common/main of CLDR {VERSION} ({}).\n\
         # Written by `cargo run -p tools -- download-cldr`; do not edit by hand.\n",
        main_url()
    );

    for locale in locales {
        listing.push_str(locale);
        listing.push('\n');
    }

    files.push((MAIN_LOCALES.to_owned(), listing));

    let mut patterns = format!(
        "# The gregorian date and time patterns of each locale in common/main of CLDR {VERSION}:\n\
         # the locale, then the full, long, medium and short date and time patterns.\n\
         # An empty column is inherited. Written by `cargo run -p tools -- download-cldr`; do not edit by hand.\n"
    );

    let mut names_tsv = format!(
        "# The gregorian month, weekday, day period and era names of each locale in common/main of CLDR {VERSION}:\n\
         # the locale, the kind, context and width, then the names (months from 1, weekdays from Monday,\n\
         # am, pm, midnight, noon, morning1, morning2, afternoon1, afternoon2, evening1, evening2, night1 and night2,\n\
         # the eras before and after year 1),\n\
         # or `=context/width` for an alias to another context and width of the same kind.\n\
         # An empty column is inherited. Written by `cargo run -p tools -- download-cldr`; do not edit by hand.\n"
    );

    for locale in locales {
        let name = format!("{prefix}{MAIN}/{locale}.xml");
        let xml = read(&mut archive, &name)?;
        let found = date_patterns(&xml).with_context(|| Message::ReadingNamed(name.clone()))?;

        if found.iter().any(Option::is_some) {
            patterns.push_str(locale);

            for pattern in &found {
                patterns.push('\t');
                patterns.push_str(pattern.as_deref().unwrap_or_default());
            }

            patterns.push('\n');
        }

        let names = date_names(&xml).with_context(|| Message::ReadingNamed(name.clone()))?;
        write_date_names(&mut names_tsv, locale, &names)?;
    }

    files.push((DATE_PATTERNS.to_owned(), patterns));
    files.push((DATE_NAMES.to_owned(), names_tsv));
    files.push((VERSION_FILE.to_owned(), format!("{VERSION}\n")));
    Ok(files)
}

fn read(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<String> {
    let mut file = archive
        .by_name(name)
        .with_context(|| Message::ArchiveMissing(name.to_owned()))?;

    let mut out = String::new();
    file.read_to_string(&mut out)
        .with_context(|| Message::ReadingFromArchive(name.to_owned()))?;
    Ok(out)
}

/// A UN M49 region, as it appears in the generated table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub code: u16,
    pub name: String,
}

/// One ISO 3166-1 country, as it appears in the generated table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country {
    pub alpha2: String,
    pub alpha3: String,
    pub numeric: u16,
    pub name: String,
    pub region: Option<Region>,
    pub sub_region: Option<Region>,
}

/// Build the ISO 3166-1 country table, ordered by alpha-2 code.
///
/// A country is a CLDR region whose validity is `regular` and which has both
/// an alpha-3 and a numeric code below 900 in `codeMappings`. That leaves out
/// the macro-regions, private-use, deprecated and special codes, the
/// exceptionally reserved codes CLDR lists as regular (such as `AC` and `IC`,
/// which have no numeric code), and user-assigned codes such as `XK`.
pub fn countries(region_xml: &str, supplemental_xml: &str, en_xml: &str) -> Result<Vec<Country>> {
    let validity = region_validity(region_xml)?;
    let mappings = code_mappings(supplemental_xml)?;
    let groups = containment(supplemental_xml)?;
    let names = territory_names(en_xml)?;

    let regular = validity.get("regular").context(Message::NoRegularRegions)?;

    // The primary (not grouping, not deprecated) group directly containing
    // each region.
    let mut parent = BTreeMap::<&str, &str>::new();

    for group in groups.iter().filter(|g| g.primary) {
        for child in &group.contains {
            if let Some(existing) = parent.insert(child, &group.code) {
                return Err(Message::TwoPrimaryGroups {
                    child: child.clone(),
                    existing: existing.to_owned(),
                    code: group.code.clone(),
                }
                .into());
            }
        }
    }

    let region = |code: &str| -> Result<Option<Region>> {
        let Ok(numeric) = code.parse::<u16>() else {
            return Ok(None);
        };

        let name = names
            .get(code)
            .with_context(|| Message::NoRegionName(code.to_owned()))?;

        Ok(Some(Region {
            code: numeric,
            name: name.clone(),
        }))
    };

    let mut out = Vec::new();

    for alpha2 in regular {
        let Some(mapping) = mappings.get(alpha2) else {
            continue;
        };

        let (Some(alpha3), Some(numeric)) = (&mapping.alpha3, mapping.numeric) else {
            continue;
        };

        if numeric >= 900 {
            continue;
        }

        let name = names
            .get(alpha2)
            .with_context(|| Message::NoTerritoryName(alpha2.clone()))?;

        // Country -> sub-region -> region -> world (001). A country directly
        // under a region has no sub-region; one under a non-M49 group, such as
        // Antarctica under Outlying Oceania (QO), has neither.
        let (region_code, sub_region_code) = match parent.get(alpha2.as_str()) {
            Some(&group) if group.parse::<u16>().is_ok() => match parent.get(group) {
                Some(&"001") => (Some(group), None),
                Some(&upper) => (Some(upper), Some(group)),
                None => (None, Some(group)),
            },
            _ => (None, None),
        };

        out.push(Country {
            alpha2: alpha2.clone(),
            alpha3: alpha3.clone(),
            numeric,
            name: name.clone(),
            region: region_code.map(region).transpose()?.flatten(),
            sub_region: sub_region_code.map(region).transpose()?.flatten(),
        });
    }

    if out.is_empty() {
        return Err(Message::NoCountries.into());
    }

    Ok(out)
}

/// The English name of each region a locale can have, by its code: the regular
/// regions and macro-regions of CLDR, and so the ISO 3166-1 countries, the areas
/// of UN M49 (`419`) and a few more (`XK`, `EU`). That leaves out the
/// deprecated, private use, unknown and pseudo ones.
pub fn regions(region_xml: &str, en_xml: &str) -> Result<BTreeMap<String, String>> {
    let mut validity = region_validity(region_xml)?;
    let mut names = territory_names(en_xml)?;
    let mut out = BTreeMap::new();

    for status in ["regular", "macroregion"] {
        for code in validity.remove(status).context(Message::NoRegularRegions)? {
            let name = names
                .remove(&code)
                .with_context(|| Message::NoTerritoryName(code.clone()))?;
            out.insert(code, name);
        }
    }

    Ok(out)
}

/// One line of `main-locales.txt` that names a language and a territory.
#[derive(Debug, PartialEq, Eq)]
pub struct MainLocale<'a> {
    pub language: &'a str,
    pub territory: &'a str,
}

/// The locales in `main-locales.txt` that have a territory subtag, such as
/// `en_US`, `es_419` or `sr_Latn_RS` (script and variant subtags are dropped).
/// Locales without a territory and `root` are left out.
pub fn main_locales(listing: &str) -> Vec<MainLocale<'_>> {
    let mut out = Vec::new();

    for line in listing.lines() {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let mut parts = line.split('_');

        let Some(language) = parts.next() else {
            continue;
        };

        if language == "root" {
            continue;
        }

        // The subtags after the language are an optional 4-letter script, then
        // an optional region, then variants.
        let territory = parts
            .find(|part| part.len() != 4)
            .filter(|part| match part.len() {
                2 => part.bytes().all(|b| b.is_ascii_uppercase()),
                3 => part.bytes().all(|b| b.is_ascii_digit()),
                _ => false,
            });

        if let Some(territory) = territory {
            out.push(MainLocale {
                language,
                territory,
            });
        }
    }

    out
}

/// Region codes by validity status (`regular`, `macroregion`, `deprecated`,
/// ...), with `~` ranges expanded.
pub fn region_validity(xml: &str) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let mut out = BTreeMap::<String, BTreeSet<String>>::new();

    for element in elements(xml)? {
        if element.name != "id" || element.attr("type") != Some("region") {
            continue;
        }

        let status = element
            .attr("idStatus")
            .context(Message::ValidityWithoutStatus)?;

        let codes = out.entry(status.to_owned()).or_default();

        for token in element.text.split_whitespace() {
            expand_range(token, codes)?;
        }
    }

    Ok(out)
}

/// Expand `AC~G` into `AC AD AE AF AG`, and `001~3` into `001 002 003`.
fn expand_range(token: &str, out: &mut BTreeSet<String>) -> Result<()> {
    let Some((start, end)) = token.split_once('~') else {
        out.insert(token.to_owned());
        return Ok(());
    };

    let ([first @ .., from], [to]) = (start.as_bytes(), end.as_bytes()) else {
        return Err(Message::UnsupportedRange(token.to_owned()).into());
    };

    if from > to {
        return Err(Message::BackwardsRange(token.to_owned()).into());
    }

    for last in *from..=*to {
        let mut code = first.to_vec();
        code.push(last);
        out.insert(String::from_utf8(code).context(Message::NonAsciiRange)?);
    }

    Ok(())
}

/// The other codes of a region, from `codeMappings`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CodeMapping {
    pub alpha3: Option<String>,
    pub numeric: Option<u16>,
}

/// Each region's alpha-3 and numeric codes, from the `territoryCodes`
/// entries of `supplementalData.xml`.
pub fn code_mappings(xml: &str) -> Result<BTreeMap<String, CodeMapping>> {
    let mut out = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "territoryCodes" {
            continue;
        }

        let code = element
            .attr("type")
            .context(Message::TerritoryCodesWithoutType)?;

        let numeric = element
            .attr("numeric")
            .filter(|n| !n.is_empty())
            .map(|n| {
                n.parse::<u16>().with_context(|| Message::NumericCode {
                    numeric: n.to_owned(),
                    code: code.to_owned(),
                })
            })
            .transpose()?;

        out.insert(
            code.to_owned(),
            CodeMapping {
                alpha3: element
                    .attr("alpha3")
                    .filter(|a| !a.is_empty())
                    .map(str::to_owned),
                numeric,
            },
        );
    }

    Ok(out)
}

/// One `territoryContainment` group.
#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    pub code: String,
    pub contains: Vec<String>,
    /// Neither a grouping (such as the EU or Latin America) nor deprecated:
    /// part of the strict M49 tree.
    pub primary: bool,
}

/// The `territoryContainment` groups of `supplementalData.xml`.
pub fn containment(xml: &str) -> Result<Vec<Group>> {
    let mut out = Vec::new();

    for element in elements(xml)? {
        if element.name != "group" || element.parent != "territoryContainment" {
            continue;
        }

        let code = element.attr("type").context(Message::GroupWithoutType)?;
        let contains = element.attr("contains").unwrap_or_default();

        out.push(Group {
            code: code.to_owned(),
            contains: contains.split_whitespace().map(str::to_owned).collect(),
            primary: element.attr("status").is_none() && element.attr("grouping").is_none(),
        });
    }

    Ok(out)
}

/// The `weekData` of `supplementalData.xml`: each field's value per
/// territory, keyed by the codes CLDR lists (`001` among them). `alt`
/// variants are left out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WeekData {
    pub first_day: BTreeMap<String, String>,
    pub min_days: BTreeMap<String, u8>,
    pub weekend_start: BTreeMap<String, String>,
    pub weekend_end: BTreeMap<String, String>,
}

pub fn week_data(xml: &str) -> Result<WeekData> {
    let mut out = WeekData::default();

    for element in elements(xml)? {
        if element.parent != "weekData" || element.attr("alt").is_some() {
            continue;
        }

        let Some(territories) = element.attr("territories") else {
            continue;
        };

        let name = element.name.as_str();

        let (value, map) = match name {
            "minDays" => {
                let count = element
                    .attr("count")
                    .context(Message::MinDaysWithoutCount)?;
                let count = count
                    .parse::<u8>()
                    .with_context(|| Message::MinDaysCount(count.to_owned()))?;

                for territory in territories.split_whitespace() {
                    if out.min_days.insert(territory.to_owned(), count).is_some() {
                        return Err(Message::ListedTwice {
                            name: name.to_owned(),
                            territory: territory.to_owned(),
                        }
                        .into());
                    }
                }

                continue;
            }
            "firstDay" => (element.attr("day"), &mut out.first_day),
            "weekendStart" => (element.attr("day"), &mut out.weekend_start),
            "weekendEnd" => (element.attr("day"), &mut out.weekend_end),
            _ => continue,
        };

        let day = value.with_context(|| Message::WithoutDay(name.to_owned()))?;

        for territory in territories.split_whitespace() {
            if map.insert(territory.to_owned(), day.to_owned()).is_some() {
                return Err(Message::ListedTwice {
                    name: name.to_owned(),
                    territory: territory.to_owned(),
                }
                .into());
            }
        }
    }

    Ok(out)
}

/// One region or locale key of a `timeData` `hours` entry.
#[derive(Debug, PartialEq, Eq)]
pub struct Hours {
    /// A region such as `US` or `419`, or a locale such as `fr_CA`.
    pub key: String,
    pub preferred: String,
    pub allowed: Vec<String>,
}

/// The `timeData` `hours` entries of `supplementalData.xml`, one per key.
pub fn time_data(xml: &str) -> Result<Vec<Hours>> {
    let mut out = Vec::new();

    for element in elements(xml)? {
        if element.name != "hours" || element.parent != "timeData" {
            continue;
        }

        let preferred = element
            .attr("preferred")
            .context(Message::HoursWithoutPreferred)?;
        let allowed = element.attr("allowed").unwrap_or(preferred);
        let regions = element
            .attr("regions")
            .context(Message::HoursWithoutRegions)?;

        for key in regions.split_whitespace() {
            out.push(Hours {
                key: key.to_owned(),
                preferred: preferred.to_owned(),
                allowed: allowed.split_whitespace().map(str::to_owned).collect(),
            });
        }
    }

    Ok(out)
}

/// The `measurementData` of `supplementalData.xml`: each value per
/// territory, keyed by the codes CLDR lists (`001` among them). The
/// `temperature` map holds the `category="temperature"` overrides of the
/// measurement system.
///
/// CLDR marks `measurementSystem` as to be replaced by unit preferences
/// (`units.xml`); it is still present in 49.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MeasurementData {
    pub system: BTreeMap<String, String>,
    pub temperature: BTreeMap<String, String>,
    pub paper_size: BTreeMap<String, String>,
}

pub fn measurement_data(xml: &str) -> Result<MeasurementData> {
    let mut out = MeasurementData::default();

    for element in elements(xml)? {
        if element.parent != "measurementData" {
            continue;
        }

        let name = element.name.as_str();

        let map = match (name, element.attr("category")) {
            ("measurementSystem", None) => &mut out.system,
            ("measurementSystem", Some("temperature")) => &mut out.temperature,
            ("paperSize", None) => &mut out.paper_size,
            ("measurementSystem", Some(category)) => {
                return Err(Message::UnknownMeasurementCategory(category.to_owned()).into());
            }
            _ => continue,
        };

        let value = element
            .attr("type")
            .with_context(|| Message::WithoutType(name.to_owned()))?;
        let territories = element
            .attr("territories")
            .with_context(|| Message::WithoutTerritories(name.to_owned()))?;

        for territory in territories.split_whitespace() {
            if map.insert(territory.to_owned(), value.to_owned()).is_some() {
                return Err(Message::ListedTwice {
                    name: name.to_owned(),
                    territory: territory.to_owned(),
                }
                .into());
            }
        }
    }

    Ok(out)
}

/// The territories each language is official in as a whole, not only in a part
/// of them, those where the most people speak it first.
///
/// A language is the subtag CLDR uses, with a script after it where it has one
/// (`pa_Arab`).
pub fn official_territories(xml: &str) -> Result<BTreeMap<String, Vec<String>>> {
    let mut out = BTreeMap::<String, Vec<(f64, String)>>::new();
    // The languages of a territory end before it does.
    let mut languages = Vec::new();

    for element in elements(xml)? {
        match (element.parent.as_str(), element.name.as_str()) {
            ("territory", "languagePopulation") => {
                let status = element.attr("officialStatus");

                if !matches!(status, Some("official" | "de_facto_official")) {
                    continue;
                }

                let language = element
                    .attr("type")
                    .context(Message::LanguagePopulationIncomplete)?;
                let percent = number(element.attr("populationPercent"))?;
                languages.push((language.to_owned(), percent));
            }
            ("territoryInfo", "territory") => {
                let territory = element
                    .attr("type")
                    .context(Message::TerritoryWithoutType)?;
                let population = number(element.attr("population"))?;

                for (language, percent) in languages.drain(..) {
                    out.entry(language)
                        .or_default()
                        .push((population * percent, territory.to_owned()));
                }
            }
            _ => {}
        }
    }

    if out.is_empty() {
        return Err(Message::NoOfficialLanguages.into());
    }

    Ok(out
        .into_iter()
        .map(|(language, mut territories)| {
            territories.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.cmp(y)));
            (language, territories.into_iter().map(|(_, t)| t).collect())
        })
        .collect())
}

fn number(value: Option<&str>) -> Result<f64> {
    let value = value.context(Message::LanguagePopulationIncomplete)?;
    value
        .parse()
        .with_context(|| Message::Population(value.to_owned()))
}

/// The English name of each territory, from `en.xml`, leaving out the `alt`
/// forms (short names, variants).
pub fn territory_names(xml: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "territory"
            || element.parent != "territories"
            || element.attr("alt").is_some()
        {
            continue;
        }

        let code = element
            .attr("type")
            .context(Message::TerritoryWithoutType)?;
        out.insert(code.to_owned(), element.text.trim().to_owned());
    }

    Ok(out)
}

/// One ISO 15924 script, as it appears in the generated table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    pub code: String,
    /// The name on its own: the `stand-alone` form where there is one.
    pub name: String,
    /// The name beside a language, such as "Traditional".
    pub qualifier: String,
}

/// The scripts `en.xml` names, ordered by code, without the ones of
/// ISO 15924's private use range (`Qaaa` to `Qabx`, such as `Qaag`).
pub fn scripts(xml: &str) -> Result<Vec<Script>> {
    let mut names = BTreeMap::new();
    let mut stand_alone = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "script" || element.parent != "scripts" {
            continue;
        }

        let map = match element.attr("alt") {
            None => &mut names,
            Some("stand-alone") => &mut stand_alone,
            Some(_) => continue,
        };

        let code = element.attr("type").context(Message::ScriptWithoutType)?;

        let [first, rest @ ..] = code.as_bytes() else {
            return Err(Message::ScriptCode(code.to_owned()).into());
        };

        if rest.len() != 3
            || !first.is_ascii_uppercase()
            || !rest.iter().all(u8::is_ascii_lowercase)
        {
            return Err(Message::ScriptCode(code.to_owned()).into());
        }

        if ("Qaaa"..="Qabx").contains(&code) {
            continue;
        }

        map.insert(code.to_owned(), element.text.trim().to_owned());
    }

    if names.is_empty() {
        return Err(Message::NoScripts.into());
    }

    Ok(names
        .into_iter()
        .map(|(code, qualifier)| Script {
            name: stand_alone
                .remove(&code)
                .unwrap_or_else(|| qualifier.clone()),
            code,
            qualifier,
        })
        .collect())
}

/// The eight date and time patterns of a locale: full, long, medium and short
/// date, then the same for time. `None` is inherited.
pub type DatePatterns = [Option<String>; 8];

/// The patterns a locale file (`common/main/<locale>.xml`) gives for the
/// gregorian calendar. The `alt` variants are left out.
pub fn date_patterns(xml: &str) -> Result<DatePatterns> {
    let mut out = DatePatterns::default();

    for element in elements(xml)? {
        if element.name != "pattern" || element.attr("alt").is_some() {
            continue;
        }

        let in_gregorian = element
            .ancestors
            .iter()
            .any(|(name, ty)| name == "calendar" && ty == "gregorian");

        let [.., (group, _), (length, length_type), (format, _)] = element.ancestors.as_slice()
        else {
            continue;
        };

        let base = match (group.as_str(), length.as_str(), format.as_str()) {
            ("dateFormats", "dateFormatLength", "dateFormat") => 0,
            ("timeFormats", "timeFormatLength", "timeFormat") => 4,
            _ => continue,
        };

        if !in_gregorian {
            continue;
        }

        let offset = match length_type.as_str() {
            "full" => 0,
            "long" => 1,
            "medium" => 2,
            "short" => 3,
            other => return Err(Message::UnknownLength(other.to_owned()).into()),
        };

        if element.text.contains(['\t', '\n']) {
            return Err(Message::PatternWhitespace(element.text.clone()).into());
        }

        if let Some(slot) = out.iter_mut().skip(base).nth(offset) {
            *slot = Some(element.text.clone());
        }
    }

    Ok(out)
}

/// Parse `date-patterns.tsv` into the patterns of each locale it lists.
pub fn date_pattern_rows(tsv: &str) -> Result<BTreeMap<String, DatePatterns>> {
    let mut out = BTreeMap::new();

    for line in tsv.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let mut columns = line.split('\t');
        let locale = columns.next().unwrap_or_default();
        let patterns = columns
            .map(|column| (!column.is_empty()).then(|| column.to_owned()))
            .collect::<Vec<_>>();

        let Ok(patterns) = DatePatterns::try_from(patterns) else {
            return Err(Message::PatternCount(locale.to_owned()).into());
        };

        if out.insert(locale.to_owned(), patterns).is_some() {
            return Err(Message::PatternTwice(locale.to_owned()).into());
        }
    }

    if !out.contains_key("root") {
        return Err(Message::PatternsWithoutRoot.into());
    }

    Ok(out)
}

/// A kind of name in a gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameKind {
    Months,
    Days,
    DayPeriods,
    /// Abbreviated in the format context alone, as eras have no contexts and
    /// the locales' patterns use no other width.
    Eras,
}

impl NameKind {
    const ALL: [NameKind; 4] = [
        NameKind::Months,
        NameKind::Days,
        NameKind::DayPeriods,
        NameKind::Eras,
    ];

    /// How many names a group of this kind has.
    pub fn len(self) -> usize {
        match self {
            NameKind::Months => 12,
            NameKind::Days => 7,
            NameKind::DayPeriods => DAY_PERIOD_TYPES.len(),
            NameKind::Eras => 2,
        }
    }

    /// How many of those names, the first ones, every locale has. The others
    /// are the day periods which only some languages use.
    pub fn required(self) -> usize {
        match self {
            NameKind::Months | NameKind::Days | NameKind::Eras => self.len(),
            NameKind::DayPeriods => 2,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            NameKind::Months => "months",
            NameKind::Days => "days",
            NameKind::DayPeriods => "dayPeriods",
            NameKind::Eras => "eras",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .with_context(|| Message::UnknownNameKind(value.to_owned()))
    }

    /// The elements of a group, its context and its width, and of a name.
    fn elements(self) -> [&'static str; 4] {
        match self {
            NameKind::Months => ["months", "monthContext", "monthWidth", "month"],
            NameKind::Days => ["days", "dayContext", "dayWidth", "day"],
            NameKind::DayPeriods => [
                "dayPeriods",
                "dayPeriodContext",
                "dayPeriodWidth",
                "dayPeriod",
            ],
            NameKind::Eras => ["calendar", "eras", "eraAbbr", "era"],
        }
    }

    /// The position of the name of `type` in its group, or `None` for a
    /// name left out.
    fn position(self, ty: &str) -> Option<usize> {
        let position = match self {
            NameKind::Months => ty.parse::<usize>().ok()?.checked_sub(1)?,
            NameKind::Days => ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
                .iter()
                .position(|day| *day == ty)?,
            NameKind::DayPeriods => day_period(ty)?,
            NameKind::Eras => ["0", "1"].iter().position(|era| *era == ty)?,
        };

        (position < self.len()).then_some(position)
    }
}

/// The day periods, in the order their names are listed.
const DAY_PERIOD_TYPES: [&str; 12] = [
    "am",
    "pm",
    "midnight",
    "noon",
    "morning1",
    "morning2",
    "afternoon1",
    "afternoon2",
    "evening1",
    "evening2",
    "night1",
    "night2",
];

/// The position of a day period among the names of [`NameKind::DayPeriods`].
fn day_period(ty: &str) -> Option<usize> {
    DAY_PERIOD_TYPES.iter().position(|period| *period == ty)
}

/// The name contexts, in the order the generated tables use.
pub const CONTEXTS: [&str; 2] = ["format", "stand-alone"];

/// The name widths, in the order the generated tables use.
pub const WIDTHS: [&str; 3] = ["abbreviated", "wide", "narrow"];

/// A kind of name with a context and width, both as indexes into
/// [`CONTEXTS`] and [`WIDTHS`].
pub type NameGroup = (NameKind, usize, usize);

/// The names one locale file gives, by group. A name that is `None` is
/// inherited.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DateNames {
    pub names: BTreeMap<NameGroup, Vec<Option<String>>>,
    /// Groups that stand for another context and width of the same kind.
    pub aliases: BTreeMap<NameGroup, (usize, usize)>,
}

/// The gregorian month, weekday, day period and era names of a locale file
/// (`common/main/<locale>.xml`). The `alt` variants, the `short` weekday
/// width, the stand-alone day periods other than am and pm and the wide and
/// narrow eras are left out.
pub fn date_names(xml: &str) -> Result<DateNames> {
    let mut out = DateNames::default();

    for element in elements(xml)? {
        if element.attr("alt").is_some()
            || !element
                .ancestors
                .iter()
                .any(|(name, ty)| name == "calendar" && ty == "gregorian")
        {
            continue;
        }

        let [.., (group, _), (context, context_type), (width, width_type)] =
            element.ancestors.as_slice()
        else {
            continue;
        };

        let Some(kind) = NameKind::ALL.into_iter().find(|kind| {
            let [g, c, w, _] = kind.elements();
            (group.as_str(), context.as_str(), width.as_str()) == (g, c, w)
        }) else {
            continue;
        };

        let (context, width) = if kind == NameKind::Eras {
            (0, 0)
        } else {
            let Some(width) = WIDTHS.iter().position(|w| w == width_type) else {
                continue;
            };

            let context = CONTEXTS
                .iter()
                .position(|c| c == context_type)
                .with_context(|| Message::UnknownNameContext(context_type.clone()))?;

            (context, width)
        };

        let key = (kind, context, width);

        if element.name == "alias" {
            let path = element.attr("path").context(Message::AliasWithoutPath)?;
            out.aliases.insert(key, alias_target(path, context)?);
            continue;
        }

        let [.., name_element] = kind.elements();

        if element.name != name_element {
            continue;
        }

        let Some(position) = kind.position(element.attr("type").unwrap_or_default()) else {
            continue;
        };

        if position >= kind.required() && context != 0 {
            continue;
        }

        let name = element.text.trim();

        if name.is_empty() || name.starts_with('=') || name.contains(['\t', '\n']) {
            return Err(Message::Name(name.to_owned()).into());
        }

        let group = out
            .names
            .entry(key)
            .or_insert_with(|| vec![None; kind.len()]);

        if let Some(slot) = group.get_mut(position) {
            *slot = Some(name.to_owned());
        }
    }

    Ok(out)
}

/// The context and width an alias path such as
/// `../../monthContext[@type='format']/monthWidth[@type='wide']` points at,
/// from a group in `context`.
fn alias_target(path: &str, context: usize) -> Result<(usize, usize)> {
    let types = path
        .split("[@type='")
        .skip(1)
        .map(|rest| rest.split_once("']").map(|(ty, _)| ty))
        .collect::<Option<Vec<_>>>()
        .with_context(|| Message::UnreadableAliasPath(path.to_owned()))?;

    let find = |list: &[&str], ty: &str| {
        list.iter()
            .position(|item| *item == ty)
            .with_context(|| Message::AliasTarget {
                path: path.to_owned(),
                target: ty.to_owned(),
            })
    };

    match types.as_slice() {
        [width] => Ok((context, find(&WIDTHS, width)?)),
        [context, width] => Ok((find(&CONTEXTS, context)?, find(&WIDTHS, width)?)),
        _ => Err(Message::UnreadableAliasPath(path.to_owned()).into()),
    }
}

fn write_date_names(out: &mut String, locale: &str, names: &DateNames) -> Result<()> {
    use std::fmt::Write as _;

    for (&(kind, context, width), group) in &names.names {
        let (context, width) = name_keys(context, width)?;
        write!(out, "{locale}\t{}\t{context}\t{width}", kind.as_str())?;

        for name in group {
            out.push('\t');
            out.push_str(name.as_deref().unwrap_or_default());
        }

        out.push('\n');
    }

    for (&(kind, context, width), &(to_context, to_width)) in &names.aliases {
        let (context, width) = name_keys(context, width)?;
        let (to_context, to_width) = name_keys(to_context, to_width)?;
        writeln!(
            out,
            "{locale}\t{}\t{context}\t{width}\t={to_context}/{to_width}",
            kind.as_str()
        )?;
    }

    Ok(())
}

fn name_keys(context: usize, width: usize) -> Result<(&'static str, &'static str)> {
    let context_name = CONTEXTS
        .get(context)
        .with_context(|| Message::UnknownNameKey(context.to_string()))?;
    let width_name = WIDTHS
        .get(width)
        .with_context(|| Message::UnknownNameKey(width.to_string()))?;

    Ok((context_name, width_name))
}

/// Parse `date-names.tsv` into the names of each locale it lists.
pub fn date_name_rows(tsv: &str) -> Result<BTreeMap<String, DateNames>> {
    let mut out = BTreeMap::<String, DateNames>::new();

    for line in tsv.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let columns = line.split('\t').collect::<Vec<_>>();

        let [locale, kind, context, width, rest @ ..] = columns.as_slice() else {
            return Err(Message::NameLineTooShort(line.to_owned()).into());
        };

        let kind = NameKind::parse(kind)?;
        let position = |list: &[&str], value: &str| {
            list.iter()
                .position(|item| *item == value)
                .with_context(|| Message::UnknownNameKey(value.to_owned()))
        };

        let key = (
            kind,
            position(&CONTEXTS, context)?,
            position(&WIDTHS, width)?,
        );
        let names = out.entry((*locale).to_owned()).or_default();

        let duplicate = match rest {
            [target] if target.starts_with('=') => {
                let (to_context, to_width) = target
                    .strip_prefix('=')
                    .and_then(|alias| alias.split_once('/'))
                    .with_context(|| Message::UnreadableAlias((*target).to_owned()))?;
                let target = (
                    position(&CONTEXTS, to_context)?,
                    position(&WIDTHS, to_width)?,
                );
                names.aliases.insert(key, target).is_some() || names.names.contains_key(&key)
            }
            rest if rest.len() == kind.len() => {
                let group = rest
                    .iter()
                    .map(|name| (!name.is_empty()).then(|| (*name).to_owned()))
                    .collect();
                names.names.insert(key, group).is_some() || names.aliases.contains_key(&key)
            }
            _ => return Err(Message::NameCount(line.to_owned()).into()),
        };

        if duplicate {
            return Err(Message::NameGroupTwice(line.to_owned()).into());
        }
    }

    if !out.contains_key("root") {
        return Err(Message::NamesWithoutRoot.into());
    }

    Ok(out)
}

/// The `parentLocales` of `supplementalData.xml`: the parent of each locale
/// that does not simply inherit from the locale with its last subtag removed.
pub fn parent_locales(xml: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "parentLocale" || element.parent != "parentLocales" {
            continue;
        }

        let parent = element
            .attr("parent")
            .context(Message::ParentLocaleWithoutParent)?;
        let locales = element.attr("locales").unwrap_or_default();

        for locale in locales.split_whitespace() {
            out.insert(locale.to_owned(), parent.to_owned());
        }
    }

    Ok(out)
}

/// The day period names a language uses for a time, as positions among the
/// names of [`NameKind::DayPeriods`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayPeriodRules {
    /// The one each hour of the day is in.
    pub hours: [usize; 24],
    /// The one for exactly 00:00, where it has one.
    pub midnight: Option<usize>,
    /// The one for exactly 12:00, where it has one.
    pub noon: Option<usize>,
}

/// The rules `dayPeriods.xml` gives each locale for formatting, without those
/// for selecting a message by the time of day (`type="selection"`).
pub fn day_period_rules(xml: &str) -> Result<BTreeMap<String, DayPeriodRules>> {
    let mut out = BTreeMap::new();
    let mut hours = [None; 24];
    let mut midnight = None;
    let mut noon = None;

    // The rules of a group end before the group does.
    for element in elements(xml)? {
        if !element
            .ancestors
            .iter()
            .any(|(name, ty)| name == "dayPeriodRuleSet" && ty.is_empty())
        {
            continue;
        }

        if element.name == "dayPeriodRules" {
            let locales = element
                .attr("locales")
                .context(Message::DayPeriodRulesWithoutLocales)?;

            let mut covered = [0; 24];

            for (hour, (covered, period)) in covered.iter_mut().zip(hours).enumerate() {
                *covered = period.with_context(|| Message::DayPeriodHour {
                    locales: locales.to_owned(),
                    hour,
                })?;
            }

            let rules = DayPeriodRules {
                hours: covered,
                midnight,
                noon,
            };

            for locale in locales.split_whitespace() {
                if out.insert(locale.to_owned(), rules.clone()).is_some() {
                    return Err(Message::ListedTwice {
                        name: element.name.clone(),
                        territory: locale.to_owned(),
                    }
                    .into());
                }
            }

            hours = [None; 24];
            midnight = None;
            noon = None;
            continue;
        }

        if element.name != "dayPeriodRule" {
            continue;
        }

        let ty = element
            .attr("type")
            .with_context(|| Message::WithoutType(element.name.clone()))?;
        let period = day_period(ty).with_context(|| Message::DayPeriodRule(ty.to_owned()))?;
        let bounds = (
            element.attr("at"),
            element.attr("from").and_then(whole_hour),
            element.attr("before").and_then(whole_hour),
        );

        match bounds {
            (Some("00:00"), None, None) if ty == "midnight" => midnight = Some(period),
            (Some("12:00"), None, None) if ty == "noon" => noon = Some(period),
            (None, Some(from), Some(before)) => {
                for (hour, slot) in hours.iter_mut().enumerate() {
                    // A period may go on past midnight.
                    let within = if from < before {
                        (from..before).contains(&hour)
                    } else {
                        hour >= from || hour < before
                    };

                    if within && slot.replace(period).is_some() {
                        return Err(Message::DayPeriodRule(ty.to_owned()).into());
                    }
                }
            }
            _ => return Err(Message::DayPeriodRule(ty.to_owned()).into()),
        }
    }

    if !out.contains_key("root") {
        return Err(Message::DayPeriodRulesWithoutRoot.into());
    }

    Ok(out)
}

fn whole_hour(time: &str) -> Option<usize> {
    time.strip_suffix(":00")?
        .parse()
        .ok()
        .filter(|hour| *hour <= 24)
}

/// The script `likelySubtags.xml` gives each locale without one, such as
/// `Hans` for `zh` and `Hant` for `zh_HK`.
pub fn likely_scripts(xml: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "likelySubtag" {
            continue;
        }

        let from = element
            .attr("from")
            .context(Message::LikelySubtagIncomplete)?;
        let to = element
            .attr("to")
            .context(Message::LikelySubtagIncomplete)?;

        if from.split('_').skip(1).any(|part| part.len() == 4) {
            continue;
        }

        if let Some(script) = to.split('_').nth(1).filter(|part| part.len() == 4) {
            out.insert(from.to_owned(), script.to_owned());
        }
    }

    if out.is_empty() {
        return Err(Message::NoLikelyScripts.into());
    }

    Ok(out)
}

/// The region `likelySubtags.xml` gives each language, and language and script,
/// without one, such as `US` for `en` and `GB` for `en_Shaw`.
pub fn likely_regions(xml: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();

    for element in elements(xml)? {
        if element.name != "likelySubtag" {
            continue;
        }

        let from = element
            .attr("from")
            .context(Message::LikelySubtagIncomplete)?;
        let to = element
            .attr("to")
            .context(Message::LikelySubtagIncomplete)?;

        if from.split('_').skip(1).any(|part| part.len() != 4) {
            continue;
        }

        if let Some(region) = to.split('_').nth(2) {
            out.insert(from.to_owned(), region.to_owned());
        }
    }

    if out.is_empty() {
        return Err(Message::NoLikelyRegions.into());
    }

    Ok(out)
}

/// A leaf-level view of one XML element: what the parsers here need.
struct Element {
    name: String,
    parent: String,
    /// The names and `type` attributes (empty if none) of the elements around
    /// this one, outermost first.
    ancestors: Vec<(String, String)>,
    attrs: Vec<(String, String)>,
    /// The text directly inside the element, entities resolved.
    text: String,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Every element in `xml` with its attributes and own text, in document
/// order of their end.
fn elements(xml: &str) -> Result<Vec<Element>> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut stack = Vec::<Element>::new();
    let mut out = Vec::new();

    loop {
        let event = reader
            .read_event()
            .with_context(|| Message::ParsingXml(reader.buffer_position()))?;

        let empty = matches!(event, Event::Empty(_));

        match event {
            Event::Start(start) | Event::Empty(start) => {
                let parent = stack.last().map(|e| e.name.clone()).unwrap_or_default();
                let name = start.name().as_ref().to_owned();

                let mut attrs = Vec::new();

                for attr in start.attributes() {
                    let attr =
                        attr.with_context(|| Message::ParsingXml(reader.buffer_position()))?;
                    attrs.push((
                        attr.key.as_ref().to_owned(),
                        attr.normalized_value(XmlVersion::Implicit1_0)
                            .with_context(|| Message::ParsingXml(reader.buffer_position()))?
                            .into_owned(),
                    ));
                }

                let ancestors = stack
                    .iter()
                    .map(|e| {
                        (
                            e.name.clone(),
                            e.attr("type").unwrap_or_default().to_owned(),
                        )
                    })
                    .collect();

                let element = Element {
                    name,
                    parent,
                    ancestors,
                    attrs,
                    text: String::new(),
                };

                if empty {
                    out.push(element);
                } else {
                    stack.push(element);
                }
            }
            Event::End(_) => {
                out.push(stack.pop().context(Message::UnbalancedXml)?);
            }
            Event::Text(text) => {
                if let Some(element) = stack.last_mut() {
                    element.text.push_str(&text);
                }
            }
            Event::CData(data) => {
                if let Some(element) = stack.last_mut() {
                    element.text.push_str(&data);
                }
            }
            Event::GeneralRef(reference) => {
                let Some(element) = stack.last_mut() else {
                    continue;
                };

                let resolved = reference
                    .resolve_char_ref()
                    .with_context(|| Message::ParsingXml(reader.buffer_position()))?;

                if let Some(c) = resolved {
                    element.text.push(c);
                    continue;
                }

                let c = match &*reference {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "quot" => '"',
                    "apos" => '\'',
                    other => return Err(Message::UnknownEntity(other.to_owned()).into()),
                };

                element.text.push(c);
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    #[test]
    fn ranges_expand() {
        let mut out = BTreeSet::new();
        expand_range("AC~E", &mut out).unwrap();
        expand_range("001~3", &mut out).unwrap();
        expand_range("ZW", &mut out).unwrap();

        let expected = ["001", "002", "003", "AC", "AD", "AE", "ZW"];
        assert_eq!(out.iter().map(String::as_str).collect::<Vec<_>>(), expected);
    }

    fn archive(files: &[&str]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();

        for &file in files {
            zip.start_file(file, options).unwrap();
            zip.write_all(b"<ldml/>").unwrap();
        }

        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn main_names_are_the_xml_files() {
        let json = br#"{"tree": [{"path": "README.md"}, {"path": "ab.xml"}, {"path": "ab_GE.xml"}], "truncated": false}"#;
        assert!(main_names(json).unwrap().iter().eq(["ab", "ab_GE"]));
        assert!(main_names(br#"{"tree": [{"path": "ab.xml"}], "truncated": true}"#).is_err());
        assert!(main_names(br#"{"tree": [], "truncated": false}"#).is_err());
    }

    #[test]
    fn extract_takes_the_listed_locales() {
        let mut files = VENDORED.to_vec();
        files.extend(["LICENSE", "common/main/ab_GE.xml", "common/main/cbs_BR.xml"]);
        let zip = archive(&files);

        let locales = BTreeSet::from(["ab_GE".to_owned(), "en".to_owned()]);
        let out = extract(&zip, &locales).unwrap();
        let (_, listing) = out.iter().find(|(path, _)| path == MAIN_LOCALES).unwrap();
        let listed = listing.lines().filter(|line| !line.starts_with('#'));
        assert!(listed.eq(["ab_GE", "en"]));

        let missing = BTreeSet::from(["ab_XX".to_owned()]);
        assert!(extract(&zip, &missing).is_err());
    }

    #[test]
    fn main_locales_keep_those_with_a_territory() {
        let listing = "# comment\nroot\nen\nen_US\nen_001\nes_419\nsr_Latn_RS\nca_ES_VALENCIA\nyue_Hant_HK\nzh_Hans\n";

        let found = main_locales(listing)
            .into_iter()
            .map(|l| (l.language, l.territory))
            .collect::<Vec<_>>();

        assert_eq!(
            found,
            [
                ("en", "US"),
                ("en", "001"),
                ("es", "419"),
                ("sr", "RS"),
                ("ca", "ES"),
                ("yue", "HK")
            ]
        );
    }

    #[test]
    fn week_and_time_data() {
        let xml = r#"<supplementalData>
            <weekData>
                <minDays count="1" territories="001 US"/>
                <minDays count="4" territories="DE"/>
                <firstDay day="mon" territories="001 DE"/>
                <firstDay day="sun" territories="US"/>
                <firstDay day="sun" territories="DE" alt="variant"/>
                <weekendStart day="sat" territories="001"/>
                <weekendEnd day="sun" territories="001"/>
            </weekData>
            <timeData>
                <hours preferred="H" allowed="H h" regions="001 DE"/>
                <hours preferred="h" allowed="h hb H hB" regions="US en_001"/>
            </timeData>
        </supplementalData>"#;

        let week = week_data(xml).unwrap();
        assert_eq!(week.min_days["DE"], 4);
        assert_eq!(week.first_day["DE"], "mon");
        assert_eq!(week.first_day["US"], "sun");
        assert_eq!(week.weekend_end["001"], "sun");

        let time = time_data(xml).unwrap();
        let keys = time.iter().map(|h| h.key.as_str()).collect::<Vec<_>>();
        assert_eq!(keys, ["001", "DE", "US", "en_001"]);
        assert_eq!(time[2].preferred, "h");
        assert_eq!(time[2].allowed, ["h", "hb", "H", "hB"]);
    }

    #[test]
    fn measurement_data_parses() {
        let xml = r#"<supplementalData><measurementData>
            <measurementSystem type="metric" territories="001"/>
            <measurementSystem type="US" territories="LR US"/>
            <measurementSystem type="metric" category="temperature" territories="LR"/>
            <paperSize type="A4" territories="001"/>
            <paperSize type="US-Letter" territories="CA US"/>
        </measurementData></supplementalData>"#;

        let data = measurement_data(xml).unwrap();
        assert_eq!(data.system["US"], "US");
        assert_eq!(data.system["001"], "metric");
        assert_eq!(data.temperature["LR"], "metric");
        assert!(!data.temperature.contains_key("US"));
        assert_eq!(data.paper_size["CA"], "US-Letter");
    }

    #[test]
    fn official_territories_are_ordered_by_speakers() {
        let xml = r#"<supplementalData><territoryInfo>
            <territory type="FI" population="1000">
                <languagePopulation type="sv" populationPercent="5" officialStatus="official"/>
                <languagePopulation type="en" populationPercent="70"/>
                <languagePopulation type="sms" populationPercent="1" officialStatus="official_regional"/>
            </territory>
            <territory type="SE" population="2000">
                <languagePopulation type="sv" populationPercent="95.5" officialStatus="de_facto_official"/>
            </territory>
            <territory type="AX" population="100">
                <languagePopulation type="sv" populationPercent="50" officialStatus="official"/>
            </territory>
        </territoryInfo></supplementalData>"#;

        let found = official_territories(xml).unwrap();
        assert_eq!(found.len(), 1);
        // Those with as many speakers are ordered by code.
        assert_eq!(found["sv"], ["SE", "AX", "FI"]);

        let error = |xml: &str| official_territories(xml).unwrap_err().to_string();
        assert_eq!(
            error("<supplementalData/>"),
            "supplementalData.xml has no official languages"
        );
        assert_eq!(
            error(&xml.replace("95.5", "most")),
            "\"most\" is not a population"
        );
        assert_eq!(
            error(&xml.replace(r#" population="100""#, "")),
            "A territory or languagePopulation lacks an attribute"
        );
    }

    #[test]
    fn date_patterns_parse() {
        let xml = r#"<ldml><dates><calendars>
            <calendar type="buddhist"><dateFormats><dateFormatLength type="short">
                <dateFormat><pattern>wrong</pattern></dateFormat>
            </dateFormatLength></dateFormats></calendar>
            <calendar type="gregorian">
                <dateFormats>
                    <dateFormatLength type="full"><dateFormat><pattern>EEEE, d. MMMM y</pattern></dateFormat></dateFormatLength>
                    <dateFormatLength type="short"><dateFormat><pattern>dd.MM.yy</pattern></dateFormat></dateFormatLength>
                </dateFormats>
                <timeFormats>
                    <timeFormatLength type="short"><timeFormat>
                        <pattern>HH:mm</pattern>
                        <pattern alt="ascii">HH:mm ascii</pattern>
                    </timeFormat></timeFormatLength>
                </timeFormats>
                <dateTimeFormats>
                    <dateTimeFormatLength type="short"><dateTimeFormat><pattern>{1} {0}</pattern></dateTimeFormat></dateTimeFormatLength>
                </dateTimeFormats>
            </calendar>
        </calendars></dates></ldml>"#;

        let found = date_patterns(xml).unwrap();
        let found = found.iter().map(Option::as_deref).collect::<Vec<_>>();

        assert_eq!(
            found,
            [
                Some("EEEE, d. MMMM y"),
                None,
                None,
                Some("dd.MM.yy"),
                None,
                None,
                None,
                Some("HH:mm"),
            ]
        );
    }

    #[test]
    fn date_pattern_rows_parse() {
        let tsv = "# comment\nroot\ta\tb\tc\td\te\tf\tg\th\nde\t\t\t\tdd.MM.yy\t\t\t\t\n";
        let rows = date_pattern_rows(tsv).unwrap();
        assert_eq!(rows["root"][7].as_deref(), Some("h"));
        assert_eq!(rows["de"][3].as_deref(), Some("dd.MM.yy"));
        assert_eq!(rows["de"][0], None);
        assert!(date_pattern_rows("root\ta\n").is_err());
        assert!(date_pattern_rows("de\t\t\t\t\t\t\t\t\n").is_err());
    }

    #[test]
    fn date_names_parse() {
        let xml = r#"<ldml><dates><calendars>
            <calendar type="hebrew"><months><monthContext type="format"><monthWidth type="wide">
                <month type="1">wrong</month>
            </monthWidth></monthContext></months></calendar>
            <calendar type="gregorian">
                <months>
                    <monthContext type="format">
                        <monthWidth type="abbreviated">
                            <alias source="locale" path="../monthWidth[@type='wide']"/>
                        </monthWidth>
                        <monthWidth type="wide">
                            <month type="1">Januar</month>
                            <month type="12">Dezember</month>
                        </monthWidth>
                    </monthContext>
                    <monthContext type="stand-alone">
                        <monthWidth type="narrow">
                            <alias source="locale" path="../../monthContext[@type='format']/monthWidth[@type='narrow']"/>
                        </monthWidth>
                    </monthContext>
                </months>
                <days><dayContext type="format">
                    <dayWidth type="short"><day type="sun">So.</day></dayWidth>
                    <dayWidth type="wide"><day type="sun">Sonntag</day><day type="mon">Montag</day></dayWidth>
                </dayContext></days>
                <dayPeriods><dayPeriodContext type="format"><dayPeriodWidth type="abbreviated">
                    <dayPeriod type="midnight">Mitternacht</dayPeriod>
                    <dayPeriod type="am">AM</dayPeriod>
                    <dayPeriod type="am" alt="variant">am</dayPeriod>
                    <dayPeriod type="pm">PM</dayPeriod>
                    <dayPeriod type="morning1">morgens</dayPeriod>
                </dayPeriodWidth></dayPeriodContext>
                <dayPeriodContext type="stand-alone"><dayPeriodWidth type="wide">
                    <dayPeriod type="morning1">Morgen</dayPeriod>
                </dayPeriodWidth></dayPeriodContext></dayPeriods>
                <eras>
                    <eraNames><era type="1">nach Christus</era></eraNames>
                    <eraAbbr>
                        <era type="0">v. Chr.</era>
                        <era type="0" alt="variant">v. u. Z.</era>
                        <era type="1">n. Chr.</era>
                    </eraAbbr>
                    <eraNarrow><alias source="locale" path="../eraAbbr"/></eraNarrow>
                </eras>
            </calendar>
        </calendars></dates></ldml>"#;

        let found = date_names(xml).unwrap();

        let months = &found.names[&(NameKind::Months, 0, 1)];
        assert_eq!(months[0].as_deref(), Some("Januar"));
        assert_eq!(months[11].as_deref(), Some("Dezember"));
        assert_eq!(months[1], None);

        let days = &found.names[&(NameKind::Days, 0, 1)];
        assert_eq!(days[0].as_deref(), Some("Montag"));
        assert_eq!(days[6].as_deref(), Some("Sonntag"));

        let periods = &found.names[&(NameKind::DayPeriods, 0, 0)];
        let named = |ty| periods[day_period(ty).unwrap()].as_deref();
        assert_eq!(named("am"), Some("AM"));
        assert_eq!(named("pm"), Some("PM"));
        assert_eq!(named("midnight"), Some("Mitternacht"));
        assert_eq!(named("noon"), None);
        assert_eq!(named("morning1"), Some("morgens"));

        assert_eq!(
            found.names[&(NameKind::Eras, 0, 0)],
            [Some("v. Chr.".to_owned()), Some("n. Chr.".to_owned())]
        );

        assert_eq!(
            found.names.len(),
            4,
            "neither short weekdays, stand-alone day periods nor wide eras"
        );
        assert_eq!(found.aliases[&(NameKind::Months, 0, 0)], (0, 1));
        assert_eq!(found.aliases[&(NameKind::Months, 1, 2)], (0, 2));

        let mut tsv = String::new();
        write_date_names(&mut tsv, "root", &found).unwrap();
        assert!(tsv.contains("root\tmonths\tformat\tabbreviated\t=format/wide\n"));
        assert_eq!(date_name_rows(&tsv).unwrap()["root"], found);
    }

    #[test]
    fn date_name_rows_parse() {
        let empty = "\t".repeat(10);
        assert!(date_name_rows(&format!("de\tdayPeriods\tformat\twide\tAM\tPM{empty}\n")).is_err());
        assert!(date_name_rows("root\tdayPeriods\tformat\twide\tAM\tPM\n").is_err());
        assert!(
            date_name_rows(&format!("root\tdayPeriods\tformat\tshort\tAM\tPM{empty}\n")).is_err()
        );
        assert!(
            date_name_rows("root\tdays\tformat\twide\t=format/abbreviated\nroot\tdays\tformat\twide\t\t\t\t\t\t\t\n")
                .is_err()
        );

        let rows = date_name_rows(&format!(
            "root\tdayPeriods\tstand-alone\tnarrow\ta\t{empty}\n"
        ))
        .unwrap();
        let names = &rows["root"].names[&(NameKind::DayPeriods, 1, 2)];
        assert_eq!(names.len(), 12);
        assert_eq!(names[0].as_deref(), Some("a"));
        assert!(names[1..].iter().all(Option::is_none));
    }

    #[test]
    fn day_period_rules_parse() {
        let parse = |rules: &str| {
            day_period_rules(&format!(
                r#"<supplementalData>
                    <dayPeriodRuleSet>
                        <dayPeriodRules locales="root">
                            <dayPeriodRule type="am" from="00:00" before="12:00"/>
                            <dayPeriodRule type="pm" from="12:00" before="24:00"/>
                        </dayPeriodRules>
                        <dayPeriodRules locales="ja ko">{rules}</dayPeriodRules>
                    </dayPeriodRuleSet>
                    <dayPeriodRuleSet type="selection">
                        <dayPeriodRules locales="ja">
                            <dayPeriodRule type="morning1" from="00:00" before="24:00"/>
                        </dayPeriodRules>
                    </dayPeriodRuleSet>
                </supplementalData>"#
            ))
        };

        let rules = parse(
            r#"<dayPeriodRule type="midnight" at="00:00"/>
            <dayPeriodRule type="morning1" from="04:00" before="23:00"/>
            <dayPeriodRule type="night2" from="23:00" before="04:00"/>"#,
        )
        .unwrap();

        let period = |ty| day_period(ty).unwrap();
        let ja = &rules["ja"];
        assert_eq!(ja, &rules["ko"]);
        assert_eq!(ja.midnight, Some(period("midnight")));
        assert_eq!(ja.noon, None);

        for hour in [23, 0, 3] {
            assert_eq!(ja.hours[hour], period("night2"), "{hour}");
        }

        for hour in [4, 12, 22] {
            assert_eq!(ja.hours[hour], period("morning1"), "{hour}");
        }

        assert_eq!(rules["root"].hours[11], period("am"));
        assert_eq!(rules["root"].hours[12], period("pm"));
        assert_eq!(rules["root"].midnight, None);

        for (rules, error) in [
            (
                r#"<dayPeriodRule type="morning1" from="00:00" before="23:00"/>"#,
                "The day period rules of ja ko leave out hour 23",
            ),
            (
                r#"<dayPeriodRule type="morning1" from="00:00" before="24:00"/>
                <dayPeriodRule type="night1" from="21:00" before="24:00"/>"#,
                "Unsupported day period rule for \"night1\"",
            ),
            (
                r#"<dayPeriodRule type="morning1" from="00:30" before="24:00"/>"#,
                "Unsupported day period rule for \"morning1\"",
            ),
            (
                r#"<dayPeriodRule type="noon" at="13:00"/>"#,
                "Unsupported day period rule for \"noon\"",
            ),
        ] {
            assert_eq!(parse(rules).unwrap_err().to_string(), error);
        }
    }

    #[test]
    fn parent_locales_parse() {
        let xml = r#"<supplementalData><parentLocales>
            <parentLocale parent="root" localeRules="nonlikelyScript" locales="zh_Hant"/>
            <parentLocale parent="en_001" locales="en_AU en_GB"/>
        </parentLocales></supplementalData>"#;

        let parents = parent_locales(xml).unwrap();
        assert_eq!(parents["en_AU"], "en_001");
        assert_eq!(parents["zh_Hant"], "root");
        assert!(!parents.contains_key("en_001"));
    }

    #[test]
    fn likely_subtags_parse() {
        let xml = r#"<supplementalData><likelySubtags>
            <likelySubtag from="zh" to="zh_Hans_CN"/>
            <likelySubtag from="zh_HK" to="zh_Hant_HK"/>
            <likelySubtag from="zh_Bopo" to="zh_Bopo_TW"/>
        </likelySubtags></supplementalData>"#;

        let scripts = likely_scripts(xml).unwrap();
        assert_eq!(scripts["zh"], "Hans");
        assert_eq!(scripts["zh_HK"], "Hant");
        assert!(!scripts.contains_key("zh_Bopo"));
        assert!(likely_scripts("<supplementalData/>").is_err());

        let regions = likely_regions(xml).unwrap();
        assert_eq!(regions["zh"], "CN");
        assert_eq!(regions["zh_Bopo"], "TW");
        assert!(!regions.contains_key("zh_HK"));
        assert!(likely_regions("<supplementalData/>").is_err());
    }

    #[test]
    fn entities_in_names_are_resolved() {
        let xml = r#"<ldml><localeDisplayNames><territories>
            <territory type="BA">Bosnia &amp; Herzegovina</territory>
            <territory type="BA" alt="short">Bosnia</territory>
            <territory type="CI">C&#xF4;te d’Ivoire</territory>
        </territories></localeDisplayNames></ldml>"#;

        let names = territory_names(xml).unwrap();
        assert_eq!(names["BA"], "Bosnia & Herzegovina");
        assert_eq!(names["CI"], "Côte d’Ivoire");
    }
}

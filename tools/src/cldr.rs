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
//!   each territory (`weekData`, `timeData`, `measurementData`).
//! * `common/main/en.xml`: the English names of countries and regions.
//! * `date-patterns.tsv`: the gregorian date and time patterns of each locale
//!   in `common/main`, taken from the files of the release (see
//!   [`DatePatterns`]). Like the listing below, it is a digest, not a file of
//!   the release.
//! * `main-locales.txt`: the names of the locales in `common/main`, one per
//!   line. It is the release's file listing, not a file of the release:
//!   the locale table needs the names alone, not the 1000-odd files.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read as _};

use anyhow::{Context, Result, anyhow, bail};
use quick_xml::XmlVersion;
use quick_xml::events::Event;

/// The pinned CLDR release. Bumping it is: change this, run
/// `cargo run -p tools -- download-cldr`, regenerate, review the diff.
pub const VERSION: &str = "48.2";

/// Where the pinned release is downloaded from.
pub fn url() -> String {
    format!("https://unicode.org/Public/cldr/{VERSION}/cldr-common-{VERSION}.zip")
}

/// The files vendored verbatim, by their path in the release.
pub const VENDORED: &[&str] = &[REGION_VALIDITY, SUPPLEMENTAL_DATA, ENGLISH];

pub const REGION_VALIDITY: &str = "common/validity/region.xml";
pub const SUPPLEMENTAL_DATA: &str = "common/supplemental/supplementalData.xml";
pub const ENGLISH: &str = "common/main/en.xml";

/// The listing of `common/main`, written by the download.
pub const MAIN_LOCALES: &str = "main-locales.txt";

/// The date and time patterns of each locale, written by the download.
pub const DATE_PATTERNS: &str = "date-patterns.tsv";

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

/// Pull the vendored files out of a downloaded release archive, as pairs of
/// a path relative to `data/cldr/` and its contents.
pub fn extract(zip: &[u8]) -> Result<Vec<(String, String)>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).context("Opening the CLDR archive")?;

    let names = archive
        .file_names()
        .map(|name| Ok(name?.into_owned()))
        .collect::<Result<BTreeSet<_>>>()
        .context("Reading CLDR archive file names")?;

    // The archive may or may not put everything in a top-level directory.
    let prefix = names
        .iter()
        .find_map(|name| name.strip_suffix(REGION_VALIDITY))
        .with_context(|| anyhow!("The archive has no {REGION_VALIDITY}"))?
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
        .with_context(|| {
            anyhow!("The archive has no license file, looked for {LICENSE_NAMES:?}")
        })?;

    files.push((LICENSE.to_owned(), read(&mut archive, &license)?));

    let main = format!("{prefix}common/main/");
    let mut listing = format!(
        "# The locales in common/main of CLDR {VERSION} ({}).\n\
         # Written by `cargo run -p tools -- download-cldr`; do not edit by hand.\n",
        url()
    );

    for name in &names {
        if let Some(stem) = name
            .strip_prefix(&main)
            .and_then(|name| name.strip_suffix(".xml"))
            && !stem.contains('/')
        {
            listing.push_str(stem);
            listing.push('\n');
        }
    }

    files.push((MAIN_LOCALES.to_owned(), listing));

    let mut patterns = format!(
        "# The gregorian date and time patterns of each locale in common/main of CLDR {VERSION}:\n\
         # the locale, then the full, long, medium and short date and time patterns.\n\
         # An empty column is inherited. Written by `cargo run -p tools -- download-cldr`; do not edit by hand.\n"
    );

    for name in &names {
        let Some(stem) = name
            .strip_prefix(&main)
            .and_then(|name| name.strip_suffix(".xml"))
            .filter(|stem| !stem.contains('/'))
        else {
            continue;
        };

        let xml = read(&mut archive, name)?;
        let found = date_patterns(&xml).with_context(|| anyhow!("Reading {name}"))?;

        if found.iter().any(Option::is_some) {
            patterns.push_str(stem);

            for pattern in &found {
                patterns.push('\t');
                patterns.push_str(pattern.as_deref().unwrap_or_default());
            }

            patterns.push('\n');
        }
    }

    files.push((DATE_PATTERNS.to_owned(), patterns));
    files.push((VERSION_FILE.to_owned(), format!("{VERSION}\n")));
    Ok(files)
}

fn read(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<String> {
    let mut file = archive
        .by_name(name)
        .with_context(|| anyhow!("The archive has no {name}"))?;

    let mut out = String::new();
    file.read_to_string(&mut out)
        .with_context(|| anyhow!("Reading {name} from the archive"))?;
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

    let regular = validity
        .get("regular")
        .context("region.xml lists no regular regions")?;

    // The primary (not grouping, not deprecated) group directly containing
    // each region.
    let mut parent = BTreeMap::<&str, &str>::new();

    for group in groups.iter().filter(|g| g.primary) {
        for child in &group.contains {
            if let Some(existing) = parent.insert(child, &group.code) {
                bail!(
                    "{child} is in two primary containment groups, {existing} and {}",
                    group.code
                );
            }
        }
    }

    let region = |code: &str| -> Result<Option<Region>> {
        let Ok(numeric) = code.parse::<u16>() else {
            return Ok(None);
        };

        let name = names
            .get(code)
            .with_context(|| anyhow!("en.xml has no name for region {code}"))?;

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
            .with_context(|| anyhow!("en.xml has no name for {alpha2}"))?;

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
        bail!("No ISO 3166-1 countries found in the CLDR data");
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
/// `en_US` or `sr_Latn_RS` (script and variant subtags are dropped). Locales
/// without a territory, `root`, and those whose territory is a numeric
/// macro-region such as `es_419` are left out.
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
            .filter(|part| part.len() == 2 && part.bytes().all(|b| b.is_ascii_uppercase()));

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
            .context("A region validity entry without idStatus")?;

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
        bail!("Unsupported range in region.xml: {token:?}");
    };

    if from > to {
        bail!("Backwards range in region.xml: {token:?}");
    }

    for last in *from..=*to {
        let mut code = first.to_vec();
        code.push(last);
        out.insert(String::from_utf8(code).context("A non-ASCII range")?);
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
            .context("A territoryCodes entry without type")?;

        let numeric = element
            .attr("numeric")
            .filter(|n| !n.is_empty())
            .map(|n| {
                n.parse::<u16>()
                    .with_context(|| anyhow!("Numeric code {n:?} of {code}"))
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

        let code = element.attr("type").context("A group without type")?;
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
                let count = element.attr("count").context("A minDays without count")?;
                let count = count
                    .parse::<u8>()
                    .with_context(|| anyhow!("minDays count {count:?}"))?;

                for territory in territories.split_whitespace() {
                    if out.min_days.insert(territory.to_owned(), count).is_some() {
                        bail!("minDays lists {territory} twice");
                    }
                }

                continue;
            }
            "firstDay" => (element.attr("day"), &mut out.first_day),
            "weekendStart" => (element.attr("day"), &mut out.weekend_start),
            "weekendEnd" => (element.attr("day"), &mut out.weekend_end),
            _ => continue,
        };

        let day = value.with_context(|| anyhow!("A {name} without day"))?;

        for territory in territories.split_whitespace() {
            if map.insert(territory.to_owned(), day.to_owned()).is_some() {
                bail!("{name} lists {territory} twice");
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
            .context("An hours entry without preferred")?;
        let allowed = element.attr("allowed").unwrap_or(preferred);
        let regions = element
            .attr("regions")
            .context("An hours entry without regions")?;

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
/// (`units.xml`); it is still present in 48.2.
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
                bail!("Unknown measurementSystem category {category:?}")
            }
            _ => continue,
        };

        let value = element
            .attr("type")
            .with_context(|| anyhow!("A {name} without type"))?;
        let territories = element
            .attr("territories")
            .with_context(|| anyhow!("A {name} without territories"))?;

        for territory in territories.split_whitespace() {
            if map.insert(territory.to_owned(), value.to_owned()).is_some() {
                bail!("{name} lists {territory} twice");
            }
        }
    }

    Ok(out)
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

        let code = element.attr("type").context("A territory without type")?;
        out.insert(code.to_owned(), element.text.trim().to_owned());
    }

    Ok(out)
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
            other => bail!("Unknown format length {other:?}"),
        };

        if element.text.contains(['\t', '\n']) {
            bail!("The pattern {:?} has a tab or newline", element.text);
        }

        out[base + offset] = Some(element.text.clone());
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
        let mut patterns = DatePatterns::default();
        let mut count = 0;

        for (slot, column) in patterns.iter_mut().zip(&mut columns) {
            *slot = (!column.is_empty()).then(|| column.to_owned());
            count += 1;
        }

        if count != 8 || columns.next().is_some() {
            bail!("{DATE_PATTERNS}: {locale:?} does not have eight patterns");
        }

        if out.insert(locale.to_owned(), patterns).is_some() {
            bail!("{DATE_PATTERNS}: {locale:?} is listed twice");
        }
    }

    if !out.contains_key("root") {
        bail!("{DATE_PATTERNS} has no root locale");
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
            .context("A parentLocale without parent")?;
        let locales = element.attr("locales").unwrap_or_default();

        for locale in locales.split_whitespace() {
            out.insert(locale.to_owned(), parent.to_owned());
        }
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
            .with_context(|| anyhow!("Parsing XML at byte {}", reader.buffer_position()))?;

        let empty = matches!(event, Event::Empty(_));

        match event {
            Event::Start(start) | Event::Empty(start) => {
                let parent = stack.last().map(|e| e.name.clone()).unwrap_or_default();
                let name = start.name().as_ref().to_owned();

                let mut attrs = Vec::new();

                for attr in start.attributes() {
                    let attr = attr?;
                    attrs.push((
                        attr.key.as_ref().to_owned(),
                        attr.normalized_value(XmlVersion::Implicit1_0)?.into_owned(),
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
                out.push(stack.pop().context("Unbalanced XML")?);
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

                if let Some(c) = reference.resolve_char_ref()? {
                    element.text.push(c);
                    continue;
                }

                let c = match &*reference {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "quot" => '"',
                    "apos" => '\'',
                    other => bail!("Unknown XML entity &{other};"),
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

    #[test]
    fn main_locales_keep_those_with_a_territory() {
        let listing = "# comment\nroot\nen\nen_US\nen_001\nes_419\nsr_Latn_RS\nca_ES_VALENCIA\nyue_Hant_HK\nzh_Hans\n";

        let found = main_locales(listing)
            .into_iter()
            .map(|l| (l.language, l.territory))
            .collect::<Vec<_>>();

        assert_eq!(
            found,
            [("en", "US"), ("sr", "RS"), ("ca", "ES"), ("yue", "HK")]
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

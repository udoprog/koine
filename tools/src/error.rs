use std::fmt;
use std::io;
use std::num::{ParseFloatError, ParseIntError, TryFromIntError};
use std::path::PathBuf;
use std::string::FromUtf8Error;

use quick_xml::events::attributes::AttrError;
use zip::result::ZipError;

use crate::cldr::{self, NameGroup};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

impl From<fmt::Error> for Error {
    fn from(error: fmt::Error) -> Self {
        Self {
            message: Message::Formatting,
            source: Some(Box::new(Source::from(error))),
        }
    }
}

#[derive(Debug, because::Source)]
enum Source {
    Error(Error),
    Attribute(AttrError),
    Csv(csv::Error),
    Format(fmt::Error),
    Http(reqwest::Error),
    Float(ParseFloatError),
    Int(ParseIntError),
    Io(io::Error),
    Json(serde_json::Error),
    TryFromInt(TryFromIntError),
    Utf8(FromUtf8Error),
    Xml(quick_xml::Error),
    Zip(ZipError),
}

#[derive(because::Message)]
pub enum Message {
    #[message("Alias path {path:?} points at {target:?}")]
    AliasTarget { path: String, target: String },
    #[message("The aliases of {group:?} in {id} or its parents loop")]
    AliasLoop { group: NameGroup, id: String },
    #[message("An alias without path")]
    AliasWithoutPath,
    #[message("The archive has no {0}")]
    ArchiveMissing(String),
    #[message("The archive has no license file, looked for {0:?}")]
    ArchiveWithoutLicense(&'static [&'static str]),
    #[message("Backwards range in region.xml: {0:?}")]
    BackwardsRange(String),
    #[message(
        "The vendored CLDR data is version {found}, but the tools pin {pinned}; run `cargo run -p tools -- download-cldr`"
    )]
    CldrVersion { found: String, pinned: &'static str },
    #[message("Creating {0}")]
    Creating(PathBuf),
    #[message("koine-data/Cargo.toml has no version such as 1.0.0+20261224")]
    DataVersion,
    #[message("The day period rules of {locales} leave out hour {hour}")]
    DayPeriodHour { locales: String, hour: usize },
    #[message("Unsupported day period rule for {0:?}")]
    DayPeriodRule(String),
    #[message("A dayPeriodRules without locales")]
    DayPeriodRulesWithoutLocales,
    #[message("dayPeriods.xml has no rules for root")]
    DayPeriodRulesWithoutRoot,
    #[message("The downloaded CLDR release")]
    DownloadedCldr,
    #[message("The downloaded ISO 639-3 table")]
    DownloadedLanguages,
    #[message("The downloaded ISO 639-3 table is not UTF-8")]
    DownloadedLanguagesNotUtf8,
    #[message("Downloading {0}")]
    Downloading(String),
    #[message("Two countries have the alpha-3 code {0:?}")]
    DuplicateAlpha3(String),
    #[message("Two languages have the code {0:?}")]
    DuplicateLanguageCode(String),
    #[message("Dataset is empty")]
    EmptyDataset,
    #[message("The listing of common/main names no locale")]
    EmptyMainListing,
    #[message("Empty ref name at line {0}")]
    EmptyRefName(usize),
    #[message("locale-flags.csv has {0:?}, which is not a known locale without a country")]
    FlagLocale(String),
    #[message("locale-flags.csv gives {locale} the flag of {country} twice")]
    FlagTwice { locale: String, country: String },
    #[message("locale-flags.csv gives {0} no flags")]
    NoFlags(String),
    #[message("CLDR has no country for {0}, so add it to locale-flags.csv by hand")]
    NoFlagsToSeed(String),
    #[message(
        "locale-flags.csv has no flags for {0}; add them with `cargo run -p tools -- seed-flags`"
    )]
    FlagsMissing(String),
    #[message(
        "locale-flags.csv lacks flags from CLDR; add them with `cargo run -p tools -- seed-flags`"
    )]
    FlagsNotSeeded,
    #[message("A territory or languagePopulation lacks an attribute")]
    LanguagePopulationIncomplete,
    #[message("supplementalData.xml has no official languages")]
    NoOfficialLanguages,
    #[message("{0:?} is not a population")]
    Population(String),
    #[message("Formatting a generated table")]
    Formatting,
    #[message("A group without type")]
    GroupWithoutType,
    #[message("An hours entry without preferred")]
    HoursWithoutPreferred,
    #[message("An hours entry without regions")]
    HoursWithoutRegions,
    #[message("{0:?} is not a code which can be indexed")]
    IndexCode(String),
    #[message("Two entries of an index have the key {0:#x}")]
    IndexDuplicate(u64),
    #[message("No perfect hash was found for {0}")]
    IndexUnsolved(String),
    #[message("Invalid language id at line {line}: {id:?}")]
    InvalidLanguageId { line: usize, id: String },
    #[message("Invalid language type at line {0}")]
    InvalidLanguageType(usize),
    #[message("Invalid scope at line {0}")]
    InvalidScope(usize),
    #[message("A likelySubtag without from or to")]
    LikelySubtagIncomplete,
    #[message("{name} lists {territory} twice")]
    ListedTwice { name: String, territory: String },
    #[message("minDays count {0:?}")]
    MinDaysCount(String),
    #[message("A minDays without count")]
    MinDaysWithoutCount,
    #[message("The name {0:?} is empty, starts with = or has a tab or newline")]
    Name(String),
    #[message("{file}: {0:?} has the wrong number of names", file = cldr::DATE_NAMES)]
    NameCount(String),
    #[message("{file}: {0:?} lists a group twice", file = cldr::DATE_NAMES)]
    NameGroupTwice(String),
    #[message("{file}: {0:?} is too short", file = cldr::DATE_NAMES)]
    NameLineTooShort(String),
    #[message("{file} has no root locale", file = cldr::DATE_NAMES)]
    NamesWithoutRoot,
    #[message("No CLDR data is vendored; run `cargo run -p tools -- download-cldr`")]
    NoCldrData,
    #[message("No valid locale combinations found")]
    NoCombinations,
    #[message("No ISO 3166-1 countries found in the CLDR data")]
    NoCountries,
    #[message("en.xml names no scripts")]
    NoScripts,
    #[message("The tools crate is not inside a repository")]
    NoRepositoryRoot,
    #[message("Dataset has no data rows")]
    NoDataRows,
    #[message("No name {position} of {group:?} for {id} or its parents")]
    NoDateName {
        position: usize,
        group: NameGroup,
        id: String,
    },
    #[message("likelySubtags.xml settles on none of {0}")]
    NoLikelyLocale(String),
    #[message("likelySubtags.xml gives no regions")]
    NoLikelyRegions,
    #[message("likelySubtags.xml gives no scripts")]
    NoLikelyScripts,
    #[message("No pattern {position} for {id} or its parents")]
    NoPattern { position: usize, id: String },
    #[message("region.xml lists no regular regions")]
    NoRegularRegions,
    #[message("en.xml has no name for region {0}")]
    NoRegionName(String),
    #[message("en.xml has no name for {0}")]
    NoTerritoryName(String),
    #[message("CLDR gives no world (001) value for {0}")]
    NoWorldValue(String),
    #[message("A non-ASCII range")]
    NonAsciiRange,
    #[message("Nothing extracted for {0}")]
    NothingExtracted(String),
    #[message("Numbering the entries of a generated table")]
    Numbering,
    #[message("Numeric code {numeric:?} of {code}")]
    NumericCode { numeric: String, code: String },
    #[message("Opening the CLDR archive")]
    OpeningArchive,
    #[message("Out of date: {0}. Run `cargo run -p tools` and review the diff.")]
    OutOfDate(String),
    #[message("A parentLocale without parent")]
    ParentLocaleWithoutParent,
    #[message("Parsing the listing of common/main")]
    ParsingMainListing,
    #[message("Parsing row at line {0}")]
    ParsingRow(usize),
    #[message("Parsing XML at byte {0}")]
    ParsingXml(u64),
    #[message("{file}: {0:?} does not have eight patterns", file = cldr::DATE_PATTERNS)]
    PatternCount(String),
    #[message("{file}: {0:?} is listed twice", file = cldr::DATE_PATTERNS)]
    PatternTwice(String),
    #[message("The pattern {0:?} has a tab or newline")]
    PatternWhitespace(String),
    #[message("{file} has no root locale", file = cldr::DATE_PATTERNS)]
    PatternsWithoutRoot,
    #[message("Reading {0}")]
    Reading(PathBuf),
    #[message("Reading CLDR archive file names")]
    ReadingArchiveNames,
    #[message("Reading {0} from the archive")]
    ReadingFromArchive(String),
    #[message("Reading row #{0} of locale-flags.csv")]
    ReadingFlags(usize),
    #[message("Reading {0}")]
    ReadingNamed(String),
    #[message("The language subtag registry gives {0} two preferred tags")]
    RegistryConflict(String),
    #[message("The downloaded language subtag registry")]
    DownloadedRegistry,
    #[message("The downloaded language subtag registry is not UTF-8")]
    DownloadedRegistryNotUtf8,
    #[message("A record of the language subtag registry lacks a field")]
    RegistryRecord,
    #[message("The language subtag registry gives no preferred tags")]
    RegistryWithoutAliases,
    #[message("The language subtag registry has no File-Date")]
    RegistryWithoutDate,
    #[message("{0} names the same locale as another")]
    SameLocale(String),
    #[message("en.xml names a script {0:?}, which is not an ISO 15924 code")]
    ScriptCode(String),
    #[message("A script without type")]
    ScriptWithoutType,
    #[message("A territoryCodes entry without type")]
    TerritoryCodesWithoutType,
    #[message("A territory without type")]
    TerritoryWithoutType,
    #[message("The listing of common/main is truncated")]
    TruncatedMainListing,
    #[message("{child} is in two primary containment groups, {existing} and {code}")]
    TwoPrimaryGroups {
        child: String,
        existing: String,
        code: String,
    },
    #[message("Unbalanced XML")]
    UnbalancedXml,
    #[message(
        "locale-flags.csv gives {locale} the flag of {country:?}, which is not an ISO 3166-1 country in the vendored CLDR data"
    )]
    UnknownCountry { locale: String, country: String },
    #[message("Unknown weekData day {0:?}")]
    UnknownDay(String),
    #[message("Unknown XML entity &{0};")]
    UnknownEntity(String),
    #[message("Unknown timeData hour symbol {0:?}")]
    UnknownHourSymbol(String),
    #[message("Unknown language type code: {0}")]
    UnknownLanguageType(String),
    #[message("Unknown format length {0:?}")]
    UnknownLength(String),
    #[message("Unknown measurementSystem category {0:?}")]
    UnknownMeasurementCategory(String),
    #[message("Unknown measurementSystem {0:?}")]
    UnknownMeasurementSystem(String),
    #[message("Unknown name context {0:?}")]
    UnknownNameContext(String),
    #[message("{file}: unknown context or width {0:?}", file = cldr::DATE_NAMES)]
    UnknownNameKey(String),
    #[message("Unknown name kind {0:?}")]
    UnknownNameKind(String),
    #[message("Unknown paperSize {0:?}")]
    UnknownPaperSize(String),
    #[message("Unknown scope code: {0}")]
    UnknownScope(String),
    #[message("{file}: unreadable alias {0:?}", file = cldr::DATE_NAMES)]
    UnreadableAlias(String),
    #[message("Unreadable alias path {0:?}")]
    UnreadableAliasPath(String),
    #[message("Unsupported range in region.xml: {0:?}")]
    UnsupportedRange(String),
    #[message("A region validity entry without idStatus")]
    ValidityWithoutStatus,
    #[message("A {0} without day")]
    WithoutDay(String),
    #[message("A {0} without territories")]
    WithoutTerritories(String),
    #[message("A {0} without type")]
    WithoutType(String),
    #[message("Writing {0}")]
    Writing(PathBuf),
}

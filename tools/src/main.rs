//! Downloads koine's vendored source data and regenerates its tables.
//!
//! Updating koine's data is: `cargo run -p tools -- download`, then
//! `cargo run -p tools`, then review the diff. When a table changes, that
//! also raises the patch version of koine-data and dates it today.
//! `data/locale-flags.csv` is maintained by hand. Only `seed-flags` writes it, to
//! add the flags from CLDR it lacks after those it has, which it never changes.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use because::Context;
use clap::{Parser, Subcommand};

use self::error::{Message, Result};

mod cldr;
mod error;
mod generate;
mod index;
// The lookup of koine-data, to build its indexes with the same hash.
#[allow(dead_code)]
#[path = "../../koine-data/src/phf.rs"]
mod phf;
mod registry;
mod version;

// Vendored source data, downloaded by the `download*` commands.
const LANGUAGES_TAB: &str = "data/language/iso-639-3.tab";
/// The files taken from the pinned Unicode CLDR release; see `cldr.rs`.
const REGISTRY: &str = "data/language/language-subtag-registry";
const CLDR_DIR: &str = "data/cldr";

// Hand-maintained source data. Only `seed-flags` writes it, to add what it lacks.
const LOCALE_FLAGS: &str = "data/locale-flags.csv";

/// Its version is raised when a table changes.
const DATA_MANIFEST: &str = "koine-data/Cargo.toml";

// Generated, committed table modules, all in `DATA_SRC`.
const DATA_SRC: &str = "koine-data/src/";
const LANGUAGE_GENERATED: &str = "koine-data/src/language/generated.rs";
const COUNTRY_GENERATED: &str = "koine-data/src/country/generated.rs";
const REGION_GENERATED: &str = "koine-data/src/region/generated.rs";
const SCRIPT_GENERATED: &str = "koine-data/src/script/generated.rs";
const LOCALE_GENERATED: &str = "koine-data/src/locale/generated.rs";
const FLAG_GENERATED: &str = "koine-data/src/flag/generated.rs";
const TAG_GENERATED: &str = "koine-data/src/tag/generated.rs";
const DEFAULTS_GENERATED: &str = "koine-data/src/defaults/generated.rs";
const DATES_GENERATED: &str = "koine-data/src/dates/generated.rs";
const DATE_NAMES_GENERATED: &str = "koine-data/src/dates/names/generated.rs";

/// Download koine's vendored source data and regenerate its tables. With no
/// subcommand it regenerates every table from the committed data files.
#[derive(Parser)]
#[command(about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Fail instead of writing when a generated table is out of date.
    #[arg(long, global = true)]
    check: bool,
    /// Read the CLDR files from this directory instead of `data/cldr`.
    #[arg(long, global = true)]
    cldr_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Regenerate every table from the committed data files (the default).
    Generate,
    /// Regenerate `koine-data/src/language/generated.rs`.
    Language,
    /// Regenerate `koine-data/src/country/generated.rs`.
    Country,
    /// Regenerate `koine-data/src/region/generated.rs`.
    Region,
    /// Regenerate `koine-data/src/script/generated.rs`.
    Script,
    /// Regenerate `koine-data/src/locale/generated.rs`.
    Locale,
    /// Regenerate `koine-data/src/flag/generated.rs`.
    Flag,
    /// Add the flags from CLDR which `data/locale-flags.csv` lacks, after those it
    /// has for a language. With `--check`, list them and fail instead. Regenerate
    /// afterwards and review the diff.
    SeedFlags,
    /// Regenerate `koine-data/src/tag/generated.rs`.
    Tag,
    /// Regenerate `koine-data/src/defaults/generated.rs`.
    Defaults,
    /// Regenerate `koine-data/src/dates/generated.rs` and `koine-data/src/dates/names/generated.rs`.
    Dates,
    /// Download the ISO 639-3 table into `data/language/iso-639-3.tab`.
    DownloadLanguages,
    /// Download the IANA language subtag registry into
    /// `data/language/language-subtag-registry`.
    DownloadRegistry,
    /// Download the pinned Unicode CLDR release and vendor the files the
    /// country, script, locale, defaults and dates tables need into `data/cldr/`.
    DownloadCldr,
    /// Download every data file. Regenerate afterwards and review the diff.
    Download,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            _ = writeln!(io::stderr(), "Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let root = workspace_root()?;
    let cldr_dir = cli.cldr_dir.clone().unwrap_or_else(|| root.join(CLDR_DIR));

    let mut out = Output {
        root: &root,
        cldr_dir: &cldr_dir,
        check: cli.check,
        stale: Vec::new(),
        tables_changed: false,
    };

    match &cli.command {
        None | Some(Command::Generate) => {
            generate_language(&mut out)?;
            generate_country(&mut out)?;
            generate_region(&mut out)?;
            generate_script(&mut out)?;
            generate_locale(&mut out)?;
            generate_flag(&mut out)?;
            generate_tag(&mut out)?;
            generate_defaults(&mut out)?;
            generate_dates(&mut out)?;
        }
        Some(Command::Language) => generate_language(&mut out)?,
        Some(Command::Country) => generate_country(&mut out)?,
        Some(Command::Region) => generate_region(&mut out)?,
        Some(Command::Script) => generate_script(&mut out)?,
        Some(Command::Locale) => generate_locale(&mut out)?,
        Some(Command::Flag) => generate_flag(&mut out)?,
        Some(Command::SeedFlags) => seed_flags(&mut out)?,
        Some(Command::Tag) => generate_tag(&mut out)?,
        Some(Command::Defaults) => generate_defaults(&mut out)?,
        Some(Command::Dates) => generate_dates(&mut out)?,
        Some(Command::DownloadLanguages) => download_languages(&mut out)?,
        Some(Command::DownloadRegistry) => download_registry(&mut out)?,
        Some(Command::DownloadCldr) => download_cldr(&mut out)?,
        Some(Command::Download) => {
            download_languages(&mut out)?;
            download_registry(&mut out)?;
            download_cldr(&mut out)?;
        }
    }

    if out.tables_changed {
        let today = jiff::ZonedDateTime::now().strftime("%Y%m%d").to_string();

        if let Some((manifest, version)) = version::raise(&out.read(DATA_MANIFEST)?, &today)? {
            out.write(DATA_MANIFEST, &manifest)?;
            _ = writeln!(io::stdout(), "Raised koine-data to {version}");
        }
    }

    if !out.stale.is_empty() {
        return Err(Message::OutOfDate(out.stale.join(", ")).into());
    }

    Ok(())
}

/// The repository root, from this crate's manifest dir (`<root>/tools`) at
/// compile time, so paths don't depend on the current directory.
fn workspace_root() -> Result<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context(Message::NoRepositoryRoot)?;

    Ok(root.to_path_buf())
}

fn generate_language(out: &mut Output<'_>) -> Result<()> {
    let module = generate::language_module(&out.read(LANGUAGES_TAB)?)?;
    out.write(LANGUAGE_GENERATED, &module)
}

fn generate_flag(out: &mut Output<'_>) -> Result<()> {
    let module = generate::flag_module(&out.read(LOCALE_FLAGS)?, &flag_codes(out)?)?;
    out.write(FLAG_GENERATED, &module)
}

fn seed_flags(out: &mut Output<'_>) -> Result<()> {
    let (csv, added) = generate::seed_flags(
        &out.read(LOCALE_FLAGS)?,
        &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
        &out.read_cldr(cldr::LIKELY_SUBTAGS)?,
        &flag_codes(out)?,
    )?;

    for (locale, flags) in &added {
        let verb = if out.check { "lacks" } else { "gains" };
        _ = writeln!(io::stdout(), "{locale} {verb} {}", flags.join(" "));
    }

    if out.check && !added.is_empty() {
        return Err(Message::FlagsNotSeeded.into());
    }

    out.write(LOCALE_FLAGS, &csv)
}

fn flag_codes(out: &Output<'_>) -> Result<generate::FlagCodes> {
    let scripts = cldr::scripts(&out.read_cldr(cldr::ENGLISH)?)?;

    Ok(generate::FlagCodes {
        languages: generate::language_codes(&out.read(LANGUAGES_TAB)?)?,
        scripts: scripts.into_iter().map(|s| s.code).collect(),
        regions: regions(out)?,
        countries: countries(out)?.into_iter().map(|c| c.alpha2).collect(),
    })
}

fn generate_country(out: &mut Output<'_>) -> Result<()> {
    let countries = countries(out)?;
    out.write(COUNTRY_GENERATED, &generate::country_module(&countries)?)
}

fn generate_region(out: &mut Output<'_>) -> Result<()> {
    let regions = regions(out)?;
    out.write(REGION_GENERATED, &generate::region_module(&regions)?)
}

fn generate_script(out: &mut Output<'_>) -> Result<()> {
    let scripts = cldr::scripts(&out.read_cldr(cldr::ENGLISH)?)?;
    out.write(SCRIPT_GENERATED, &generate::script_module(&scripts)?)
}

fn generate_locale(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let regions = regions(out)?;
    let listing = out.read_cldr(cldr::MAIN_LOCALES)?;

    out.write(
        LOCALE_GENERATED,
        &generate::locale_module(&listing, &languages, &regions)?,
    )
}

fn generate_tag(out: &mut Output<'_>) -> Result<()> {
    let registry = registry::parse(&out.read(REGISTRY)?)?;
    out.write(TAG_GENERATED, &generate::tag_module(&registry)?)
}

fn generate_defaults(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let regions = regions(out)?;

    out.write(
        DEFAULTS_GENERATED,
        &generate::defaults_module(
            &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
            &out.read_cldr(cldr::LIKELY_SUBTAGS)?,
            &out.read_cldr(cldr::MAIN_LOCALES)?,
            &languages,
            &regions,
        )?,
    )
}

fn generate_dates(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let regions = regions(out)?;

    out.write(
        DATES_GENERATED,
        &generate::dates_module(
            &out.read_cldr(cldr::DATE_PATTERNS)?,
            &out.read_cldr(cldr::MAIN_LOCALES)?,
            &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
            &out.read_cldr(cldr::LIKELY_SUBTAGS)?,
            &languages,
            &regions,
        )?,
    )?;

    out.write(
        DATE_NAMES_GENERATED,
        &generate::date_names_module(
            &out.read_cldr(cldr::DATE_NAMES)?,
            &out.read_cldr(cldr::DAY_PERIODS)?,
            &out.read_cldr(cldr::MAIN_LOCALES)?,
            &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
            &out.read_cldr(cldr::LIKELY_SUBTAGS)?,
            &languages,
            &regions,
        )?,
    )
}

fn regions(out: &Output<'_>) -> Result<generate::Regions> {
    cldr::regions(
        &out.read_cldr(cldr::REGION_VALIDITY)?,
        &out.read_cldr(cldr::ENGLISH)?,
    )
}

fn countries(out: &Output<'_>) -> Result<Vec<cldr::Country>> {
    cldr::countries(
        &out.read_cldr(cldr::REGION_VALIDITY)?,
        &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
        &out.read_cldr(cldr::ENGLISH)?,
    )
}

fn download_languages(out: &mut Output<'_>) -> Result<()> {
    let body = download(generate::LANGUAGES_URL, "the ISO 639-3 table")?;
    let body = String::from_utf8(body).context(Message::DownloadedLanguagesNotUtf8)?;
    generate::validate_languages(&body).context(Message::DownloadedLanguages)?;
    out.write(LANGUAGES_TAB, &body)
}

fn download_registry(out: &mut Output<'_>) -> Result<()> {
    let body = download(registry::URL, "the IANA language subtag registry")?;
    let body = String::from_utf8(body).context(Message::DownloadedRegistryNotUtf8)?;
    registry::parse(&body).context(Message::DownloadedRegistry)?;
    out.write(REGISTRY, &body)
}

fn download_cldr(out: &mut Output<'_>) -> Result<()> {
    let zip = download(&cldr::url(), &format!("Unicode CLDR {}", cldr::VERSION))?;
    let listing = download(
        &cldr::main_url(),
        &format!("the locales of Unicode CLDR {}", cldr::VERSION),
    )?;
    let files = cldr::extract(&zip, &cldr::main_names(&listing)?)?;

    // Check the new files make a table before any of them is written.
    let find = |name: &str| {
        files
            .iter()
            .find(|(path, _)| path == name)
            .map(|(_, body)| body.as_str())
            .with_context(|| Message::NothingExtracted(name.to_owned()))
    };

    cldr::countries(
        find(cldr::REGION_VALIDITY)?,
        find(cldr::SUPPLEMENTAL_DATA)?,
        find(cldr::ENGLISH)?,
    )
    .context(Message::DownloadedCldr)?;

    cldr::regions(find(cldr::REGION_VALIDITY)?, find(cldr::ENGLISH)?)
        .context(Message::DownloadedCldr)?;
    cldr::likely_scripts(find(cldr::LIKELY_SUBTAGS)?).context(Message::DownloadedCldr)?;
    cldr::scripts(find(cldr::ENGLISH)?).context(Message::DownloadedCldr)?;
    cldr::date_pattern_rows(find(cldr::DATE_PATTERNS)?).context(Message::DownloadedCldr)?;
    cldr::date_name_rows(find(cldr::DATE_NAMES)?).context(Message::DownloadedCldr)?;
    cldr::day_period_rules(find(cldr::DAY_PERIODS)?).context(Message::DownloadedCldr)?;

    for (path, body) in &files {
        out.write(&format!("{CLDR_DIR}/{path}"), body)?;
    }

    Ok(())
}

fn download(url: &str, what: &str) -> Result<Vec<u8>> {
    _ = writeln!(io::stdout(), "Downloading {what} from {url}");

    // GitHub refuses requests without a user agent.
    let body = reqwest::blocking::Client::builder()
        .user_agent("reqwest")
        .build()
        .and_then(|client| client.get(url).send())
        .and_then(|response| response.error_for_status())
        .with_context(|| Message::Downloading(what.to_owned()))?
        .bytes()
        .with_context(|| Message::ReadingNamed(what.to_owned()))?;

    Ok(body.to_vec())
}

/// Where files are read from and written to.
struct Output<'a> {
    root: &'a Path,
    cldr_dir: &'a Path,
    /// Record out-of-date files in `stale` instead of writing them.
    check: bool,
    stale: Vec<String>,
    /// Whether a generated table was written.
    tables_changed: bool,
}

impl Output<'_> {
    /// Read a vendored CLDR file, checking first that the vendored release is
    /// the pinned one.
    fn read_cldr(&self, relative: &str) -> Result<String> {
        let version = read(&self.cldr_dir.join(cldr::VERSION_FILE)).context(Message::NoCldrData)?;

        if version.trim() != cldr::VERSION {
            return Err(Message::CldrVersion {
                found: version.trim().to_owned(),
                pinned: cldr::VERSION,
            }
            .into());
        }

        read(&self.cldr_dir.join(relative))
    }

    fn read(&self, relative: &str) -> Result<String> {
        read(&self.root.join(relative))
    }

    /// Write `body` to `relative`, leaving the file alone (and its mtime
    /// untouched) when it already holds exactly that.
    fn write(&mut self, relative: &str, body: &str) -> Result<()> {
        let path = self.root.join(relative);

        if fs::read(&path).is_ok_and(|existing| existing == body.as_bytes()) {
            return Ok(());
        }

        if self.check {
            self.stale.push(relative.to_owned());
            return Ok(());
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| Message::Creating(parent.to_path_buf()))?;
        }

        fs::write(&path, body).with_context(|| Message::Writing(path.clone()))?;
        self.tables_changed |= relative.starts_with(DATA_SRC);
        _ = writeln!(io::stdout(), "Wrote {relative}");
        Ok(())
    }
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| Message::Reading(path.to_path_buf()))
}

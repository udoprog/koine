//! Downloads koine's vendored source data and regenerates its tables.
//!
//! Updating koine's data is: `cargo run -p tools -- download`, then
//! `cargo run -p tools`, then review the diff. `data/language/to-3166.csv` is
//! maintained by hand; no command here ever writes it.

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use because::Context;
use clap::{Parser, Subcommand};

use self::error::{Message, Result};

mod cldr;
mod error;
mod generate;

// Vendored source data, downloaded by the `download*` commands.
const LANGUAGES_TAB: &str = "data/language/iso-639-3.tab";
/// The files taken from the pinned Unicode CLDR release; see `cldr.rs`.
const CLDR_DIR: &str = "data/cldr";

// Hand-maintained source data. Read by the regenerate step, never written.
const LANGUAGES_TO_3166: &str = "data/language/to-3166.csv";

// Generated, committed table modules.
const LANGUAGE_GENERATED: &str = "src/language/generated.rs";
const COUNTRY_GENERATED: &str = "src/country/generated.rs";
const SCRIPT_GENERATED: &str = "src/script/generated.rs";
const LOCALE_GENERATED: &str = "src/locale/generated.rs";
const DEFAULTS_GENERATED: &str = "src/defaults/generated.rs";
const DATES_GENERATED: &str = "src/dates/generated.rs";
const DATE_NAMES_GENERATED: &str = "src/dates/names/generated.rs";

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
    /// Also write the flag each language ended up with as CSV to this path.
    #[arg(long, global = true)]
    mapping_path: Option<PathBuf>,
    /// Read the CLDR files from this directory instead of `data/cldr`.
    #[arg(long, global = true)]
    cldr_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Regenerate every table from the committed data files (the default).
    Generate,
    /// Regenerate `src/language/generated.rs`.
    Language,
    /// Regenerate `src/country/generated.rs`.
    Country,
    /// Regenerate `src/script/generated.rs`.
    Script,
    /// Regenerate `src/locale/generated.rs`.
    Locale,
    /// Regenerate `src/defaults/generated.rs`.
    Defaults,
    /// Regenerate `src/dates/generated.rs` and `src/dates/names/generated.rs`.
    Dates,
    /// Download the ISO 639-3 table into `data/language/iso-639-3.tab`.
    DownloadLanguages,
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
    };

    match &cli.command {
        None | Some(Command::Generate) => {
            generate_language(&mut out, cli.mapping_path.as_deref())?;
            generate_country(&mut out)?;
            generate_script(&mut out)?;
            generate_locale(&mut out)?;
            generate_defaults(&mut out)?;
            generate_dates(&mut out)?;
        }
        Some(Command::Language) => generate_language(&mut out, cli.mapping_path.as_deref())?,
        Some(Command::Country) => generate_country(&mut out)?,
        Some(Command::Script) => generate_script(&mut out)?,
        Some(Command::Locale) => generate_locale(&mut out)?,
        Some(Command::Defaults) => generate_defaults(&mut out)?,
        Some(Command::Dates) => generate_dates(&mut out)?,
        Some(Command::DownloadLanguages) => download_languages(&mut out)?,
        Some(Command::DownloadCldr) => download_cldr(&mut out)?,
        Some(Command::Download) => {
            download_languages(&mut out)?;
            download_cldr(&mut out)?;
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

fn generate_language(out: &mut Output<'_>, mapping_path: Option<&Path>) -> Result<()> {
    let tab = out.read(LANGUAGES_TAB)?;
    let to_3166 = out.read(LANGUAGES_TO_3166)?;
    let countries = countries(out)?.into_iter().map(|c| c.alpha2).collect();

    let (module, mapping) = generate::language_module(&tab, &to_3166, &countries)?;
    out.write(LANGUAGE_GENERATED, &module)?;

    if let Some(path) = mapping_path {
        let mut o = csv::Writer::from_writer(
            File::create(path).with_context(|| Message::Creating(path.to_path_buf()))?,
        );

        for m in mapping {
            o.serialize(m)
                .with_context(|| Message::Writing(path.to_path_buf()))?;
        }

        o.flush()
            .with_context(|| Message::Writing(path.to_path_buf()))?;
    }

    Ok(())
}

fn generate_country(out: &mut Output<'_>) -> Result<()> {
    let countries = countries(out)?;
    out.write(COUNTRY_GENERATED, &generate::country_module(&countries)?)
}

fn generate_script(out: &mut Output<'_>) -> Result<()> {
    let scripts = cldr::scripts(&out.read_cldr(cldr::ENGLISH)?)?;
    out.write(SCRIPT_GENERATED, &generate::script_module(&scripts)?)
}

fn generate_locale(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let countries = countries(out)?;
    let listing = out.read_cldr(cldr::MAIN_LOCALES)?;

    out.write(
        LOCALE_GENERATED,
        &generate::locale_module(&listing, &languages, &countries)?,
    )
}

fn generate_defaults(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let countries = countries(out)?;
    let supplemental = out.read_cldr(cldr::SUPPLEMENTAL_DATA)?;

    out.write(
        DEFAULTS_GENERATED,
        &generate::defaults_module(&supplemental, &languages, &countries)?,
    )
}

fn generate_dates(out: &mut Output<'_>) -> Result<()> {
    let languages = generate::language_codes(&out.read(LANGUAGES_TAB)?)?;
    let countries = countries(out)?;

    out.write(
        DATES_GENERATED,
        &generate::dates_module(
            &out.read_cldr(cldr::DATE_PATTERNS)?,
            &out.read_cldr(cldr::MAIN_LOCALES)?,
            &out.read_cldr(cldr::SUPPLEMENTAL_DATA)?,
            &out.read_cldr(cldr::LIKELY_SUBTAGS)?,
            &languages,
            &countries,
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
            &countries,
        )?,
    )
}

/// The ISO 3166-1 countries of the vendored CLDR data.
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
        // The hand-maintained mapping has no upstream to restore it from.
        if relative == LANGUAGES_TO_3166 {
            return Err(Message::ReadOnly(relative.to_owned()).into());
        }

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
        _ = writeln!(io::stdout(), "Wrote {relative}");
        Ok(())
    }
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| Message::Reading(path.to_path_buf()))
}

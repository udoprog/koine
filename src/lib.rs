//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/koine-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/koine)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/koine.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/koine)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-koine-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/koine)
//!
//! Locale primitives: ISO 639 languages, ISO 15924 scripts, ISO 3166-1
//! countries, UN M49 regions and the locales combining them, as compact `Copy`
//! value types over generated static tables.
//!
//! [`Language`], [`Script`], [`Country`] and [`Region`] are four bytes and
//! [`Locale`] is eight. They hash and order cheaply, display as their codes
//! (`eng`, `Latn`, `SE`, `419`, `pt-BR`, `es-419`, `zh-Hant-TW`) and parse from
//! them in any case. Each is validated against its table, and reaches the
//! table's entry for names and other codes. The `no_std` tables are generated
//! ahead of time, so building koine runs no build script and reads no files.
//!
//! [`Locale::from_tag`] reads any other language tag, such as a browser's
//! `en-US-u-hc-h23`.
//!
//! <br>
//!
//! ## Examples
//!
//! ```
//! # #[cfg(feature = "locale")]
//! # {
//! use koine::{Country, Language, Locale};
//!
//! let locale: Locale = "sv-se".parse().unwrap();
//! assert_eq!(locale.language(), Language::new(b"swe"));
//! assert_eq!(locale.country(), Country::new(b"SE"));
//! assert_eq!(locale.to_string(), "sv-SE");
//! assert!(locale.is_listed());
//!
//! let language = locale.language().to_iso().unwrap();
//! assert_eq!(language.name(), "Swedish");
//! assert_eq!(language.part1(), Some("sv"));
//!
//! let country = locale.country().to_iso().unwrap();
//! assert_eq!(country.alpha3(), "SWE");
//! # }
//! ```
//!
//! <br>
//!
//! ## Features
//!
//! The default features give you all four types and their tables, with the
//! standard library:
//!
//! ```toml
//! [dependencies]
//! koine = "1.0.0"
//! ```
//!
//! Everything else is opt-in, and you can turn off the defaults to build only
//! what you use (see [Choosing features](#choosing-features)).
//!
//! <br>
//!
//! ### Data tables
//!
//! Each type comes with its own table, so a crate compiles only the tables it
//! uses. The language table, which holds every ISO 639-3 code, is by far the
//! largest.
//!
//! | Feature | Default | What it lets you do |
//! |---|---|---|
//! | `language` | yes | Use [`Language`] and look up any ISO 639-3 language: its ISO 639-1 and 639-2 codes, English name, scope and type. See the [`language` module](crate::language). |
//! | `country` | yes | Use [`Country`] and look up any ISO 3166-1 country: its alpha-2, alpha-3 and numeric codes, English name, and UN M49 region and sub-region. Also use [`Region`], a country or another region a locale can be for, such as `419` (Latin America). See the [`country` module](crate::country) and the [`region` module](crate::region). |
//! | `script` | yes | Use [`Script`] and look up any ISO 15924 script: its code and English name. See the [`script` module](crate::script). |
//! | `locale` | yes | Use [`Locale`], a language with an optional script and region such as `pt-BR`, `es-419` or `zh-Hant-TW`, check whether a language and region form a known locale, and get the flags that can stand for it. Turns on `language`, `script` and `country`. See the [`locale` module](crate::locale). |
//! | `defaults` | no | Look up a country's, region's or locale's conventions from CLDR: first day of the week, weekend, minimum days in the first week, preferred hour cycle, measurement system and paper size. Turns on `country`. See [`defaults`]. |
//! | `dates` | no | Look up a locale's date and time patterns from CLDR (`M/d/yy`, `HH:mm`) at full, long, medium and short length, as strings, and its month, weekday and AM/PM names. Turns on `locale`. See [`dates`]. |
//!
//! <br>
//!
//! ### Integrations
//!
//! Each integration lets you use koine's types directly with another crate.
//! None is on by default.
//!
//! | Feature | What it lets you do |
//! |---|---|
//! | `serde` | Serialize and deserialize koine's types with serde, as their codes (`"eng"`, `"SE"`, `"pt-BR"`). |
//! | `musli02` | Encode and decode koine's types with musli 0.2, as their codes. |
//! | `sqll` | Store koine's types in SQLite with sqll 0.17 or later: bind them as query parameters and read them back from columns. They are stored as integers in a stable format; see [Storage in SQLite](#storage-in-sqlite). |
//! | `jiff` | Format a jiff date, time or date-time with those patterns in a locale, with its month, weekday, day period and era names (`EEEE, MMMM d, y`, `h:mm a`, `Bh:mm`) and Latin digits; zones, which the full and long times have, are an error. Numeric-only patterns (`M/d/yy`, `HH:mm`) also turn into [strtime](jiff::fmt::strtime) formats. Turns on `dates` and `alloc`. See [`dates::Pattern`]. |
//! | `yew023` | Pass koine's types straight to yew 0.23: any of them as an `Html` prop, shown as its code; a [`Country`], [`Region`] or [`Locale`] as an attribute value, giving the English name of the first two and the locale's code; and a [`Country`] or [`Region`] as a list `key`. Turns on `alloc`. |
//!
//! An integration with a crate that is not yet 1.0 is named after the version
//! it supports: `musli02` is musli 0.2 and `yew023` is yew 0.23. Support for a
//! later version gets a feature of its own beside the existing one, so
//! upgrading koine never moves you to a new version of those crates by
//! surprise.
//!
//! <br>
//!
//! ### Platform
//!
//! | Feature | Default | What it lets you do |
//! |---|---|---|
//! | `std` | yes | Use the standard library. Turns on `alloc`. |
//! | `alloc` | with `std` | Use koine in a `no_std` crate that has an allocator. |
//!
//! koine itself needs neither: without them it is `no_std` and does not
//! allocate. Both are passed on to the integrations you turn on, so leaving
//! out `std` builds those without the standard library too.
//!
//! <br>
//!
//! ### Choosing features
//!
//! With `default-features = false`, name every feature you need, `std`
//! included. For example, either of:
//!
//! ```toml
//! [dependencies]
//! # Countries only, with serde, in a crate that uses the standard library.
//! koine = { version = "1.0.0", default-features = false, features = ["std", "country", "serde"] }
//! # Languages only, in a no_std crate without an allocator.
//! koine = { version = "1.0.0", default-features = false, features = ["language"] }
//! ```
//!
//! <br>
//!
//! ## Serialization
//!
//! With the `serde` and `musli02` features, koine's types are serialized as the
//! strings they display as: `"eng"`, `"Latn"`, `"SE"`, `"419"`, `"es-419"`, and
//! `"default"` for a `DEFAULT` value. This is a compatibility promise too.
//!
//! They are read back in any case, and a well-formed code that is not in the
//! tables is kept, so that values you have serialized still read after an update
//! of the data drops a code. A misspelt code such as `"ZZ"` is therefore not an
//! error: for input that has to name a known code, deserialize a string and
//! parse it, or check that `to_iso` finds the code, or each part of a
//! locale. A language code of 2 letters
//! that is not in the table is an error, as only the table can tell which
//! language it is.
//!
//! <br>
//!
//! ## Storage in SQLite
//!
//! With the `sqll` feature, koine's types are stored in SQLite as integers.
//! This format is a compatibility promise: koine keeps it stable across
//! releases, so values you have stored keep reading back the same after you
//! upgrade.
//!
//! * A [`Language`] is its code's ASCII bytes, padded with zero bytes to four
//!   and read as a big-endian 32-bit integer: `eng` is `0x656e6700`.
//! * A [`Script`] is its code stored the same way: `Latn` is `0x4c61746e`.
//! * A [`Country`] is its alpha-2 code stored the same way: `US` is
//!   `0x55530000`.
//! * A [`Region`] is its code stored the same way: `US` is `0x55530000` and
//!   `419` is `0x34313900`.
//! * A [`Locale`] is [`Locale::to_u64`]: the region in the high 32 bits and the
//!   language's integer in the low 32 bits. A region of letters is its integer
//!   and one of digits is its number in the high 16 of those bits: `en-US` is
//!   `0x55530000656e6700` and `es-419` is `0x01a3000073706100`. A script is
//!   packed into the bits those leave as padding, 5 bits a letter: `zh-Hant-TW`
//!   is `0x545704057a686fd4`.
//! * Locales stored by any earlier release read back the same. The other way
//!   around, koine 0.4 and earlier reject a locale that has a script, and koine
//!   0.5 and earlier one whose region is of digits.
//! * The `DEFAULT` value of each type is `0`. A locale stored with a country
//!   but no language, which koine 0.4 and earlier could write, reads back as
//!   `DEFAULT`.
//!
//! The byte order is fixed, so the stored value is the same on every
//! platform. Reading a value checks only that it is well formed, not that it
//! is in the tables, so a code that a later release drops from its tables
//! still reads back unchanged. A malformed value is an error with sqll's
//! `MISMATCH` code; its message is kept only with the `alloc` feature.
//!
//! <br>
//!
//! ## Stability of the data
//!
//! koine's API is stable, but **the data it returns can change from one release to
//! another, and with an update of [koine-data] alone**. That is so for everything
//! looked up in a table:
//!
//! * Which languages, countries, regions, scripts and locales there are, and their
//!   names and other codes.
//! * The conventions of a region or locale: the first day of the week, the weekend,
//!   the hour cycle, the measurement system, the paper size.
//! * Date and time patterns and names, and so the text they format to.
//! * The flags of a locale, their order and which is the primary one.
//!
//! Real conventions change, and so do the sources' records of them. Look the data
//! up when you need it rather than storing it, and expect a test which compares it
//! to need an update now and then. What does not change is how a code is
//! [serialized](#serialization) and [stored](#storage-in-sqlite).
//!
//! <br>
//!
//! ## Data sources
//!
//! The tables are in a crate of their own, [koine-data], so that they can be
//! updated without a new version of koine: `cargo update` is enough to get newer
//! data, and `cargo update -p koine-data --precise <version>` picks one. Its
//! versions name the date of the data, such as `1.0.0+20261224`.
//!
//! They are generated from data files vendored in the repository, which a tools
//! crate there downloads and regenerates the tables from. The code of both
//! crates is MIT OR Apache-2.0; the data each table is generated from keeps its
//! own terms:
//!
//! * **Languages** (`language`): the ISO 639-3 code tables of
//!   [SIL International], the ISO 639-3 registration authority, from
//!   [iso639-3.sil.org]. The codes, names and classifications are SIL's.
//!   The downloaded file, `data/language/iso-639-3.tab`, is kept in the
//!   repository for regeneration and is not part of the published package.
//!   The codes are used under SIL's ISO 639-3 Code Tables Terms of Use,
//!   published on [iso639-3.sil.org], which is credited here as the source
//!   of the codes; the identifiers are used as published, neither modified
//!   nor extended.
//! * **Countries, regions, scripts, locales and conventions** (`country`, `script`,
//!   `locale`, `defaults`, `dates`): [Unicode CLDR] release 49, from [unicode.org], under the
//!   [Unicode License v3]
//!   (`Unicode-3.0`), whose text ships with koine-data as
//!   `LICENSE-UNICODE`. The countries are the regular CLDR regions with an
//!   ISO 3166-1 alpha-3 and numeric code, with their English names and
//!   their UN M49 regions from CLDR's territory containment. The regions are
//!   all the regular ones and the macro-regions. The scripts are
//!   the ISO 15924 codes CLDR has English names for, without the private use
//!   ones. The locales are
//!   each language and region combined by a locale in `common/main` of
//!   CLDR's repository, those below its Basic coverage level included.
//!   The regional conventions (`defaults`) are CLDR's `weekData`,
//!   `timeData` and `measurementData`. The date and time patterns (`dates`)
//!   are the gregorian `dateFormats` and `timeFormats` of each locale in
//!   `common/main`, and the names in its gregorian `months`, `days`,
//!   `dayPeriods` and `eras`, resolved through `parentLocales`, `root` and
//!   root's aliases. The hours of the flexible day periods are those of
//!   `dayPeriods.xml`. Where a region writes a language in several
//!   scripts, a locale without one uses that of CLDR's `likelySubtags`.
//! * **Language tags** (`locale`): the deprecated tags and extended languages
//!   which [`Locale::from_tag`] reads as others are those of the
//!   [language subtag registry] of IANA, `data/language/language-subtag-registry`,
//!   which is dedicated to the public domain under CC0 1.0.
//! * **Flags** ([`Locale::flags`]):
//!   `data/locale-flags.csv`, the countries whose flags can stand for each
//!   language, and for a script or region of it where they differ. It is written
//!   and maintained by hand in this repository, best-effort and not
//!   authoritative, and is licensed with the crates (MIT OR Apache-2.0).
//!
//! CLDR data is Copyright © Unicode, Inc.; the full copyright and permission
//! notice is in koine-data's `LICENSE-UNICODE`.
//!
//! [koine-data]: https://docs.rs/koine-data
//! [SIL International]: https://www.sil.org
//! [iso639-3.sil.org]: https://iso639-3.sil.org
//! [language subtag registry]: https://www.iana.org/assignments/language-subtag-registry
//! [Unicode CLDR]: https://cldr.unicode.org
//! [unicode.org]: https://unicode.org/Public/cldr/
//! [Unicode License v3]: https://www.unicode.org/license.txt
//!
//! <br>
//!
//! ## Updating the data
//!
//! In a checkout of the repository, `cargo run -p tools -- download` fetches
//! the ISO 639-3 table, the language subtag registry and the pinned CLDR release,
//! and `cargo run -p tools`
//! regenerates every table from the vendored files; then review the diff. When
//! a table changes, that also raises the patch version of koine-data and dates
//! it today.
//! `cargo run -p tools -- --check` fails if a table is out of date. The
//! CLDR release is pinned in `tools/src/cldr.rs`. The hand-maintained
//! `locale-flags.csv` is never written by the tools.
//!
//! [`Country`]: country::Country
//! [`defaults`]: defaults
//! [`dates`]: dates
//! [`dates::Pattern`]: dates::Pattern
//! [`Language`]: language::Language
//! [`Locale`]: locale::Locale
//! [`Region`]: region::Region
//! [`Script`]: script::Script
//! [`Locale::flags`]: locale::Locale::flags
//! [`Locale::from_tag`]: locale::Locale::from_tag
//! [`Locale::to_u64`]: locale::Locale::to_u64
#![no_std]
#![deny(missing_docs)]
#![cfg_attr(koine_docsrs, feature(doc_cfg))]

#[cfg(any(test, feature = "alloc"))]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[macro_use]
mod macros;

#[cfg(feature = "language")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "language")))]
pub mod language;
#[cfg(feature = "language")]
#[doc(inline)]
pub use self::language::Language;

#[cfg(feature = "country")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "country")))]
pub mod country;
#[cfg(feature = "country")]
#[doc(inline)]
pub use self::country::Country;

#[cfg(feature = "country")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "country")))]
pub mod region;
#[cfg(feature = "country")]
#[doc(inline)]
pub use self::region::Region;

#[cfg(feature = "script")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "script")))]
pub mod script;
#[cfg(feature = "script")]
#[doc(inline)]
pub use self::script::Script;

#[cfg(feature = "locale")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "locale")))]
pub mod locale;
#[cfg(feature = "locale")]
#[doc(inline)]
pub use self::locale::Locale;

#[cfg(any(feature = "defaults", feature = "dates"))]
mod weekday;

#[cfg(feature = "defaults")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "defaults")))]
pub mod defaults;

#[cfg(feature = "dates")]
#[cfg_attr(koine_docsrs, doc(cfg(feature = "dates")))]
pub mod dates;

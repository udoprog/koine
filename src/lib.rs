//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/koine-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/koine)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/koine.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/koine)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-koine-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/koine)
//!
//! Languages, scripts, countries, regions and the locales combining them, as small
//! `Copy` types instead of strings.
//!
//! Keep `"pt-BR"` in a string and every use has to wonder whether it is `pt_br`, a
//! typo or a language at all. koine parses it once into a [`Locale`] of 8 bytes,
//! which you can copy, compare, hash, serialize and store, and ask for its names,
//! its flag or how it writes a date.
//!
//! * **Small**: [`Language`], [`Script`], [`Country`] and [`Region`] are 4 bytes and
//!   [`Locale`] is 8.
//! * **Lenient in, canonical out**: codes parse in any case, and [`Locale::from_tag`]
//!   reads any language tag, such as a browser's `en-US-u-hc-h23`.
//! * **Complete**: every ISO 639-3 language and ISO 3166-1 country, with the
//!   scripts of ISO 15924 and the regions of UN M49, their names and other codes.
//! * **Localized**: week days, hour cycles, units, and date and time formats from
//!   [Unicode CLDR].
//! * **Light**: `no_std` without allocating, no build script, and you compile only
//!   the tables you use.
//! * **Stable to store**: the [serialized](#serialization) and
//!   [SQLite](#storage-in-sqlite) forms do not change.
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
//! ```toml
//! [dependencies]
//! koine = "1.0.0"
//! ```
//!
//! | Feature | Default | What it adds |
//! |---|---|---|
//! | `language` | yes | [`Language`] and its table, by far the largest. |
//! | `country` | yes | [`Country`] and [`Region`]. |
//! | `script` | yes | [`Script`]. |
//! | `locale` | yes | [`Locale`]. Turns on the three above. |
//! | `defaults` | no | The conventions of a region or locale, such as the first day of the week and the hour cycle. See [`defaults`]. |
//! | `dates` | no | The date and time patterns of a locale and the names in them. See [`dates`]. |
//! | `serde` | no | Serialize with serde. |
//! | `sqll` | no | Store in SQLite with sqll. |
//! | `jiff` | no | Format jiff dates and times in a locale. See [`dates::Pattern`]. |
//! | `yew023` | no | Use as text in yew 0.23, and a [`Locale`] as an attribute. |
//! | `std` | yes | Use the standard library. Turns on `alloc`. |
//! | `alloc` | with `std` | Use an allocator without `std`. |
//!
//! An integration with a crate that is not yet 1.0 is named after the version it
//! supports. A later version gets a feature of its own, so upgrading koine never
//! moves you to a new version of those crates.
//!
//! <br>
//!
//! ### Choosing features
//!
//! With `default-features = false`, name every feature you need, `std` included:
//!
//! ```toml
//! [dependencies]
//! koine = { version = "1.0.0", default-features = false, features = ["std", "country", "serde"] }
//! ```
//!
//! <br>
//!
//! ## Serialization
//!
//! With the `serde` feature, types are serialized as the strings they display as:
//! `"eng"`, `"Latn"`, `"SE"`, `"419"`, `"es-419"`, and `"default"` for a `DEFAULT`
//! value. This format is stable.
//!
//! They are read back in any case, and a well-formed code that is not in the tables
//! is kept, so that what you have serialized still reads after an update of the data
//! drops a code. A misspelt code such as `"ZZ"` is therefore not an error: for input
//! that has to name a known code, deserialize a string and parse it, which also
//! rejects `"default"`. A language code of 2 letters that is not in the table is an
//! error, as only the table can tell which language it is.
//!
//! To encode the types with [musli], turn on its `serde` feature as well, and mark each
//! field with `#[musli(with = musli::serde)]`.
//!
//! <br>
//!
//! ## Storage in SQLite
//!
//! With the `sqll` feature, types are stored as integers, the same on every platform.
//! This format is stable: what you have stored reads back the same after an upgrade,
//! also a code which a later release drops from its tables.
//!
//! `DEFAULT` is `0`, and any other code its ASCII bytes, padded with zeros to four and
//! read as a big-endian integer: `eng` is `0x656e6700`. A locale is
//! [`Locale::to_u64`]. A malformed value is an error with sqll's `MISMATCH` code.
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
//!   names and other codes. A constant of your own such as `Country::new(b"SE")`
//!   becomes `DEFAULT` if its code is dropped. Those koine defines never do.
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
//! The tables are in a crate of their own, [koine-data], so `cargo update` is enough
//! to get newer data. Its versions name the date of the data, such as
//! `1.0.0+20261224`.
//!
//! Languages are from the ISO 639-3 code tables of [SIL International], and tag
//! aliases from the [language subtag registry] of IANA. Flags are maintained by
//! hand, seeded from [Unicode CLDR]. Everything else is from CLDR, under the
//! [Unicode License v3]. See [koine-data] for what is taken from each, and on which
//! terms.
//!
//! [koine-data]: https://docs.rs/koine-data
//! [SIL International]: https://iso639-3.sil.org
//! [language subtag registry]: https://www.iana.org/assignments/language-subtag-registry
//! [musli]: https://docs.rs/musli
//! [Unicode CLDR]: https://cldr.unicode.org
//! [Unicode License v3]: https://www.unicode.org/license.txt
//!
//! [`Country`]: country::Country
//! [`defaults`]: defaults
//! [`dates`]: dates
//! [`dates::Pattern`]: dates::Pattern
//! [`Language`]: language::Language
//! [`Locale`]: locale::Locale
//! [`Region`]: region::Region
//! [`Script`]: script::Script
//! [`Locale::from_tag`]: locale::Locale::from_tag
//! [`Locale::to_u64`]: locale::Locale::to_u64
#![no_std]
#![deny(missing_docs)]
#![cfg_attr(koine_docsrs, feature(doc_cfg))]

#[cfg(any(test, feature = "alloc"))]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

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

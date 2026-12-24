//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/koine-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/koine)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/koine-data.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/koine-data)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-koine--data-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/koine-data)
//!
//! The generated tables of [koine], which is the crate to use: this one only
//! holds its data, so that the data can be updated on its own.
//!
//! The build metadata of the version is the date of the data, so
//! `1.0.0+20261224` is the data of 2026-12-24. Cargo ignores it when it
//! resolves versions, so every update also raises the version itself:
//!
//! * **Patch**: new data.
//! * **Minor**: a new function, type or variant. A function released before a
//!   variant never returns it, since those who call it cannot know of it.
//!
//! The functions and types here are not changed or removed once released, so
//! there is no major version to come. Structs are opaque and enums
//! `non_exhaustive`, so they can grow, and how the tables are stored is private.
//!
//! <br>
//!
//! ## Stability of the data
//!
//! **What the functions return is not part of that promise, and can change in any
//! release, a patch included.** An update can add, rename and drop codes, and change
//! names, patterns, conventions such as the first day of the week or the hour
//! cycle, and flags. Do not store what depends on it, and do not test for more
//! than you can afford to update.
//!
//! <br>
//!
//! ## Data sources
//!
//! * **Languages**: the ISO 639-3 code tables of [SIL International], the
//!   ISO 639-3 registration authority, from [iso639-3.sil.org], used under their
//!   ISO 639-3 Code Tables Terms of Use. The identifiers are used as published,
//!   neither modified nor extended.
//! * **Flags**: the country [Unicode CLDR] finds a language most likely to be from,
//!   and those it is official in, by speakers. Exceptions are maintained by hand in
//!   the repository. This is best-effort and not from a standard.
//! * **Tags which stand for others**: the [language subtag registry] of IANA,
//!   whose registries are in the public domain (CC0).
//! * **Countries, regions, scripts, locales, conventions and dates**:
//!   [Unicode CLDR] release 49, under the Unicode License v3 (`Unicode-3.0`), whose
//!   text ships as `LICENSE-UNICODE`. CLDR data is Copyright © Unicode, Inc.
//!   * The countries are the regular regions with an ISO 3166-1 alpha-3 and numeric
//!     code, with their UN M49 regions from the territory containment. The regions
//!     are all the regular ones and the macro-regions.
//!   * The scripts are the ISO 15924 codes with an English name, without the private
//!     use ones.
//!   * The locales are each language and region combined by a locale in
//!     `common/main`, those below the Basic coverage level included.
//!   * The conventions are `weekData`, `timeData` and `measurementData`.
//!   * The date and time patterns and names are the gregorian ones of each locale in
//!     `common/main`, resolved through `parentLocales`, `root` and its aliases. The
//!     hours of the flexible day periods are those of `dayPeriods.xml`. Where a region
//!     writes a language in several scripts, a locale without one uses that of
//!     `likelySubtags`.
//!
//! [koine]: https://docs.rs/koine
//! [SIL International]: https://www.sil.org
//! [iso639-3.sil.org]: https://iso639-3.sil.org
//! [language subtag registry]: https://www.iana.org/assignments/language-subtag-registry
//! [Unicode CLDR]: https://cldr.unicode.org
#![no_std]
#![deny(missing_docs)]

#[cfg(feature = "country")]
pub mod country;
#[cfg(feature = "dates")]
pub mod dates;
#[cfg(feature = "defaults")]
pub mod defaults;
#[cfg(feature = "flag")]
pub mod flag;
#[cfg(feature = "language")]
pub mod language;
#[cfg(feature = "locale")]
pub mod locale;
// Each table uses only some of it.
#[allow(dead_code)]
mod phf;
#[cfg(feature = "region")]
pub mod region;
#[cfg(feature = "script")]
pub mod script;
#[cfg(feature = "tag")]
pub mod tag;
#[cfg(any(feature = "dates", feature = "defaults"))]
mod weekday;

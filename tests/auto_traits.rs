//! The auto traits of the public types, which follow from their private fields
//! and are part of the API all the same.

#![cfg(any(feature = "language", feature = "country", feature = "script"))]

use std::panic::{RefUnwindSafe, UnwindSafe};

fn check<T>()
where
    T: Send + Sync + Unpin + UnwindSafe + RefUnwindSafe + 'static,
{
}

#[cfg(feature = "language")]
#[test]
fn language() {
    use koine::language::{Entry, Language, ParseLanguageErr};

    check::<(Language, Entry, ParseLanguageErr)>();
}

#[cfg(feature = "country")]
#[test]
fn country_and_region() {
    use koine::{country, region};

    check::<(country::Country, country::Entry, country::ParseCountryErr)>();
    check::<(region::Region, region::Entry, region::ParseRegionErr)>();
}

#[cfg(feature = "script")]
#[test]
fn script() {
    use koine::script::{Entry, ParseScriptErr, Script};

    check::<(Script, Entry, ParseScriptErr)>();
}

#[cfg(feature = "locale")]
#[test]
fn locale() {
    use koine::locale::{Entry, Flag, Locale, ParseLocaleErr};

    check::<(Locale, Entry, Flag, ParseLocaleErr)>();
}

#[cfg(feature = "dates")]
#[test]
fn dates() {
    use koine::dates::{Error, Pattern, Token, Tokens};

    check::<(Pattern<'static>, Token<'static>, Tokens<'static>, Error)>();
}

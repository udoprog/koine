//! Parsing BCP 47 language tags, as described on [`Locale::from_tag`].

use crate::{Language, Locale, Region, Script};

/// The tags registered before RFC 4646 that the grammar does not cover, or that
/// it would take for something else, and the tag each stands for. The registry
/// does not add to them.
const GRANDFATHERED: &[(&str, &str)] = &[
    ("art-lojban", "jbo"),
    ("en-GB-oed", "en-GB"),
    ("i-ami", "ami"),
    ("i-bnn", "bnn"),
    ("i-hak", "hak"),
    ("i-klingon", "tlh"),
    ("i-lux", "lb"),
    ("i-navajo", "nv"),
    ("i-pwn", "pwn"),
    ("i-tao", "tao"),
    ("i-tay", "tay"),
    ("i-tsu", "tsu"),
    ("no-bok", "nb"),
    ("no-nyn", "nn"),
    ("sgn-BE-FR", "sfb"),
    ("sgn-BE-NL", "vgt"),
    ("sgn-CH-DE", "sgg"),
    ("zh-guoyu", "cmn"),
    ("zh-hakka", "hak"),
    ("zh-min-nan", "nan"),
    ("zh-xiang", "hsn"),
];

/// The extended languages of `zh`. A code of 3 letters is not enough to tell:
/// the `chn` of a mistaken `zh-CHN` is a language too.
const CHINESE: &[&str] = &[
    "cdo", "cjy", "cmn", "cnp", "cpx", "csp", "czh", "czo", "gan", "hak", "hsn", "lzh", "mnp",
    "nan", "wuu", "yue",
];

fn is_alpha(part: &str, len: usize) -> bool {
    part.len() == len && part.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_alphanumeric(part: &str, min: usize) -> bool {
    (min..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn is_region(part: &str) -> bool {
    is_alpha(part, 2) || part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit())
}

/// 5 to 8 letters or digits, or 4 of which the first is a digit.
fn is_variant(part: &str) -> bool {
    is_alphanumeric(part, 5)
        || part.len() == 4
            && is_alphanumeric(part, 4)
            && part.starts_with(|c: char| c.is_ascii_digit())
}

pub(super) fn parse(tag: &str) -> Option<Locale> {
    if let Some((_, tag)) = GRANDFATHERED
        .iter()
        .find(|(old, _)| old.eq_ignore_ascii_case(tag))
    {
        return Locale::from_code(tag);
    }

    // The parts come in a fixed order, and the length and characters of each
    // tell which it is.
    let mut parts = tag.split('-').peekable();

    let primary = parts.next().filter(|p| is_alpha(p, 2) || is_alpha(p, 3))?;
    let mut language = Language::from_code(primary)?;

    for n in 0..3 {
        let Some(extended) = parts.next_if(|p| is_alpha(p, 3)) else {
            break;
        };

        if n == 0
            && primary.eq_ignore_ascii_case("zh")
            && CHINESE.iter().any(|c| c.eq_ignore_ascii_case(extended))
        {
            language = Language::from_code(extended).unwrap_or(language);
        }
    }

    let script = parts
        .next_if(|p| is_alpha(p, 4))
        .and_then(Script::from_code)
        .unwrap_or(Script::DEFAULT);

    let region = parts
        .next_if(|p| is_region(p))
        .and_then(Region::from_code)
        .unwrap_or(Region::DEFAULT);

    // The rest is dropped, but has to be well-formed.
    while parts.next_if(|p| is_variant(p)).is_some() {}

    while let Some(singleton) = parts.next() {
        if !(singleton.len() == 1 && is_alphanumeric(singleton, 1)) {
            return None;
        }

        // Private use goes on to the end.
        let min = if singleton.eq_ignore_ascii_case("x") {
            1
        } else {
            2
        };

        parts.next_if(|p| is_alphanumeric(p, min))?;
        while parts.next_if(|p| is_alphanumeric(p, min)).is_some() {}
    }

    Some(Locale::from_parts(language, script, region))
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn well_formed_tags() {
        // The examples of RFC 5646, appendix A, and others.
        for (tag, expected) in [
            ("de", "de"),
            ("ja", "ja"),
            ("zh-Hant", "zh-Hant"),
            ("sr-Cyrl", "sr-Cyrl"),
            ("zh-cmn-Hans-CN", "cmn-Hans-CN"),
            ("cmn-Hans-CN", "cmn-Hans-CN"),
            ("zh-yue-HK", "yue-HK"),
            ("yue-HK", "yue-HK"),
            ("zh-Hans-CN", "zh-Hans-CN"),
            ("sl-rozaj", "sl"),
            ("sl-rozaj-biske", "sl"),
            ("de-CH-1901", "de-CH"),
            ("sl-IT-nedis", "sl-IT"),
            ("hy-Latn-IT-arevela", "hy-Latn-IT"),
            ("es-005", "es-005"),
            ("de-CH-x-phonebk", "de-CH"),
            ("az-Arab-x-AZE-derbend", "az-Arab"),
            ("en-US-u-islamcal", "en-US"),
            ("zh-CN-a-myext-x-private", "zh-CN"),
            ("en-a-myext-b-another", "en"),
            ("es-419", "es-419"),
            ("ES-latn-mx", "es-Latn-MX"),
            ("en-US-u-hc-h23-ca-buddhist", "en-US"),
            ("en-x-a", "en"),
            (" en-US ", "en-US"),
            // A script and region that are not in the tables.
            ("en-Abcd-ZZ", "en"),
            // Countries by the wrong code, whose letters are also languages.
            ("en-USA", "en"),
            ("zh-CHN", "zh"),
            ("no-bok", "nb"),
            ("ZH-MIN-NAN", "nan"),
            ("zh-min", "zh"),
            ("i-klingon", "tlh"),
            ("en-gb-oed", "en-GB"),
        ] {
            let found = Locale::from_tag(tag).map(|l| l.to_string());
            assert_eq!(found.as_deref(), Some(expected), "{tag}");
        }
    }

    #[test]
    fn malformed_and_unknown_tags() {
        for tag in [
            "",
            "*",
            "-",
            "e",
            "en_US",
            "en-",
            "-en",
            "en--US",
            "default",
            "en-default-",
            "419",
            "zz",
            "zzz-US",
            "x-foo",
            "i-default",
            "i-enochian",
            "english",
            "en-U",
            "en-US-x",
            "en-US-u",
            "en-US-u-",
            "en-u-a",
            "en-US-Latn",
            "en-US-GB",
            "en-Latn-Cyrl",
            "de-419-DE",
            "en-419a-toolonglong",
            "en US",
            "en-é",
            "a-DE",
        ] {
            assert_eq!(Locale::from_tag(tag), None, "{tag}");
        }
    }

    #[test]
    fn grandfathered_tags_resolve() {
        for (old, new) in GRANDFATHERED {
            let found = Locale::from_tag(old).map(|l| l.to_string());
            assert_eq!(found.as_deref(), Some(*new), "{old}");
        }

        for code in CHINESE {
            assert!(Language::from_code(code).is_some(), "{code}");
        }
    }

    #[test]
    fn every_locale_is_its_tag() {
        for entry in crate::locale::iter() {
            let locale = entry.to_locale();
            assert_eq!(Locale::from_tag(&locale.to_string()), Some(locale));
        }
    }
}

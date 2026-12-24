//! Parsing the IANA language subtag registry, in the record format of
//! [RFC 5646, section 3.1.1]: records separated by `%%` lines, each of
//! `Name: value` fields, where a line which starts with whitespace continues the
//! one before it.
//!
//! [RFC 5646, section 3.1.1]: https://www.rfc-editor.org/rfc/rfc5646#section-3.1.1

use std::collections::BTreeMap;

use because::Context;

use crate::error::{Message, Result};

/// Where the registry is published.
pub const URL: &str =
    "https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry";

/// What is taken from the registry.
#[derive(Debug)]
pub struct Registry {
    /// The date of the registry, such as `2026-12-19`.
    pub date: String,
    /// Each tag which stands for another, in lowercase, and that other: the
    /// whole tags registered before RFC 4646 (`i-klingon`, `sgn-US`), and the
    /// extended languages after their prefix (`zh-yue`).
    pub aliases: BTreeMap<String, String>,
}

/// Parse the registry.
pub fn parse(registry: &str) -> Result<Registry> {
    let mut records = registry.split("%%\n").map(fields);

    let date = records
        .next()
        .as_ref()
        .and_then(|header| first(header, "File-Date"))
        .context(Message::RegistryWithoutDate)?
        .to_owned();

    let mut aliases = BTreeMap::new();

    for record in records {
        let ty = first(&record, "Type").context(Message::RegistryRecord)?;

        // One without a preferred value stands for itself.
        let Some(preferred) = first(&record, "Preferred-Value") else {
            continue;
        };

        let tags = match ty {
            "grandfathered" | "redundant" => {
                vec![
                    first(&record, "Tag")
                        .context(Message::RegistryRecord)?
                        .to_owned(),
                ]
            }
            "extlang" => {
                let subtag = first(&record, "Subtag").context(Message::RegistryRecord)?;

                all(&record, "Prefix")
                    .map(|prefix| format!("{prefix}-{subtag}"))
                    .collect()
            }
            _ => continue,
        };

        for tag in tags {
            // `zh-yue` is both a redundant tag and an extended language.
            let tag = tag.to_ascii_lowercase();
            let existing = aliases.insert(tag.clone(), preferred.to_owned());

            if existing.is_some_and(|existing| existing != preferred) {
                return Err(Message::RegistryConflict(tag).into());
            }
        }
    }

    if aliases.is_empty() {
        return Err(Message::RegistryWithoutAliases.into());
    }

    Ok(Registry { date, aliases })
}

/// The fields of a record, without the continuations, which only descriptions
/// and comments have.
fn fields(record: &str) -> Vec<(&str, &str)> {
    record
        .lines()
        .filter(|line| !line.starts_with(char::is_whitespace))
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name, value.trim()))
        .collect()
}

fn all<'a>(record: &[(&str, &'a str)], name: &str) -> impl Iterator<Item = &'a str> {
    record
        .iter()
        .filter(move |(n, _)| *n == name)
        .map(|(_, value)| *value)
}

fn first<'a>(record: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    all(record, name).next()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY: &str = "File-Date: 2026-12-19
%%
Type: language
Subtag: in
Description: Indonesian
Preferred-Value: id
%%
Type: extlang
Subtag: yue
Description: Yue Chinese
Preferred-Value: yue
Prefix: zh
%%
Type: grandfathered
Tag: i-klingon
Description: Klingon
Preferred-Value: tlh
Comments: one that is continued
  Preferred-Value: not this
%%
Type: grandfathered
Tag: i-default
Description: Default Language
%%
Type: grandfathered
Tag: en-GB-oed
Preferred-Value: en-GB-oxendict
%%
Type: redundant
Tag: zh-yue
Preferred-Value: yue
";

    #[test]
    fn aliases() {
        let registry = parse(REGISTRY).unwrap();
        assert_eq!(registry.date, "2026-12-19");

        let aliases = registry
            .aliases
            .iter()
            .map(|(tag, preferred)| (tag.as_str(), preferred.as_str()))
            .collect::<Vec<_>>();

        assert_eq!(
            aliases,
            [
                ("en-gb-oed", "en-GB-oxendict"),
                ("i-klingon", "tlh"),
                ("zh-yue", "yue"),
            ]
        );
    }

    #[test]
    fn errors() {
        for (registry, error) in [
            ("", "The language subtag registry has no File-Date"),
            (
                "File-Date: 2026-12-19\n%%\nType: language\nSubtag: aa\n",
                "The language subtag registry gives no preferred tags",
            ),
            (
                "File-Date: 2026-12-19\n%%\nSubtag: aa\n",
                "A record of the language subtag registry lacks a field",
            ),
            (
                &REGISTRY.replace(
                    "Tag: zh-yue\nPreferred-Value: yue",
                    "Tag: zh-yue\nPreferred-Value: zh",
                ),
                "The language subtag registry gives zh-yue two preferred tags",
            ),
        ] {
            assert_eq!(parse(registry).unwrap_err().to_string(), error);
        }
    }
}

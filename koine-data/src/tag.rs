//! The language tags which stand for others in the IANA language subtag registry.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

#[rustfmt::skip]
mod generated;

/// A language tag which stands for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Entry {
    /// The tag, in lowercase: a whole one registered before RFC 4646, such as
    /// `i-klingon`, or an extended language after its prefix, such as `zh-yue`.
    pub tag: &'static str,
    /// The tag it stands for, in the case of the registry.
    pub preferred: &'static str,
}

/// Every such tag, ordered by [`Entry::tag`].
///
/// # Examples
///
/// ```
/// use koine_data::tag;
///
/// assert!(tag::entries().is_sorted_by_key(|e| e.tag));
/// assert!(tag::entries().iter().any(|e| e.tag == "i-klingon"));
/// ```
pub fn entries() -> &'static [Entry] {
    generated::ENTRIES
}

/// The entry with the given [`Entry::tag`], in any case.
///
/// # Examples
///
/// ```
/// use koine_data::tag;
///
/// assert_eq!(tag::by_tag("i-klingon").unwrap().preferred, "tlh");
/// assert_eq!(tag::by_tag("zh-YUE").unwrap().preferred, "yue");
/// assert_eq!(tag::by_tag("en-GB-oed").unwrap().preferred, "en-GB-oxendict");
/// assert_eq!(tag::by_tag("en-GB"), None);
/// ```
pub fn by_tag(tag: &str) -> Option<&'static Entry> {
    let lower = || tag.bytes().map(|b| b.to_ascii_lowercase());

    let position = generated::ENTRIES
        .binary_search_by(|e| e.tag.bytes().cmp(lower()))
        .ok()?;

    generated::ENTRIES.get(position)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn finds_exactly_the_table() {
        assert!(entries().is_sorted_by(|a, b| a.tag < b.tag));

        for entry in entries() {
            assert_eq!(by_tag(entry.tag), Some(entry));
            assert_eq!(by_tag(&entry.tag.to_ascii_uppercase()), Some(entry));
            assert_ne!(entry.tag, entry.preferred);

            // None is reached through another.
            assert_eq!(by_tag(entry.preferred), None, "{entry:?}");

            let shorter = entry.tag.get(1..).unwrap();
            assert_eq!(by_tag(shorter), entries().iter().find(|e| e.tag == shorter));
        }

        for tag in ["", "-", "zh", "yue", "zh-yue-", "zh_yue", "zz-zzz", "é"] {
            assert_eq!(by_tag(tag), None, "{tag}");
        }
    }
}

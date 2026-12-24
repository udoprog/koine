//! The language tags which stand for others in the IANA language subtag registry.
//!
//! The data can change from one release to another; see
//! [Stability of the data](crate#stability-of-the-data).

use core::fmt;

#[rustfmt::skip]
mod generated;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Row {
    tag: &'static str,
    preferred: &'static str,
}

/// A language tag which stands for another.
///
/// # Examples
///
/// ```
/// let klingon = koine_data::tag::by_tag("i-klingon").unwrap();
/// assert_eq!(klingon.tag(), "i-klingon");
/// assert_eq!(klingon.preferred(), "tlh");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    row: &'static Row,
}

impl Entry {
    /// The tag, in lowercase: a whole one registered before RFC 4646, such as
    /// `i-klingon`, or an extended language after its prefix, such as `zh-yue`.
    ///
    /// # Examples
    ///
    /// ```
    /// let cantonese = koine_data::tag::by_tag("zh-YUE").unwrap();
    /// assert_eq!(cantonese.tag(), "zh-yue");
    /// ```
    #[inline]
    pub fn tag(&self) -> &'static str {
        self.row.tag
    }

    /// The tag it stands for, in the case of the registry.
    ///
    /// # Examples
    ///
    /// ```
    /// let klingon = koine_data::tag::by_tag("i-klingon").unwrap();
    /// assert_eq!(klingon.preferred(), "tlh");
    /// ```
    #[inline]
    pub fn preferred(&self) -> &'static str {
        self.row.preferred
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("tag", &self.row.tag)
            .field("preferred", &self.row.preferred)
            .finish()
    }
}

/// Every such tag, ordered by [`Entry::tag`].
///
/// # Examples
///
/// ```
/// use koine_data::tag;
///
/// assert!(tag::entries().is_sorted_by_key(|e| e.tag()));
/// assert!(tag::entries().any(|e| e.tag() == "i-klingon"));
/// ```
pub fn entries() -> impl ExactSizeIterator<Item = Entry> {
    generated::ENTRIES.iter().map(|row| Entry { row })
}

/// The entry with the given [`Entry::tag`], in any case.
///
/// # Examples
///
/// ```
/// use koine_data::tag;
///
/// assert_eq!(tag::by_tag("i-klingon").unwrap().preferred(), "tlh");
/// assert_eq!(tag::by_tag("zh-YUE").unwrap().preferred(), "yue");
/// assert_eq!(tag::by_tag("en-GB-oed").unwrap().preferred(), "en-GB-oxendict");
/// assert_eq!(tag::by_tag("en-GB"), None);
/// ```
pub fn by_tag(tag: &str) -> Option<Entry> {
    let lower = || tag.bytes().map(|b| b.to_ascii_lowercase());

    let position = generated::ENTRIES
        .binary_search_by(|row| row.tag.bytes().cmp(lower()))
        .ok()?;

    generated::ENTRIES.get(position).map(|row| Entry { row })
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn finds_exactly_the_table() {
        assert!(entries().is_sorted_by(|a, b| a.tag() < b.tag()));

        for entry in entries() {
            assert_eq!(by_tag(entry.tag()), Some(entry));
            assert_eq!(by_tag(&entry.tag().to_ascii_uppercase()), Some(entry));
            assert_ne!(entry.tag(), entry.preferred());

            // None is reached through another.
            assert_eq!(by_tag(entry.preferred()), None, "{entry:?}");

            let shorter = entry.tag().get(1..).unwrap();
            assert_eq!(by_tag(shorter), entries().find(|e| e.tag() == shorter));
        }

        for tag in ["", "-", "zh", "yue", "zh-yue-", "zh_yue", "zz-zzz", "é"] {
            assert_eq!(by_tag(tag), None, "{tag}");
        }
    }
}

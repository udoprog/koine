//! Raising the version of koine-data when its tables change.

use because::Context;

use crate::error::{Message, Result};

/// Raise the patch version in the manifest of koine-data and date it `today`
/// (`20261224`). Returns the manifest and its new version, or `None` if it is
/// already dated `today`: that is the same update, generated again.
pub fn raise(manifest: &str, today: &str) -> Result<Option<(String, String)>> {
    let current = manifest
        .lines()
        .take_while(|line| !line.starts_with('[') || *line == "[package]")
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .context(Message::DataVersion)?;

    let (version, date) = current.split_once('+').context(Message::DataVersion)?;

    if date == today {
        return Ok(None);
    }

    let (minor, patch) = version.rsplit_once('.').context(Message::DataVersion)?;
    let patch = patch.parse::<u64>().context(Message::DataVersion)?;
    let patch = patch.checked_add(1).context(Message::DataVersion)?;
    let next = format!("{minor}.{patch}+{today}");

    let manifest = manifest.replacen(
        &format!("version = \"{current}\""),
        &format!("version = \"{next}\""),
        1,
    );

    Ok(Some((manifest, next)))
}

#[cfg(test)]
mod tests {
    use super::raise;

    const MANIFEST: &str = "[package]\nname = \"koine-data\"\nversion = \"1.2.9+20261224\"\n\n[dependencies]\nother = \"1\"\n";

    #[test]
    fn raises_the_patch_version_and_the_date() {
        let (manifest, version) = raise(MANIFEST, "20270115").unwrap().unwrap();
        assert_eq!(version, "1.2.10+20270115");
        assert_eq!(
            manifest,
            MANIFEST.replace("1.2.9+20261224", "1.2.10+20270115")
        );
    }

    #[test]
    fn an_update_of_today_is_not_raised_again() {
        assert_eq!(raise(MANIFEST, "20261224").unwrap(), None);
    }

    #[test]
    fn a_version_without_a_date_is_an_error() {
        assert!(raise("[package]\nversion = \"1.2.9\"\n", "20270115").is_err());
        assert!(raise("[package]\n\n[x]\nversion = \"1.2.9+1\"\n", "20270115").is_err());
    }
}

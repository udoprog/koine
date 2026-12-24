//! Building the perfect hash indexes that koine-data looks its tables up with.

use std::fmt::Write as _;

use because::Context;

use crate::error::{Message, Result};
use crate::phf::{self, Index};

/// How many keys share a displacement on average. More make a smaller index
/// that takes longer to build.
const BUCKET_LEN: usize = 4;

/// How many seeds to try. Nearly every set of keys works with the first.
const SEEDS: u64 = 64;

/// The key of a code made up of `parts`, all ASCII letters, digits or zeros.
pub fn code(parts: &[&str]) -> Result<u64> {
    let invalid = || Message::IndexCode(parts.concat());

    if !parts
        .iter()
        .all(|part| part.bytes().all(|b| b.is_ascii_alphanumeric() || b == 0))
    {
        return Err(invalid().into());
    }

    let parts = parts.iter().map(|part| part.as_bytes()).collect::<Vec<_>>();
    phf::key(&parts).with_context(invalid)
}

/// Write a static `name` that indexes a table by `keys`, each with its position
/// in the table.
pub fn write(o: &mut String, name: &str, keys: &[(u64, usize)]) -> Result<()> {
    let (seed, displacements, slots) =
        build(keys)?.with_context(|| Message::IndexUnsolved(name.to_owned()))?;

    writeln!(
        o,
        "pub(super) static {name}: crate::phf::Index<'static> = crate::phf::Index {{"
    )?;
    writeln!(o, "    seed: {seed},")?;

    for (field, values) in [("displacements", displacements), ("slots", slots)] {
        writeln!(o, "    {field}: &[")?;

        for chunk in values.chunks(16) {
            let line = chunk.iter().map(u16::to_string).collect::<Vec<_>>();
            writeln!(o, "        {},", line.join(", "))?;
        }

        writeln!(o, "    ],")?;
    }

    writeln!(o, "}};")?;
    Ok(())
}

type Parts = (u64, Vec<u16>, Vec<u16>);

/// The seed, displacements and slots of an index, or `None` if no seed gives
/// one.
fn build(keys: &[(u64, usize)]) -> Result<Option<Parts>> {
    let mut sorted = keys.iter().map(|(key, _)| *key).collect::<Vec<_>>();
    sorted.sort_unstable();

    if let Some(key) = sorted
        .iter()
        .zip(sorted.iter().skip(1))
        .find_map(|(a, b)| (a == b).then_some(*a))
    {
        return Err(Message::IndexDuplicate(key).into());
    }

    let keys = keys
        .iter()
        .map(|&(key, position)| Ok((key, u16::try_from(position).context(Message::Numbering)?)))
        .collect::<Result<Vec<_>>>()?;

    for seed in 0..SEEDS {
        let Some((displacements, slots)) = solve(&keys, seed) else {
            continue;
        };

        let index = Index {
            seed,
            displacements: &displacements,
            slots: &slots,
        };

        // Checked with the lookup itself, so a mistake here cannot reach the
        // tables.
        if keys
            .iter()
            .all(|&(key, position)| index.find(key) == Some(usize::from(position)))
        {
            return Ok(Some((seed, displacements, slots)));
        }
    }

    Ok(None)
}

/// Give each bucket, the largest first, the first displacement that sends all
/// of its keys to free slots.
fn solve(keys: &[(u64, u16)], seed: u64) -> Option<(Vec<u16>, Vec<u16>)> {
    let len = keys.len();
    let mut buckets = vec![Vec::new(); len.div_ceil(BUCKET_LEN)];

    for &(key, position) in keys {
        let hash = phf::hash(key, seed);
        let bucket = phf::bucket(hash, buckets.len());
        buckets.get_mut(bucket)?.push((hash, position));
    }

    let mut displacements = vec![0; buckets.len()];
    let mut slots = vec![None; len];

    let mut order = buckets
        .iter()
        .zip(&mut displacements)
        .filter(|(bucket, _)| !bucket.is_empty())
        .collect::<Vec<_>>();
    order.sort_by_key(|(bucket, _)| std::cmp::Reverse(bucket.len()));

    let mut taken = Vec::new();

    for (bucket, out) in order {
        *out = (0..=u16::MAX).find(|&displacement| {
            taken.clear();

            bucket.iter().all(|&(hash, _)| {
                let slot = phf::slot(hash, displacement, len);
                let free = matches!(slots.get(slot), Some(None)) && !taken.contains(&slot);
                taken.push(slot);
                free
            })
        })?;

        for (&slot, &(_, position)) in taken.iter().zip(bucket) {
            *slots.get_mut(slot)? = Some(position);
        }
    }

    Some((displacements, slots.into_iter().collect::<Option<_>>()?))
}

#[cfg(test)]
mod tests {
    use super::{build, code};
    use crate::phf::Index;

    #[test]
    fn every_key_finds_its_position() {
        for len in [0, 1, 2, 3, 5, 64, 1000, 10_000] {
            // Neighbouring keys, as codes are.
            let keys = (0..len)
                .map(|n| (n as u64, len - 1 - n))
                .collect::<Vec<_>>();
            let (seed, displacements, slots) = build(&keys).unwrap().unwrap();
            assert_eq!(slots.len(), len);

            let index = Index {
                seed,
                displacements: &displacements,
                slots: &slots,
            };

            for (key, position) in keys {
                assert_eq!(index.find(key), Some(position), "{key} of {len}");
            }

            // Any other key finds an entry too, or none in an empty table.
            assert_eq!(index.find(u64::MAX).is_some(), len > 0);
        }
    }

    #[test]
    fn duplicate_keys_are_rejected() {
        assert!(build(&[(1, 0), (2, 1), (1, 2)]).is_err());
    }

    #[test]
    fn codes_are_letters_and_digits() {
        assert_eq!(code(&["eng", "US"]).unwrap(), code(&["engUS"]).unwrap());
        assert_ne!(code(&["eng"]).unwrap(), code(&["enh"]).unwrap());
        assert_ne!(code(&["419"]).unwrap(), code(&["150"]).unwrap());
        assert!(code(&["e_"]).is_err());
        assert!(code(&["abcdefghijklm"]).is_err());
    }
}

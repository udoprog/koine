//! Minimal perfect hashing of codes.
//!
//! The tools crate which builds the indexes compiles this file too, so that
//! both hash the same.

/// The most letters and digits [`key`] takes, at 5 bits each.
const MAX_LEN: usize = 12;

/// An index of a table, built ahead of time to look up each of its keys
/// without a collision.
///
/// It holds no keys: one which is not in the table finds an arbitrary entry,
/// so what is found has to be compared with what was looked up.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Index<'a> {
    /// Mixed into every key. The one for which an index could be built.
    pub(crate) seed: u64,
    /// By bucket, what sends its keys to slots of their own.
    pub(crate) displacements: &'a [u16],
    /// By slot, the position in the table.
    pub(crate) slots: &'a [u16],
}

impl Index<'_> {
    /// The only position in the table which can hold `key`.
    pub(crate) const fn find(&self, key: u64) -> Option<usize> {
        let hash = hash(key, self.seed);

        let Some(&displacement) = get(self.displacements, bucket(hash, self.displacements.len()))
        else {
            return None;
        };

        match get(self.slots, slot(hash, displacement, self.slots.len())) {
            Some(&position) => Some(position as usize),
            None => None,
        }
    }

    /// The only position in the table which can hold the code made up of
    /// `parts`.
    pub(crate) const fn find_code(&self, parts: &[&[u8]]) -> Option<usize> {
        match key(parts) {
            Some(key) => self.find(key),
            None => None,
        }
    }
}

/// The key of a code made up of `parts`, or `None` if it is too long to be one.
///
/// It is distinct for the codes of one table, where each position holds an ASCII
/// letter of one case or zero, or where digits and letters are told apart by
/// the length. Other bytes give the key of some such code.
pub(crate) const fn key(mut parts: &[&[u8]]) -> Option<u64> {
    let mut key = 0;
    let mut len = 0;

    while let [part, rest @ ..] = parts {
        let mut bytes = *part;

        while let [b, tail @ ..] = bytes {
            if len == MAX_LEN {
                return None;
            }

            key = (key << 5) | (*b & 0x1f) as u64;
            len = len.wrapping_add(1);
            bytes = tail;
        }

        parts = rest;
    }

    Some(key)
}

/// The finalizer of SplitMix64.
pub(crate) const fn hash(key: u64, seed: u64) -> u64 {
    let hash = key ^ seed;
    let hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}

/// The bucket of a hash, out of `len`.
pub(crate) const fn bucket(hash: u64, len: usize) -> usize {
    reduce(hash, len)
}

/// The slot of a hash whose bucket has the given displacement, out of `len`.
pub(crate) const fn slot(hash: u64, displacement: u16, len: usize) -> usize {
    let displaced = hash ^ (displacement as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    reduce(displaced.wrapping_mul(0xd6e8_feb8_6659_fd93), len)
}

/// Scale the high 32 bits of `hash` to below `len`, which is at most 2^16.
const fn reduce(hash: u64, len: usize) -> usize {
    ((hash >> 32).wrapping_mul(len as u64) >> 32) as usize
}

/// `slice.get(index)`, which is not `const`.
pub(crate) const fn get<T>(slice: &[T], index: usize) -> Option<&T> {
    match slice.split_at_checked(index) {
        Some((_, [value, ..])) => Some(value),
        _ => None,
    }
}

/// `a == b`, which is not `const`.
pub(crate) const fn eq(mut a: &[u8], mut b: &[u8]) -> bool {
    while let ([x, xs @ ..], [y, ys @ ..]) = (a, b) {
        if *x != *y {
            return false;
        }

        a = xs;
        b = ys;
    }

    a.is_empty() && b.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(key(&[b"eng", b"US"]), key(&[b"engUS"]));
        assert_ne!(key(&[b"eng"]), key(&[b"enh"]));
        assert_ne!(key(&[b"eng\0"]), key(&[b"engA"]));
        assert_eq!(key(&[]), Some(0));
        assert!(key(&[b"abcdef", b"ghijkl"]).is_some());
        assert_eq!(key(&[b"abcdef", b"ghijklm"]), None);
    }

    #[test]
    fn an_empty_index_finds_nothing() {
        let index = Index {
            seed: 0,
            displacements: &[],
            slots: &[],
        };

        assert_eq!(index.find(0), None);
        assert_eq!(index.find_code(&[b"eng"]), None);
    }

    #[test]
    fn slots_are_in_range() {
        for n in 0..1000 {
            let hash = hash(n, n);
            assert!(bucket(hash, 7) < 7);
            assert!(slot(hash, n as u16, 1 << 16) < 1 << 16);
        }
    }

    #[test]
    fn slices() {
        assert_eq!(get(&[1, 2], 1), Some(&2));
        assert_eq!(get(&[1, 2], 2), None);
        assert_eq!(get(&[1, 2], usize::MAX), None);
        assert!(eq(b"ab", b"ab") && eq(b"", b""));
        assert!(!eq(b"ab", b"a") && !eq(b"a", b"ab") && !eq(b"ab", b"ac"));
    }
}

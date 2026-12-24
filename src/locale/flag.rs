use core::fmt;

use crate::Region;

/// A flag that can stand for a [`Locale`](crate::Locale), from
/// [`Locale::flag`](crate::Locale::flag).
///
/// koine ships no flags to draw: pick an image by the code from
/// [`as_str`](Self::as_str). Later releases can have flags with codes that an app
/// has no image for, so have something to show for those.
///
/// # Examples
///
/// ```
/// use koine::{Locale, Region};
///
/// let locale: Locale = "sv".parse()?;
/// let flag = locale.flag().unwrap();
/// assert_eq!(flag.as_str(), "SE");
/// assert_eq!(flag.region(), Some(Region::new(b"SE")));
/// # Ok::<_, koine::locale::ParseLocaleErr>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Flag {
    region: Region,
}

impl Flag {
    #[inline]
    pub(super) const fn from_region(region: Region) -> Self {
        Self { region }
    }

    /// The code of the flag, which stays the same between releases.
    ///
    /// For the flag of a region it is the code of that, such as `SE`. One that is
    /// not may have a code of another form in a later release.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::Locale;
    ///
    /// let locale: Locale = "sr-XK".parse()?;
    /// assert_eq!(locale.flag().unwrap().as_str(), "XK");
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn as_str(&self) -> &str {
        self.region.as_str()
    }

    /// The region this is the flag of: a country or Kosovo (`XK`).
    ///
    /// `None` for a flag that is not of a region, such as that of a part of a
    /// country. There are none yet, but a later release may add them.
    ///
    /// # Examples
    ///
    /// ```
    /// use koine::{Locale, Region};
    ///
    /// let locale: Locale = "sr-XK".parse()?;
    /// assert_eq!(locale.flag().unwrap().region(), Some(Region::new(b"XK")));
    /// # Ok::<_, koine::locale::ParseLocaleErr>(())
    /// ```
    #[inline]
    pub fn region(&self) -> Option<Region> {
        Some(self.region)
    }
}

/// The code, as [`Flag::as_str`].
impl fmt::Display for Flag {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl fmt::Debug for Flag {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Flag({self})")
    }
}

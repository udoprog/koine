/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

impl Weekday {
    #[cfg(feature = "defaults")]
    pub(crate) const fn from_data(weekday: koine_data::defaults::Weekday) -> Self {
        use koine_data::defaults::Weekday as Data;

        match weekday {
            Data::Monday => Self::Monday,
            Data::Tuesday => Self::Tuesday,
            Data::Wednesday => Self::Wednesday,
            Data::Thursday => Self::Thursday,
            Data::Friday => Self::Friday,
            Data::Saturday => Self::Saturday,
            Data::Sunday => Self::Sunday,
        }
    }

    #[cfg(feature = "dates")]
    pub(crate) const fn to_data(self) -> koine_data::dates::Weekday {
        use koine_data::dates::Weekday as Data;

        match self {
            Self::Monday => Data::Monday,
            Self::Tuesday => Data::Tuesday,
            Self::Wednesday => Data::Wednesday,
            Self::Thursday => Data::Thursday,
            Self::Friday => Data::Friday,
            Self::Saturday => Data::Saturday,
            Self::Sunday => Data::Sunday,
        }
    }
}

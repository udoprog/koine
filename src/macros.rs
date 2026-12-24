/// Letter cases of a code, by the position of the letter in it.
#[allow(dead_code)]
pub(crate) mod case {
    pub(crate) const fn to_lower(_: usize, b: u8) -> u8 {
        b.to_ascii_lowercase()
    }

    pub(crate) const fn is_lower(_: usize, b: u8) -> bool {
        b.is_ascii_lowercase()
    }

    pub(crate) const fn to_upper(_: usize, b: u8) -> u8 {
        b.to_ascii_uppercase()
    }

    pub(crate) const fn is_upper(_: usize, b: u8) -> bool {
        b.is_ascii_uppercase()
    }

    pub(crate) const fn to_title(n: usize, b: u8) -> u8 {
        if n == 0 {
            b.to_ascii_uppercase()
        } else {
            b.to_ascii_lowercase()
        }
    }

    pub(crate) const fn is_title(n: usize, b: u8) -> bool {
        if n == 0 {
            b.is_ascii_uppercase()
        } else {
            b.is_ascii_lowercase()
        }
    }
}

/// Whether `raw` is `digits` ASCII digits padded with `0`.
#[allow(dead_code)]
pub(crate) const fn is_digits(raw: [u8; 4], digits: usize) -> bool {
    let mut rest = raw.as_slice();
    let mut n = 0;

    while let [b, tail @ ..] = rest {
        if n < digits && !b.is_ascii_digit() || n >= digits && *b != 0 {
            return false;
        }

        rest = tail;
        n = n.saturating_add(1);
    }

    true
}

/// Define a code type stored as exactly `letters` ASCII letters, or `digits`
/// ASCII digits where given, padded with `0` to four bytes, where the all-zero
/// value is the `DEFAULT` sentinel.
///
/// The defining module provides `parse`, which `FromStr` and, through `decode`,
/// serde and musli parse with, and a `Debug` implementation.
#[allow(unused_macros)]
macro_rules! define_code {
    (
        $(#[$meta:meta])*
        pub struct $name:ident;
        $(#[$err_meta:meta])*
        pub struct $err:ident;
        $(#[$kind_meta:meta])*
        pub enum $kind:ident {
            $(#[$unknown_meta:meta])*
            Unknown($unknown_msg:literal),
            $(#[$malformed_meta:meta])*
            Malformed($malformed_msg:literal),
        }
        $(#[$new_meta:meta])*
        const fn new valid by $valid:path;
        letters $letters:literal $(or digits $digits:literal)?;
        case $to_case:ident, $is_case:ident;
        expecting $expecting:literal;
        stored error $stored_msg:literal;
    ) => {
        $(#[$meta])*
        ///
        /// The in-memory representation is the code's bytes directly. The
        /// only place the bytes are turned into an integer is the `sqll`
        /// conversion, which pins the byte order so the stored value is the
        /// same whatever the host's endianness; see
        /// [Storage in SQLite](crate#storage-in-sqlite).
        #[derive(Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name {
            code: [u8; 4],
        }

        $(#[$err_meta])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct $err {
            kind: $kind,
        }

        $(#[$kind_meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $kind {
            $(#[$unknown_meta])*
            Unknown,
            $(#[$malformed_meta])*
            Malformed,
        }

        impl $err {
            /// Which way the input was wrong.
            #[inline]
            pub const fn kind(&self) -> $kind {
                self.kind
            }

            #[inline]
            const fn unknown() -> Self {
                Self { kind: $kind::Unknown }
            }

            #[inline]
            const fn malformed() -> Self {
                Self { kind: $kind::Malformed }
            }
        }

        impl ::core::fmt::Display for $err {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self.kind {
                    $kind::Unknown => $unknown_msg,
                    $kind::Malformed => $malformed_msg,
                })
            }
        }

        impl ::core::error::Error for $err {}

        impl $name {
            /// The sentinel for "no value": never a real code. It displays as
            /// `"default"`, and parses back from `"default"` or an empty
            /// string.
            pub const DEFAULT: $name = $name { code: [0; 4] };

            $(#[$new_meta])*
            #[inline]
            pub const fn new(bytes: &[u8]) -> Self {
                use $crate::macros::case::$to_case as case;

                let out = match *bytes {
                    [] => [0; 4],
                    [a] => [case(0, a), 0, 0, 0],
                    [a, b] => [case(0, a), case(1, b), 0, 0],
                    [a, b, c] => [case(0, a), case(1, b), case(2, c), 0],
                    [a, b, c, d] => [case(0, a), case(1, b), case(2, c), case(3, d)],
                    _ => return Self::DEFAULT,
                };

                let mut test = out.as_slice();

                while let [prefix @ .., 0] = test {
                    test = prefix;
                }

                if !$valid(test) {
                    return Self::DEFAULT;
                }

                Self { code: out }
            }

            /// Build from the raw representation checking only its shape:
            /// the code's number of letters in the stored case, or of digits,
            /// followed by zero padding, or all zero for `DEFAULT`. A code
            /// missing from the current tables is kept.
            #[allow(dead_code)]
            #[inline]
            pub(crate) const fn from_raw_shape(bytes: [u8; 4]) -> Option<Self> {
                if matches!(bytes, [0, 0, 0, 0]) {
                    return Some(Self::DEFAULT);
                }

                $(
                    if $crate::macros::is_digits(bytes, $digits) {
                        return Some(Self { code: bytes });
                    }
                )?

                let mut rest = bytes.as_slice();
                let mut n = 0;

                while let [b, tail @ ..] = rest {
                    // `as_raw_code` relies on the letters being ASCII, and
                    // `Locale` on there being exactly this many.
                    let valid = if n < $letters {
                        $crate::macros::case::$is_case(n, *b)
                    } else {
                        *b == 0
                    };

                    if !valid {
                        return None;
                    }

                    rest = tail;
                    n = n.saturating_add(1);
                }

                Some(Self { code: bytes })
            }

            /// Build from raw bytes known to be a valid code, as the tables
            /// hold, without checking them.
            #[inline]
            #[allow(dead_code)]
            pub(crate) const fn from_raw_unchecked(bytes: [u8; 4]) -> Self {
                Self { code: bytes }
            }

            /// The raw byte-wise representation: the code's ASCII characters
            /// padded with `0`, all zero for `DEFAULT`.
            #[inline]
            pub const fn to_raw(&self) -> [u8; 4] {
                self.code
            }

            /// This code, or `other` if this is `DEFAULT`.
            #[inline]
            pub fn or(self, other: Self) -> Self {
                if self.is_default() { other } else { self }
            }

            /// This code, or `DEFAULT` if `f` returns `false` for it.
            #[inline]
            pub fn filter(self, f: impl FnOnce(Self) -> bool) -> Self {
                if f(self) { self } else { Self::DEFAULT }
            }

            /// The code as a string, `"default"` for `DEFAULT`.
            #[inline]
            pub fn as_str(&self) -> &str {
                if self.is_default() {
                    return "default";
                }

                self.as_raw_code()
            }

            #[inline]
            fn as_raw_code(&self) -> &str {
                let code = self.code.split(|&b| b == 0).next().unwrap_or_default();

                // SAFETY: Every constructor only stores ASCII and
                // zero padding.
                unsafe { ::core::str::from_utf8_unchecked(code) }
            }

            /// Whether this is the `DEFAULT` sentinel.
            #[inline]
            pub const fn is_default(self) -> bool {
                matches!(self.code, [0, 0, 0, 0])
            }

            /// As `parse`, but keeping a code of the stored form that is
            /// missing from the current tables, for reading back what was
            /// serialized with others.
            #[allow(dead_code)]
            pub(crate) fn decode(code: &str) -> Result<Self, $err> {
                let error = match Self::parse(code) {
                    Err(error) if matches!(error.kind, $kind::Unknown) => error,
                    result => return result,
                };

                let mut raw = [0; 4];

                for (n, (b, o)) in code.trim().bytes().zip(&mut raw).enumerate() {
                    *o = $crate::macros::case::$to_case(n, b);
                }

                Self::from_raw_shape(raw).ok_or(error)
            }

            /// Copy `input` into `buf` with normalized case, or `None` if it
            /// is too long or not alphabetic.
            #[allow(dead_code)]
            fn normalize<'a>(buf: &'a mut [u8; 4], input: &str) -> Option<&'a str> {
                let bytes = input.as_bytes();
                let out = buf.get_mut(..bytes.len())?;

                for (n, (b, o)) in bytes.iter().zip(out.iter_mut()).enumerate() {
                    if !b.is_ascii_alphabetic() {
                        return None;
                    }

                    *o = $crate::macros::case::$to_case(n, *b);
                }

                ::core::str::from_utf8(out).ok()
            }
        }

        impl ::core::fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.pad(self.as_str())
            }
        }

        impl ::core::str::FromStr for $name {
            type Err = $err;

            #[inline]
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse(s)
            }
        }

        #[cfg(feature = "serde")]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
        impl ::serde::Serialize for $name {
            #[inline]
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.serialize_str(self.as_str())
            }
        }

        /// From the string form, keeping a well-formed code that is missing from the
        /// tables; see [Serialization](crate#serialization).
        #[cfg(feature = "serde")]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = "serde")))]
        impl<'de> ::serde::Deserialize<'de> for $name {
            #[inline]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                struct Visitor;

                impl ::serde::de::Visitor<'_> for Visitor {
                    type Value = $name;

                    #[inline]
                    fn expecting(
                        &self,
                        formatter: &mut ::core::fmt::Formatter,
                    ) -> ::core::fmt::Result {
                        formatter.write_str($expecting)
                    }

                    #[inline]
                    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
                    where
                        E: ::serde::de::Error,
                    {
                        $name::decode(v).map_err(::serde::de::Error::custom)
                    }
                }

                deserializer.deserialize_str(Visitor)
            }
        }

        code_musli!("musli02", musli_core02, $name);

        /// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
        #[cfg(feature = "sqll")]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
        impl ::sqll_core::FromColumn<'_> for $name {
            type Type = ::sqll_core::ty::Integer;

            #[inline]
            fn from_column<S>(
                stmt: &S,
                index: ::sqll_core::ty::Integer,
            ) -> ::sqll_core::Result<Self>
            where
                S: ?Sized + ::sqll_core::Columns,
            {
                let value = i64::from_column(stmt, index)?;

                // Only the shape is checked, so that a code missing from the
                // current tables still reads.
                if let Ok(value) = u32::try_from(value)
                    && let Some(code) = $name::from_raw_shape(value.to_be_bytes())
                {
                    return Ok(code);
                }

                Err(::sqll_core::Error::mismatch($stored_msg))
            }
        }

        /// Stored as an integer; see [Storage in SQLite](crate#storage-in-sqlite).
        #[cfg(feature = "sqll")]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = "sqll")))]
        impl ::sqll_core::BindValue for $name {
            #[inline]
            fn bind_value<S>(
                &self,
                stmt: &mut S,
                index: ::sqll_core::Index,
            ) -> ::sqll_core::Result<()>
            where
                S: ?Sized + ::sqll_core::Parameters,
            {
                stmt.bind_integer(index, i64::from(u32::from_be_bytes(self.code)))
            }
        }

        #[cfg(feature = "yew023")]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = "yew023")))]
        impl ::yew023::html::IntoPropValue<::yew023::virtual_dom::VNode> for $name {
            #[inline]
            fn into_prop_value(self) -> ::yew023::virtual_dom::VNode {
                ::alloc::string::ToString::to_string(&self).into()
            }
        }
    };
}

/// musli `Encode` and `Decode` for a code type defined by `define_code!`, as
/// its string form, against the musli-core named `$musli` under `$feature`.
#[allow(unused_macros)]
macro_rules! code_musli {
    ($feature:literal, $musli:ident, $name:ident) => {
        #[cfg(feature = $feature)]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = $feature)))]
        impl<M> ::$musli::Encode<M> for $name {
            type Encode = Self;

            #[inline]
            fn encode<E>(&self, encoder: E) -> Result<(), E::Error>
            where
                E: ::$musli::Encoder<Mode = M>,
            {
                // Not `musli::display::encode`, which formats into a buffer
                // allocated through `Encoder::collect_string`: the code is
                // already a `&str`.
                encoder.encode_string(self.as_str())
            }

            #[inline]
            fn as_encode(&self) -> &Self::Encode {
                self
            }
        }

        /// From the string form, keeping a well-formed code that is missing from the
        /// tables; see [Serialization](crate#serialization).
        #[cfg(feature = $feature)]
        #[cfg_attr(koine_docsrs, doc(cfg(feature = $feature)))]
        impl<'de, M, A> ::$musli::Decode<'de, M, A> for $name
        where
            A: ::$musli::Allocator,
        {
            #[inline]
            fn decode<D>(decoder: D) -> Result<Self, D::Error>
            where
                D: ::$musli::Decoder<'de, Mode = M, Allocator = A>,
            {
                let cx = decoder.cx();
                decoder.decode_unsized(|code: &str| {
                    $name::decode(code).map_err(|error| ::$musli::Context::message(cx, error))
                })
            }
        }
    };
}

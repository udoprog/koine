//! The value types encode as their string forms, and are stored in sqll as
//! integers.

#![cfg(all(
    feature = "locale",
    any(feature = "serde", feature = "musli02", feature = "sqll")
))]

use koine::{Country, Language, Locale, Region, Script};

#[cfg(feature = "serde")]
#[test]
fn serde_scripts() {
    let locale = Locale::new(Language::new(b"zho"), Country::new(b"TW")).with_script(Script::HANT);
    let value = (Script::HANT, Script::DEFAULT, locale);
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, r#"["Hant","default","zh-Hant-TW"]"#);
    assert_eq!(
        serde_json::from_str::<(Script, Script, Locale)>(&json).unwrap(),
        value
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_regions() {
    let locale = Locale::new(Language::new(b"spa"), Country::DEFAULT);
    let locale = locale.with_region(Region::LATIN_AMERICA);
    let value = (Region::LATIN_AMERICA, Region::DEFAULT, locale);
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, r#"["419","default","es-419"]"#);
    assert_eq!(
        serde_json::from_str::<(Region, Region, Locale)>(&json).unwrap(),
        value
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_uses_the_string_form() {
    let value = (Language::ENG, Country::US, Locale::EN_US, Locale::DEFAULT);
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, r#"["eng","US","en-US","default"]"#);
    assert_eq!(
        serde_json::from_str::<(Language, Country, Locale, Locale)>(&json).unwrap(),
        value
    );

    assert_eq!(
        serde_json::from_str::<Language>(r#""en""#).unwrap(),
        Language::ENG
    );
    assert_eq!(
        serde_json::from_str::<(Language, Country, Script, Region, Locale)>(
            r#"["", "", "", "", ""]"#
        )
        .unwrap(),
        Default::default()
    );

    let err = serde_json::from_str::<Locale>(r#""en-USA""#).unwrap_err();
    assert!(err.to_string().contains("malformed locale code"), "{err}");
}

/// A well-formed code missing from the tables, such as one retired after it was
/// serialized, reads back intact.
#[cfg(feature = "serde")]
#[test]
fn serde_keeps_codes_missing_from_the_tables() {
    type Values = (Language, Script, Country, Region, Region, Locale);

    let json = r#"["qqq","Qqqq","QQ","QQ","999","qqq-Qqqq-QQ"]"#;
    let values = serde_json::from_str::<Values>(json).unwrap();
    assert_eq!(serde_json::to_string(&values).unwrap(), json);

    // Which language it was cannot be told.
    let err = serde_json::from_str::<Language>(r#""zz""#).unwrap_err();
    assert!(err.to_string().contains("unknown language code"), "{err}");
    assert!(serde_json::from_str::<Script>(r#""Qqq""#).is_err());
    assert!(serde_json::from_str::<Country>(r#""QQQ""#).is_err());
    assert!(serde_json::from_str::<Region>(r#""9999""#).is_err());
}

/// The musli tests, against the musli named `$musli` under `$feature`.
macro_rules! musli_tests {
    ($feature:literal, $musli:ident, $module:ident) => {
        #[cfg(feature = $feature)]
        mod $module {
            use super::*;

            #[test]
            fn musli_uses_the_string_form() {
                let value = (Language::ENG, Country::US, Locale::EN_US, Locale::DEFAULT);
                let json = ::$musli::json::to_string(&value).unwrap();
                assert_eq!(json, r#"["eng","US","en-US","default"]"#);
                assert_eq!(
                    ::$musli::json::from_str::<(Language, Country, Locale, Locale)>(&json).unwrap(),
                    value
                );
            }

            #[test]
            fn musli_regions() {
                // The longest a locale gets: 3 letters, 4 letters and 3 digits.
                let locale = Locale::new(Language::new(b"yue"), Country::DEFAULT)
                    .with_script(Script::HANT)
                    .with_region(Region::LATIN_AMERICA);
                let value = (Region::LATIN_AMERICA, Region::new(b"XK"), locale);
                let bytes = ::$musli::storage::to_vec(&value).unwrap();
                assert_eq!(
                    ::$musli::storage::from_slice::<(Region, Region, Locale)>(&bytes).unwrap(),
                    value
                );
                let json = ::$musli::json::to_string(&value).unwrap();
                assert_eq!(json, r#"["419","XK","yue-Hant-419"]"#);
            }

            #[test]
            fn musli_scripts() {
                let locale = Locale::new(Language::new(b"yue"), Country::new(b"HK"))
                    .with_script(Script::HANT);
                let value = (Script::HANT, locale);
                let bytes = ::$musli::storage::to_vec(&value).unwrap();
                assert_eq!(
                    ::$musli::storage::from_slice::<(Script, Locale)>(&bytes).unwrap(),
                    value
                );
                let json = ::$musli::json::to_string(&value).unwrap();
                assert_eq!(json, r#"["Hant","yue-Hant-HK"]"#);
            }

            /// `["eng","US","en-US","default"]` in the storage format.
            const STORAGE: &[u8] = &[
                4, 3, 101, 110, 103, 2, 85, 83, 5, 101, 110, 45, 85, 83, 7, 100, 101, 102, 97, 117,
                108, 116,
            ];

            /// The same in the wire format.
            const WIRE: &[u8] = &[
                132, 67, 101, 110, 103, 66, 85, 83, 69, 101, 110, 45, 85, 83, 71, 100, 101, 102,
                97, 117, 108, 116,
            ];

            /// The encoded bytes are pinned, so a change to how the impls
            /// encode cannot change the wire format unnoticed.
            #[test]
            fn musli_encoding_is_pinned() {
                let value = (Language::ENG, Country::US, Locale::EN_US, Locale::DEFAULT);
                let storage = ::$musli::storage::to_vec(&value).unwrap();
                let wire = ::$musli::wire::to_vec(&value).unwrap();
                assert_eq!(storage, STORAGE);
                assert_eq!(wire, WIRE);
                assert_eq!(
                    ::$musli::storage::from_slice::<(Language, Country, Locale, Locale)>(&storage)
                        .unwrap(),
                    value
                );
                assert_eq!(
                    ::$musli::wire::from_slice::<(Language, Country, Locale, Locale)>(&wire)
                        .unwrap(),
                    value
                );
            }

            #[test]
            fn musli_decode_parses_and_reports_errors() {
                assert_eq!(
                    ::$musli::json::from_str::<Language>(r#""en""#).unwrap(),
                    Language::ENG
                );
                assert_eq!(
                    ::$musli::json::from_str::<Country>(r#""us""#).unwrap(),
                    Country::US
                );
                let err = ::$musli::json::from_str::<Locale>(r#""en-USA""#).unwrap_err();
                assert!(err.to_string().contains("malformed locale code"), "{err}");
                assert!(::$musli::json::from_str::<Language>(r#""zz""#).is_err());
                assert!(::$musli::json::from_str::<Country>(r#""USA""#).is_err());
            }

            #[test]
            fn musli_keeps_codes_missing_from_the_tables() {
                type Values = (Language, Script, Country, Region, Region, Locale);

                let json = r#"["qqq","Qqqq","QQ","QQ","999","qqq-Qqqq-QQ"]"#;
                let values = ::$musli::json::from_str::<Values>(json).unwrap();
                assert_eq!(::$musli::json::to_string(&values).unwrap(), json);
                let bytes = ::$musli::storage::to_vec(&values).unwrap();
                assert_eq!(
                    ::$musli::storage::from_slice::<Values>(&bytes).unwrap(),
                    values
                );
            }
        }
    };
}

musli_tests!("musli02", musli, musli02_tests);

#[cfg(feature = "sqll")]
#[allow(clippy::arithmetic_side_effects)]
mod sqll_tests {
    use core::ffi::{CStr, c_int};

    use sqll_core::{
        BindValue, Code, Column, Columns, Error, FromColumn, Index, Parameters, Result, Row, Text,
        ValueType,
    };

    use super::*;

    /// A row of integers which is bound to and read from without SQLite.
    #[derive(Default)]
    struct Integers {
        columns: [i64; 3],
    }

    impl Integers {
        fn get(&self, column: Column) -> Option<i64> {
            self.columns
                .get(usize::try_from(column.raw()).ok()?)
                .copied()
        }
    }

    fn unsupported<T>() -> Result<T> {
        Err(Error::mismatch("only integers are supported"))
    }

    impl Parameters for Integers {
        fn bind_parameter_index(&self, _: &CStr) -> Option<Index> {
            None
        }

        fn bind_null(&mut self, _: Index) -> Result<()> {
            unsupported()
        }

        fn bind_integer(&mut self, index: Index, value: i64) -> Result<()> {
            self.columns[usize::try_from(index.raw() - 1).unwrap()] = value;
            Ok(())
        }

        fn bind_float(&mut self, _: Index, _: f64) -> Result<()> {
            unsupported()
        }

        fn bind_text(&mut self, _: Index, _: &Text) -> Result<()> {
            unsupported()
        }

        fn bind_blob(&mut self, _: Index, _: &[u8]) -> Result<()> {
            unsupported()
        }
    }

    impl Columns for Integers {
        fn column_count(&self) -> c_int {
            3
        }

        fn column_type(&self, column: Column) -> ValueType {
            self.get(column)
                .map_or(ValueType::NULL, |_| ValueType::INTEGER)
        }

        fn column_name(&self, _: Column) -> Option<&Text> {
            None
        }

        fn column_len(&mut self, _: Column) -> Result<usize> {
            unsupported()
        }

        fn column_integer(&self, column: Column) -> Result<i64> {
            self.get(column)
                .ok_or_else(|| Error::new(Code::RANGE, "no such column"))
        }

        fn column_float(&self, _: Column) -> Result<f64> {
            unsupported()
        }

        fn column_text(&self, _: Column) -> Result<&Text> {
            unsupported()
        }

        fn column_blob(&self, _: Column) -> Result<&[u8]> {
            unsupported()
        }
    }

    type Values = (Language, Country, Locale);

    fn store((language, country, locale): Values) -> Result<[i64; 3]> {
        let mut stmt = Integers::default();
        language.bind_value(&mut stmt, Index::BIND)?;
        country.bind_value(&mut stmt, Index::BIND + 1)?;
        locale.bind_value(&mut stmt, Index::BIND + 2)?;
        Ok(stmt.columns)
    }

    fn load(raw: [i64; 3]) -> Result<Values> {
        Values::from_row(&mut Integers { columns: raw })
    }

    /// The stored integers are a stable format: changing any of them breaks every
    /// database written before.
    #[test]
    fn stored_values() -> Result<()> {
        assert_eq!(Locale::EN_US.to_u64(), 0x5553_0000_656e_6700);
        assert_eq!(Locale::DEFAULT.to_u64(), 0);

        for (values, raw) in [
            (
                (Language::ENG, Country::US, Locale::EN_US),
                [0x656e_6700, 0x5553_0000, 0x5553_0000_656e_6700],
            ),
            (
                (Language::DEFAULT, Country::DEFAULT, Locale::DEFAULT),
                [0, 0, 0],
            ),
        ] {
            assert_eq!(store(values)?, raw);
            assert_eq!(load(raw)?, values);
        }

        Ok(())
    }

    /// As `stored_values`, for scripts.
    #[test]
    fn stored_scripts() -> Result<()> {
        for (code, raw) in [
            ("zh-Hant-TW", 0x5457_0405_7a68_6fd4),
            ("sr-Latn", 0x0000_0606_7372_708e),
        ] {
            let locale = code.parse::<Locale>().unwrap();
            let mut stmt = Integers::default();
            locale.bind_value(&mut stmt, Index::BIND)?;
            assert_eq!(stmt.columns[0], raw, "{code}: {:#x}", stmt.columns[0]);
            assert_eq!(<(Locale,)>::from_row(&mut stmt)?, (locale,));
        }

        let mut stmt = Integers::default();
        Script::HANT.bind_value(&mut stmt, Index::BIND)?;
        assert_eq!(stmt.columns[0], 0x4861_6e74);
        assert_eq!(<(Script,)>::from_row(&mut stmt)?, (Script::HANT,));
        Ok(())
    }

    /// As `stored_values`, for regions.
    #[test]
    fn stored_regions() -> Result<()> {
        for (code, raw) in [
            ("es-419", 0x01a3_0000_7370_6100),
            ("en-001", 0x0001_0000_656e_6700),
            ("sq-XK", 0x584b_0000_7371_6900),
            ("zh-Hant-419", 0x01a3_0405_7a68_6fd4),
        ] {
            let locale = code.parse::<Locale>().unwrap();
            let mut stmt = Integers::default();
            locale.bind_value(&mut stmt, Index::BIND)?;
            assert_eq!(stmt.columns[0], raw, "{code}: {:#x}", stmt.columns[0]);
            assert_eq!(<(Locale,)>::from_row(&mut stmt)?, (locale,));
        }

        for (code, raw) in [("419", 0x3431_3900), ("US", 0x5553_0000), ("", 0)] {
            let region = Region::from_stored(code).unwrap();
            let mut stmt = Integers::default();
            region.bind_value(&mut stmt, Index::BIND)?;
            assert_eq!(stmt.columns[0], raw, "{code}: {:#x}", stmt.columns[0]);
            assert_eq!(<(Region,)>::from_row(&mut stmt)?, (region,));
        }

        Ok(())
    }

    /// A well-formed code missing from the tables, such as one retired after it
    /// was stored, reads back intact.
    #[test]
    fn keeps_codes_missing_from_the_tables() -> Result<()> {
        // "qqq" and "QQ" are well formed but in neither table.
        let language = 0x7171_7100_i64;
        let country = 0x5151_0000_i64;

        for (locale, code) in [
            ((country << 32) | language, "qqq-QQ"),
            // A known language with an unknown country.
            ((country << 32) | 0x656e_6700, "en-QQ"),
        ] {
            let raw = [language, country, locale];
            let values = load(raw)?;
            assert_eq!(values.0.as_str(), "qqq");
            assert_eq!(values.1.as_str(), "QQ");
            assert_eq!(values.2.to_string(), code);
            assert_eq!(store(values)?, raw);
        }

        Ok(())
    }

    /// A country or script stored without a language reads as `DEFAULT`.
    #[test]
    fn no_language_reads_as_the_default() -> Result<()> {
        // "US", "Latn" and "Latn" with "US".
        for raw in [
            0x5553_0000_0000_0000,
            0x0000_0606_0000_008e,
            0x5553_0606_0000_008e,
        ] {
            assert_eq!(
                <(Locale,)>::from_row(&mut Integers {
                    columns: [raw, 0, 0]
                })?,
                (Locale::DEFAULT,)
            );
        }

        Ok(())
    }

    #[test]
    fn malformed_values_are_errors() {
        fn code<T>(value: i64) -> Option<Code>
        where
            T: for<'stmt> FromColumn<'stmt, Type = sqll_core::ty::Integer>,
        {
            let mut stmt = Integers {
                columns: [value, 0, 0],
            };
            <(T,)>::from_row(&mut stmt).err().map(|e| e.code())
        }

        // Digits, a gap in the padding, the wrong case.
        for bad in [0x3132_3300, 0x7100_7100, 0x5555_5500] {
            assert_eq!(code::<Locale>(bad), Some(Code::MISMATCH), "{bad:#x}");
            assert_eq!(code::<Language>(bad), Some(Code::MISMATCH), "{bad:#x}");
        }

        // Digits, the wrong case, more than 32 bits, negative.
        for bad in [0x3132_0000, 0x7573_0000, 0x5553_0000_0000, -1] {
            assert_eq!(code::<Country>(bad), Some(Code::MISMATCH), "{bad:#x}");
        }
    }
}

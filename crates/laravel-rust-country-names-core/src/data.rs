//! The embedded names and their caches.
//!
//! Provenance: `data/country-names.json.gz` holds the 130 JSON files of `laravel-lang/native-country-names`
//! 1.8.0 (`1d293138e34eb9e914bc4568cdebac2cb0a2eb0e`, MIT), each as the rows of the file in its
//! own order: `_native` names every locale's country in that locale's own language, and every other
//! file names them all in one display locale. `scripts/embed-data` rebuilds the bundle and records
//! the hashes in `data/PROVENANCE.json`.
//!
//! The bundle is a compile-time constant that the tests compare with the PHP fixtures. A bundle
//! that fails to decompress or parse is therefore a packaging error: it panics at first use
//! instead of making every accessor fallible.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::{LazyLock, OnceLock};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::{Country, SortBy};

/// The display locale whose list gives each country its native name. PHP: `CountryNames::$default`.
pub(crate) const DEFAULT: &str = "_native";

/// The decompressed bundle. Its text is borrowed by [`FILES`] for the life of the process.
static TEXT: LazyLock<String> = LazyLock::new(decompress);

/// One display locale: its rows in the file's order, and a sorted order once it is asked for.
pub(crate) struct File {
    /// The display locale: `_native` or a canonical code.
    pub locale: &'static str,
    /// The rows, in the file's order.
    pub countries: Box<[Country]>,
    /// The rows by locale, built the first time that order is asked for.
    by_key: OnceLock<Box<[Country]>>,
    /// The rows by localized name, built the first time that order is asked for.
    by_name: OnceLock<Box<[Country]>>,
}

impl File {
    /// The rows in the order a sort asks for.
    pub fn sorted(&self, sort: SortBy) -> &[Country] {
        match sort {
            SortBy::None => &self.countries,
            SortBy::Key => self
                .by_key
                .get_or_init(|| sorted(&self.countries, |country| country.locale)),
            SortBy::Value => self
                .by_name
                .get_or_init(|| sorted(&self.countries, |country| country.localized)),
        }
    }
}

/// A stable sort by bytes, as PHP's `ksort()` and `asort()` compare strings: equal keys keep the
/// order of the file.
fn sorted(countries: &[Country], by: fn(&Country) -> &'static str) -> Box<[Country]> {
    let mut rows = countries.to_vec();
    rows.sort_by(|a, b| by(a).cmp(by(b)));
    rows.into_boxed_slice()
}

/// Every display locale, in the order of its name: `_native` first, then the 129 canonical codes.
static FILES: LazyLock<Vec<File>> = LazyLock::new(|| {
    let tables: BTreeMap<&str, Vec<(&str, &str, &str, &str)>> = parse(&TEXT);
    tables
        .into_iter()
        .map(|(locale, rows)| File {
            locale,
            countries: rows
                .into_iter()
                .map(|(locale, code, native, localized)| Country {
                    locale,
                    code,
                    native,
                    localized,
                })
                .collect(),
            by_key: OnceLock::new(),
            by_name: OnceLock::new(),
        })
        .collect()
});

/// The locales that have a country, in the order of the data files.
static LOCALES: LazyLock<Box<[&'static str]>> = LazyLock::new(|| {
    file(DEFAULT)
        .map(|file| file.countries.iter().map(|country| country.locale).collect())
        .unwrap_or_default()
});

/// The file of a display locale.
pub(crate) fn file(locale: &str) -> Option<&'static File> {
    FILES
        .binary_search_by(|file| file.locale.cmp(locale))
        .ok()
        .map(|at| &FILES[at])
}

/// The locales that have a country, in the order of the data files.
pub(crate) fn locales() -> &'static [&'static str] {
    &LOCALES
}

/// The file a call reads: the display locale's, or the default's when the locale is empty, `"0"`
/// or has no file. PHP: `CountryNames::locale()` and `CountryNames::path()`.
pub(crate) fn file_of(default: &str, locale: Option<&str>) -> Option<&'static File> {
    match locale
        .filter(|locale| !locale.is_empty() && *locale != "0")
        .and_then(file)
    {
        Some(file) => Some(file),
        None => file(default),
    }
}

/// Fail because the bundle isn't what `scripts/embed-data` writes. Unreachable otherwise; see the
/// module docs.
#[cold]
pub(crate) fn corrupt(message: impl std::fmt::Display) -> ! {
    panic!("the embedded country names are corrupt: {message}")
}

fn decompress() -> String {
    let mut text = String::new();
    let compressed: &[u8] = include_bytes!("../data/country-names.json.gz");
    if let Err(error) = GzDecoder::new(compressed).read_to_string(&mut text) {
        corrupt(error);
    }
    text
}

fn parse<'t, T: Deserialize<'t>>(text: &'t str) -> T {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => corrupt(error),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use super::File;
    use crate::{Country, SortBy};

    /// Every data file is sorted by locale already, so no list of the bundle shows that `Key`
    /// sorts. This file isn't sorted: it does.
    #[test]
    fn key_sort_sorts_a_file_that_is_not_sorted() {
        let row = |locale, native, localized| Country {
            locale,
            code: "XX",
            native,
            localized,
        };
        let file = File {
            locale: "test",
            countries: [
                row("zu", "Iningizimu Afrika", "Iningizimu Afrika"),
                row("af", "Suid-Afrika", "Suid-Afrika"),
                row("mni_Mtei", "India", "India"),
                row("de_CH", "Schweiz", "Schweiz"),
                row("am", "ኢትዮጵያ", "ኢትዮጵያ"),
            ]
            .into_iter()
            .collect(),
            by_key: OnceLock::new(),
            by_name: OnceLock::new(),
        };
        let locales = |sort| {
            file.sorted(sort)
                .iter()
                .map(|country| country.locale)
                .collect::<Vec<_>>()
        };

        assert_eq!(locales(SortBy::None), ["zu", "af", "mni_Mtei", "de_CH", "am"]);
        assert_eq!(locales(SortBy::Key), ["af", "am", "de_CH", "mni_Mtei", "zu"]);
        assert_eq!(locales(SortBy::Value), ["mni_Mtei", "zu", "de_CH", "af", "am"]);
    }
}

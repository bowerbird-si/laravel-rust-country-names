//! The native country names of the Laravel-Lang project, without a framework.
//!
//! A port of [`laravel-lang/native-country-names`](https://github.com/Laravel-Lang/native-country-names)
//! 1.8.0 (MIT): for each of the 129 locales the project publishes, the country it belongs to, with
//! the country's name in the locale's own language and in every one of those locales.
//!
//! The names are compiled into the binary: nothing is read from disk at runtime. The tests compare
//! every list with fixtures that the PHP package generated.
//!
//! ```
//! use laravel_rust_country_names_core::{SortBy, country, get, locales};
//!
//! // The country of every locale, as French names it, sorted by locale.
//! let french = get(Some("fr"), SortBy::Key);
//! let german = french.iter().find(|country| country.locale == "de");
//! assert_eq!(german.map(|country| country.localized), Some("Allemagne"));
//!
//! // One locale's country, with its native name and its name in a display locale.
//! let japan = country("ja", Some("en"));
//! assert_eq!(japan.map(|country| (country.code, country.native, country.localized)), Some(("JP", "日本", "Japan")));
//!
//! // An empty or unknown display locale gives the native names.
//! assert_eq!(get(None, SortBy::None), get(Some("qwerty"), SortBy::None));
//! assert_eq!(country("nl", None).map(|country| country.localized), Some("Nederland"));
//!
//! // The locales that have a country.
//! assert_eq!(locales().len(), 129);
//! assert!(locales().contains(&"de_CH"));
//! ```
//!
//! Community package, not affiliated with Laravel.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod data;

/// How to sort a list of countries. PHP: `LaravelLang\NativeCountryNames\Enums\SortBy`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SortBy {
    /// The order of the data file, which is alphabetical by locale. PHP: `SortBy::None`.
    #[default]
    None,
    /// By locale. PHP: `SortBy::Key`.
    Key,
    /// By the name in the display locale, comparing bytes. PHP: `SortBy::Value`, which leaves the
    /// list in the order of the file; see "Differences from PHP" in the README.
    Value,
}

/// The country of one locale.
///
/// PHP: `LaravelLang\NativeCountryNames\Data\CountryData`, which has the last three fields; the
/// first is the key of PHP's collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Country {
    /// The locale whose country this is: a canonical code such as `de` or `de_CH`.
    pub locale: &'static str,
    /// The country's ISO 3166-1 alpha-2 code in upper case, or `001` for the world. PHP:
    /// `CountryData::$code`.
    pub code: &'static str,
    /// The country's name in the locale's own language. PHP: `CountryData::$native`.
    pub native: &'static str,
    /// The country's name in the display locale. PHP: `CountryData::$localized`.
    pub localized: &'static str,
}

/// The display locale whose list gives each country its native name. PHP: `CountryNames::$default`.
pub const DEFAULT: &str = data::DEFAULT;

/// The country of every locale, as the display locale names it.
///
/// PHP: `CountryNames::get($locale, $sortBy)`. [`None`], an empty or `"0"` locale, and a locale
/// without a list all give [`DEFAULT`], as PHP falls back to its default file.
///
/// ```
/// use laravel_rust_country_names_core::{SortBy, get};
///
/// let native = get(None, SortBy::None);
/// assert_eq!(native.len(), 129);
/// assert_eq!(native[0].code, "ZA");
/// assert_eq!(native[0].localized, "Suid-Afrika");
/// assert_eq!(get(Some("qwerty"), SortBy::None), native);
/// assert_eq!(get(Some("FR"), SortBy::None), native);
/// assert_eq!(get(Some("de"), SortBy::Key)[0].locale, "af");
/// ```
#[must_use]
pub fn get(locale: Option<&str>, sort: SortBy) -> &'static [Country] {
    get_or(DEFAULT, locale, sort)
}

/// The country of every locale, with another default than [`DEFAULT`].
///
/// PHP: `CountryNames::get()` after `CountryNames::$default` was changed: the display locale's
/// list, or that of `default` when the locale is empty, `"0"` or has no list. A default without a
/// list gives an empty list; PHP throws a `TypeError` there.
///
/// ```
/// use laravel_rust_country_names_core::{SortBy, get, get_or};
///
/// let french = get_or("fr", None, SortBy::None);
/// assert_eq!(french[0].localized, "Afrique Du Sud");
/// assert_eq!(get_or("fr", Some("fr"), SortBy::None), french);
/// assert!(get_or("fr", Some("en"), SortBy::None) != french);
/// assert!(get_or("nowhere", None, SortBy::None).is_empty());
/// ```
#[must_use]
pub fn get_or(default: &str, locale: Option<&str>, sort: SortBy) -> &'static [Country] {
    data::file_of(default, locale).map_or(&[], |file| file.sorted(sort))
}

/// The country of one locale, named in a display locale.
///
/// No single call in PHP: `CountryNames::get($display)->get($locale)`. The display locale is
/// found as [`get`] finds it. `None` when the locale isn't one of the 129, or the display locale
/// and the default have no list.
///
/// ```
/// use laravel_rust_country_names_core::country;
///
/// let german = country("de", Some("fr"));
/// assert_eq!(german.map(|country| country.localized), Some("Allemagne"));
/// assert_eq!(country("DE", Some("fr")), None);
/// assert_eq!(country("qwerty", None), None);
/// ```
#[must_use]
pub fn country(locale: &str, display: Option<&str>) -> Option<Country> {
    country_or(DEFAULT, locale, display)
}

/// The country of one locale, named in a display locale, with another default than [`DEFAULT`].
///
/// ```
/// use laravel_rust_country_names_core::country_or;
///
/// assert_eq!(country_or("fr", "de", None).map(|country| country.localized), Some("Allemagne"));
/// assert_eq!(country_or("fr", "de", Some("qwerty")).map(|country| country.localized), Some("Allemagne"));
/// assert_eq!(country_or("nowhere", "de", None), None);
/// ```
#[must_use]
pub fn country_or(default: &str, locale: &str, display: Option<&str>) -> Option<Country> {
    data::file_of(default, display)?
        .countries
        .iter()
        .copied()
        .find(|country| country.locale == locale)
}

/// The locales that have a country, in the order of the data files. PHP: the keys of
/// `CountryNames::get()`.
///
/// ```
/// use laravel_rust_country_names_core::locales;
///
/// assert_eq!(locales().first(), Some(&"af"));
/// assert_eq!(locales().last(), Some(&"zu"));
/// ```
#[must_use]
pub fn locales() -> &'static [&'static str] {
    data::locales()
}

/// The sources of the embedded data: the package, its version, its commit and the hashes of its files.
pub mod provenance {
    /// The JSON object in `data/PROVENANCE.json`, as the crate ships it.
    pub const JSON: &str = include_str!("../data/PROVENANCE.json");
}

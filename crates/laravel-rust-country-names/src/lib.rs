//! Country names for [Laravel for Rust](https://github.com/laravel/rust-framework): for each of
//! the 129 locales the Laravel-Lang project publishes, the country it belongs to, with the
//! country's name in its own language and in every other locale.
//!
//! A Rust port of [`laravel-lang/native-country-names`](https://github.com/Laravel-Lang/native-country-names)
//! 1.8.0. The data and the lookups are in [`laravel_rust_country_names_core`], which also serves
//! programs without the framework; this crate adds a configuration section for the default display
//! locale, a service provider and a helper for each call. Community package, not affiliated with
//! Laravel.
//!
//! Register the provider in the application's builders, then inject the [`CountryNames`] service or
//! call the helpers of this crate from anywhere inside the application:
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_country_names::CountryNamesServiceProvider;
//!
//! let _builder = Application::configure().with_providers(|providers| {
//!     providers.add(CountryNamesServiceProvider::new());
//! });
//! ```
//!
//! ```
//! use laravel::container::Inject;
//! use laravel_rust_country_names::{Country, CountryNames, SortBy};
//!
//! /// The options of a language picker: every locale's country, as the request's locale names it.
//! async fn picker(names: Inject<CountryNames>, display: &str) -> Vec<(String, String)> {
//!     // PHP: CountryNames::get($display, SortBy::Key)
//!     names.get(Some(display), SortBy::Key)
//!         .iter()
//!         .map(|country: &Country| (country.locale.to_owned(), country.localized.to_owned()))
//!         .collect()
//! }
//!
//! async fn switch(names: Inject<CountryNames>) -> Option<Country> {
//!     // PHP: CountryNames::get('fr')->get('de')
//!     names.country("de", Some("fr"))
//! }
//! # let _ = (picker, switch);
//! ```
//!
//! PHP's `CountryNames::$default` becomes [`CountryNamesConfig::default_locale`], read from
//! `COUNTRY_NAMES_DEFAULT_LOCALE` and changed in code.
//!
// The README and the guides live in the repository, and their code blocks run as doctests of the
// crate, so they can't go stale. build.rs sets `user_docs` when the files are there: a packaged
// crate ships without them.
#![cfg_attr(
    all(doctest, user_docs),
    doc = include_str!("../../../README.md"),
    doc = include_str!("../../../docs/index.md"),
    doc = include_str!("../../../docs/getting-started.md"),
    doc = include_str!("../../../docs/cookbook.md"),
    doc = include_str!("../../../docs/migrating-from-php.md")
)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod provider;
mod service;

pub use laravel_rust_country_names_core as core;
pub use laravel_rust_country_names_core::{Country, DEFAULT, SortBy};

pub use crate::config::CountryNamesConfig;
pub use crate::provider::CountryNamesServiceProvider;
pub use crate::service::CountryNames;

/// The [`CountryNames`] service of the application, as `Inject<CountryNames>` gets it.
///
/// The helpers below are the shorter way to each call.
pub async fn country_names() -> laravel::Result<laravel::container::Inject<CountryNames>> {
    laravel::resolve::<CountryNames>().await
}

macro_rules! helper {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty => |$service:ident| $body:expr) => {
        $(#[$doc])*
        pub async fn $name($($arg: $ty),*) -> laravel::Result<$ret> {
            let $service = crate::country_names().await?;
            Ok($body)
        }
    };
}

helper!(
    /// The country of every locale, as the display locale names it. PHP: `CountryNames::get()`.
    ///
    /// An empty or unknown display locale gives the list of the configured default locale
    /// (`COUNTRY_NAMES_DEFAULT_LOCALE`, `_native` by default).
    get(locale: Option<&str>, sort: SortBy) -> &'static [Country] => |service| service.get(locale, sort)
);

helper!(
    /// The country of one locale, named in a display locale, or `None` for a locale without one.
    /// PHP: `CountryNames::get($display)->get($locale)`.
    country(locale: &str, display: Option<&str>) -> Option<Country> => |service| service.country(locale, display)
);

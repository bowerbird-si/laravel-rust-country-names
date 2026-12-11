//! The service of Laravel for Rust: the names with the application's default display locale.

use laravel_rust_country_names_core::{Country, SortBy, country_or, get_or};

/// The country names of the application, registered by [`crate::CountryNamesServiceProvider`]
/// from [`crate::CountryNamesConfig`]. Inject it with `Inject<CountryNames>`, or call the helpers
/// in the crate's root.
///
/// PHP has no service: `LaravelLang\NativeCountryNames\CountryNames` is a static class whose
/// `$default` is set once for the process. Here the default belongs to the application's
/// configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryNames {
    default_locale: String,
}

impl CountryNames {
    pub(crate) fn new(default_locale: impl Into<String>) -> Self {
        Self {
            default_locale: default_locale.into(),
        }
    }

    /// The display locale whose list an empty or unknown locale gives. PHP: `CountryNames::$default`.
    #[must_use]
    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    /// The country of every locale, as the display locale names it.
    ///
    /// PHP: `CountryNames::get($locale, $sortBy)`. [`None`], an empty or `"0"` locale, and a
    /// locale without a list all give the list of the default display locale.
    #[must_use]
    pub fn get(&self, locale: Option<&str>, sort: SortBy) -> &'static [Country] {
        get_or(&self.default_locale, locale, sort)
    }

    /// The country of one locale, named in a display locale: `None` for a locale without one.
    ///
    /// PHP: `CountryNames::get($display)->get($locale)`. The display locale is found as
    /// [`get`](Self::get) finds it.
    #[must_use]
    pub fn country(&self, locale: &str, display: Option<&str>) -> Option<Country> {
        country_or(&self.default_locale, locale, display)
    }
}

//! The package's settings. PHP has one: the static property `CountryNames::$default`.

use laravel::config::Section;

/// The settings of the country names, read from the environment and changed in code.
///
/// PHP has no configuration for this package: `CountryNames::$default` is a public static property
/// an application sets before its first call. In a Laravel for Rust application it is this section.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_country_names::CountryNamesConfig;
///
/// let _builder = Application::configure().with_config(|config, _| {
///     config.section_mut::<CountryNamesConfig>().default_locale = "fr".to_owned();
/// });
/// ```
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct CountryNamesConfig {
    /// The display locale whose list an empty or unknown locale gives (`COUNTRY_NAMES_DEFAULT_LOCALE`).
    /// PHP: `CountryNames::$default`. The default is `_native`: each country in its own language.
    #[env("COUNTRY_NAMES_DEFAULT_LOCALE", default = "_native")]
    pub default_locale: String,
}

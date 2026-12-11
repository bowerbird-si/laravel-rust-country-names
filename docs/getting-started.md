# Getting started

This page shows how to add laravel-rust-country-names to a project, call it with and without Laravel for Rust, and set its one option.

## Install

Before the first release, install the crate from the repository:

```toml
[dependencies]
laravel-rust-country-names = { git = "https://github.com/bowerbird-si/laravel-rust-country-names" }
```

Code that doesn't use Laravel for Rust takes the core crate instead. It has no dependency on a
framework:

```toml
[dependencies]
laravel-rust-country-names-core = { git = "https://github.com/bowerbird-si/laravel-rust-country-names" }
```

Both need Rust 1.99 or newer.

## Use the names

The names are compiled into the binary. Nothing is read from disk, and no application is needed:

```rust
use laravel_rust_country_names_core::{SortBy, country, get, locales};

// The country of every locale, each named in its own language.
let native = get(None, SortBy::None);
assert_eq!(native[0].locale, "af");
assert_eq!(native[0].code, "ZA");
assert_eq!(native[0].native, "Suid-Afrika");

// The same countries, as French names them, sorted by locale.
let french = get(Some("fr"), SortBy::Key);
let germany = french.iter().find(|country| country.locale == "de");
assert_eq!(germany.map(|country| country.localized), Some("Allemagne"));

// One locale's country, named in a display locale.
assert_eq!(country("ja", Some("en")).map(|country| country.localized), Some("Japan"));

// The locales that have a country.
assert_eq!(locales().len(), 129);
```

- `get(locale, sort)` gives the country of every locale, as the display locale names it.
- `country(locale, display)` gives the country of one locale. It is `None` for a locale that isn't
  one of the 129.
- An empty display locale (`None`, `""` or `"0"`) or one without a list gives the native names, as
  PHP falls back to its default file. The lookup is case-sensitive: `fr` has a list, `FR` doesn't.
- The data files are sorted by locale already, so `SortBy::Key` and `SortBy::None` give the same
  order. `SortBy::Value` sorts by the name in the display locale.

## Use it in a Laravel for Rust application

Register the provider in the application's builders:

```rust
use laravel::Application;
use laravel_rust_country_names::CountryNamesServiceProvider;

let _builder = Application::configure().with_providers(|providers| {
    providers.add(CountryNamesServiceProvider::new());
});
```

Then call a helper from anywhere inside the application, or inject the service:

```rust
use laravel::container::Inject;
use laravel_rust_country_names::{CountryNames, SortBy};

async fn picker(names: Inject<CountryNames>, display: &str) -> Vec<String> {
    names.get(Some(display), SortBy::Key).iter().map(|country| country.localized.to_owned()).collect()
}

async fn switcher(display: &str) -> laravel::Result<Vec<String>> {
    let countries = laravel_rust_country_names::get(Some(display), SortBy::Value).await?;
    Ok(countries.iter().map(|country| country.localized.to_owned()).collect())
}
```

Both give the same lists as the core crate, with the default display locale of the configuration.

## Configuration

The package has one setting:

| Setting | Variable | Default | What it does |
| --- | --- | --- | --- |
| `CountryNamesConfig::default_locale` | `COUNTRY_NAMES_DEFAULT_LOCALE` | `_native` | The display locale whose list an empty or unknown display locale gives. PHP: `CountryNames::$default`. |

The default gives each country its native name. To name them in French whenever the display locale
is empty or unknown, set the variable to `fr`, or set it in code:

```rust
use laravel::Application;
use laravel_rust_country_names::{CountryNamesConfig, CountryNamesServiceProvider};

let _builder = Application::configure()
    .with_config(|config, _| {
        config.section_mut::<CountryNamesConfig>().default_locale = "fr".to_owned();
    })
    .with_providers(|providers| {
        providers.add(CountryNamesServiceProvider::new());
    });
```

A default that has no list gives an empty list; check it against the 129 locales.

## Next

- [Cookbook](cookbook.md): the lists an application builds.
- [Migrating from PHP](migrating-from-php.md): every PHP call and its Rust equivalent.

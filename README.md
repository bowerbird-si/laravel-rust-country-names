# laravel-rust-country-names

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-country-names/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-country-names/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-country-names?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-country-names) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-country-names?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-country-names) [![PHP parity: full](https://img.shields.io/badge/parity-full%20%C2%B7%20501%20fixtures-brightgreen?style=flat&logo=php)](#php-parity) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/crates/laravel-rust-country-names/src/lib.rs) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

Rust port of [`laravel-lang/native-country-names`](https://github.com/Laravel-Lang/native-country-names): the country of every Laravel-Lang locale, named in its own language and in every other locale, for Laravel for Rust and for programs without a framework.

It gives each of the 129 locales of the Laravel-Lang project its country: the country's code, its name in the locale's own language, and its name in a display locale of your choice. The names are compiled into the binary, and the tests compare every list with fixtures that the PHP package generates.

## Quick start

```toml
[dependencies]
laravel-rust-country-names = "0.4"
```

```rust
//! Quick start: the README shows this program, and CI builds and runs it.
//!
//! The names need no application. In a Laravel for Rust application the provider registers the
//! service, and the helpers of the crate's root resolve it.

use laravel_rust_country_names::core::{SortBy, country, get, locales};

fn main() {
    // The country of every locale, as French names it, sorted by locale.
    let french = get(Some("fr"), SortBy::Key);
    let germany = french.iter().find(|country| country.locale == "de");
    let name = germany.map(|country| country.localized).unwrap_or_default();
    println!("Germany, as the French name it: {name}");
    println!("{} locales have a country", french.len());

    // One locale's country: its name in its own language and in a display locale.
    let japan = country("ja", Some("en"));
    let native = japan.map(|country| country.native).unwrap_or_default();
    let english = japan.map(|country| country.localized).unwrap_or_default();
    println!("Japan, in Japanese {native} and in English {english}");

    // Sorted by name in English, and the native list for a locale of the list.
    let english = get(Some("en"), SortBy::Value);
    println!("First in English: {} ({})", english[0].localized, english[0].locale);
    let first = locales()[0];
    let own = country(first, None).map(|country| country.native).unwrap_or_default();
    println!("The first locale, {first}, calls its country {own}");
}
```

This is [`crates/laravel-rust-country-names/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/crates/laravel-rust-country-names/examples/quickstart.rs);
CI runs it. It prints that Germany is `Allemagne` in French, that Japan is `日本` in Japanese and
`Japan` in English, that Afghanistan comes first in an English list sorted by name, and that `af`
calls its country `Suid-Afrika`.

In a Laravel for Rust application, register the provider and call the helpers:

```rust
use laravel::Application;
use laravel_rust_country_names::{Country, CountryNamesServiceProvider, SortBy};

fn app() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(CountryNamesServiceProvider::new());
    })
}

/// The options of a language picker: every locale's country, as a locale names it.
async fn picker(display: &str) -> laravel::Result<Vec<(String, String)>> {
    let countries = laravel_rust_country_names::get(Some(display), SortBy::Key).await?;
    Ok(countries
        .iter()
        .map(|country: &Country| (country.locale.to_owned(), country.localized.to_owned()))
        .collect())
}
```

The [guide](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/docs/index.md) covers the calls, the setting and the lists.

## PHP parity

<!-- kit:parity -->
Follows [laravel-lang/native-country-names](https://github.com/Laravel-Lang/native-country-names) 1.8.0 (commit `1d293138e34e`).

| Parity level | Abilities | Covered | Diverged | Planned | PHP fixtures | Last verified |
| --- | --- | --- | --- | --- | --- | --- |
| full | 14 | 7 | 7 | 0 | 501 | 2026-12-11 |

Fixtures are generated by PHP itself: PHP 8.5, laravel-lang/locale-list 20.2.0, laravel-lang/native-country-names 1.8.0.

Every ability is listed in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/parity.toml), with the tests that cover it or the reason it differs.
<!-- /kit:parity -->

## Differences from PHP

Every deliberate difference is listed here and in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/parity.toml).

Seven rows differ on purpose:

- **`SortBy::Value` sorts.** PHP's `CountryNames::get($locale, SortBy::Value)` asks `sortBy('name')`
  for rows that have no `name` key, so nothing moves and the list keeps the order of the file. The
  port sorts by the name in the display locale, stably, comparing bytes: `Éthiopie` comes after
  `Zimbabwe`, as PHP's own sorts compare strings.
- **`SortBy` has no numbers.** PHP's enum is int-backed (`None = 0`, `Key = 1`, `Value = 2`) and
  has `cases()`, `from()` and `tryFrom()`. The Rust enum has the three variants in that order and
  `SortBy::default()` is `None`; there is nothing to convert from.
- **A default without a list gives an empty list.** With `CountryNames::$default` set to a locale
  that has no data file, PHP throws a `TypeError`. The port returns an empty list.
- **No files to resolve, read or write.** PHP's `Path::resolve()`, `Path::exists()`,
  `Filesystem::load()` and `Filesystem::store()` find, read and write the package's JSON files,
  compact or pretty as `PRETTY_JSON` says. The names are compiled into the binary. An empty or
  unknown locale gives the default list in both. A path in the locale, such as
  `CountryNames::get('../data/en')`, reaches another file in PHP and gives the default list here.
- **No sort helpers for other arrays.** `Arr::sortBy()`, `Arr::sort()` and `Arr::ksort()` wrap
  `ksort()` and a sort by `name` for any array. Rust slices sort themselves. `SortBy::Key` gives the
  order of `Arr::ksort()`; for `Value` it gives the sorted order of the first difference, where
  PHP's helper leaves the order of the file.
- **No `toArray()`.** `CountryData` is `Arrayable`. `Country` is a struct with public fields: no
  collection, and no array to turn it into.
- **No collection.** `get()` returns a keyed `Collection` of `CountryData` objects in PHP. The port
  returns a static slice of `Country` values, each with its locale, which is the key of PHP's
  collection.

Two things are shaped by Rust without being a row of their own:

- **`null` is spelled.** PHP's `null` is `None`, and a backed enum is passed as its value. The
  argument can be nothing else, where PHP throws a `TypeError` for other types.
- **The default display locale is a setting.** PHP's static property `CountryNames::$default` is
  `get_or(default, …)` in the core crate and `COUNTRY_NAMES_DEFAULT_LOCALE` in the Laravel for Rust
  adapter.

[Migrating from PHP](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/docs/migrating-from-php.md) maps every call.

## Installation and configuration

```toml
[dependencies]
laravel-rust-country-names = "0.4"
```

Code that doesn't use Laravel for Rust can depend on `laravel-rust-country-names-core` the same way:
the same data and the same lookups, with no framework.

Register `CountryNamesServiceProvider` in the application's providers. It reads one variable,
`COUNTRY_NAMES_DEFAULT_LOCALE`: the display locale whose list an empty or unknown locale gives,
`_native` by default, as PHP's `CountryNames::$default`. Set it in code as well:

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

[Getting started](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/docs/getting-started.md)
shows both crates and the setting; the
[cookbook](https://github.com/bowerbird-si/laravel-rust-country-names/blob/main/docs/cookbook.md)
has the lists an application builds.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-country-names` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
| `laravel-rust-country-names-core` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
17 tests · 501 PHP fixtures (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-country-names`](https://github.com/bowerbird-si/laravel-go-country-names): the Go version of this package.
- [`laravel-rust-locales`](https://github.com/bowerbird-si/laravel-rust-locales): the Locale enum and the names of the Laravel-Lang locales.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Based on [`laravel-lang/native-country-names`](https://github.com/Laravel-Lang/native-country-names) 1.8.0,
MIT, which supplies the API and all of the data. Its licence notice is in [NOTICE](NOTICE).

Packagist marks that package as abandoned in favour of
[`laravel-lang/country-names`](https://github.com/Laravel-Lang/country-names), which has other data
and another API. This port follows 1.8.0, its last release.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.

# Migrating from PHP

This page lists each laravel-lang/native-country-names call and its Rust equivalent, for code moving from PHP, and every place where the port differs.

## Calls

The third column is for a Laravel for Rust application. There the helpers of
`laravel_rust_country_names` resolve the service of the application, and the default display locale
comes from its configuration.

| PHP | Rust, the core crate | Rust, in a Laravel for Rust application |
| --- | --- | --- |
| `CountryNames::get()` | `get(None, SortBy::None)` | `laravel_rust_country_names::get(None, SortBy::None).await?` |
| `CountryNames::get('fr')` | `get(Some("fr"), SortBy::None)` | `laravel_rust_country_names::get(Some("fr"), SortBy::None).await?` |
| `CountryNames::get('fr', SortBy::Key)` | `get(Some("fr"), SortBy::Key)` | `laravel_rust_country_names::get(Some("fr"), SortBy::Key).await?` |
| `CountryNames::get(Locale::French)` | `get(Some(Locale::French.as_str()), SortBy::None)` | the same |
| `CountryNames::get('fr')->get('de')` | `country("de", Some("fr"))` | `laravel_rust_country_names::country("de", Some("fr")).await?` |
| `CountryNames::$default = 'fr'` | `get_or("fr", $locale, $sortBy)` | `COUNTRY_NAMES_DEFAULT_LOCALE=fr`, then `get()` |
| `$country->code`, `->native`, `->localized` | `country.code`, `country.native`, `country.localized` | the same |
| `$country->toArray()` | the three fields of `Country` | the same |
| `array_keys(CountryNames::get()->all())` | `locales()` | `locales()` in the core crate |
| `SortBy::None`, `SortBy::Key`, `SortBy::Value` | `SortBy::None`, `SortBy::Key`, `SortBy::Value` | the same |

The `Locale` enum is the one of `laravel-rust-locales`. PHP's collection is keyed by locale; in the
port each `Country` carries its locale in `country.locale`.

## Differences

Seven abilities of the PHP package have no counterpart, or another behaviour:

- **`SortBy::Value` sorts.** PHP sorts by a `name` key that the rows don't have and leaves the list
  in the order of the file. The port sorts by the name in the display locale, stably, by bytes.
  Code that relied on the file order can pass `SortBy::None`.
- **`SortBy` has no numbers.** PHP's enum is int-backed and has `cases()`, `from()` and `tryFrom()`.
  The Rust enum has the three variants in PHP's order; a `match` on the variant is `tryFrom()`.
- **A default without a list gives an empty list**, where PHP throws a `TypeError`.
- **No files.** `Path::resolve()`, `Path::exists()`, `Filesystem::load()` and `Filesystem::store()`
  work on the package's JSON files, and the names are compiled into the binary. A locale such as
  `'../data/en'` reads the English file in PHP and gives the default list here.
- **No `Arr` helpers.** `Arr::sortBy()`, `Arr::sort()` and `Arr::ksort()` sort any array; Rust
  slices sort themselves. `SortBy::Key` gives the order of `Arr::ksort()`.
- **No `toArray()`.** `CountryData` is `Arrayable`; `Country` is a struct with public fields.
- **No collection.** `get()` returns a keyed collection in PHP; the port returns a slice of
  `Country` values, each with its locale.

The "Differences from PHP" section of the [README](../README.md#differences-from-php) gives the
reasons, and [`parity.toml`](../parity.toml) names the tests.

## Before and after

A list of options for a picker, named in French by default:

```php
use LaravelLang\NativeCountryNames\CountryNames;
use LaravelLang\NativeCountryNames\Enums\SortBy;

$default = CountryNames::$default;
CountryNames::$default = 'fr';
$options = CountryNames::get(null, SortBy::Key)->map(fn ($country) => $country->localized)->all();
CountryNames::$default = $default;
```

```rust
use laravel_rust_country_names_core::{SortBy, get_or};

let options: Vec<&str> = get_or("fr", None, SortBy::Key)
    .iter()
    .map(|country| country.localized)
    .collect();

assert_eq!(options[0], "Afrique Du Sud");
```

## Traps

- Locale codes are case-sensitive in both languages: `fr` has a list, `FR` gives the default.
- `''` and `'0'` are empty in PHP and in the port: both give the list of the default display locale.
- A path in the locale, such as `'../data/en'`, is another data file in PHP and an unknown locale
  in the port.
- `CountryNames::get('fr', SortBy::Value)` keeps the order of the file in PHP. Don't rely on it.

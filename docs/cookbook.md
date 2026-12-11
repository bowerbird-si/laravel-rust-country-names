# Cookbook

Recipes for the lists an application builds from the country names: a picker, a sorted list, one country and a default of its own.

The snippets use the core crate. In a Laravel for Rust application, the helpers of
`laravel_rust_country_names` give the same lists with the default display locale of the
configuration.

## A language picker named in the request's locale

Goal: a list of every locale with its country, named as the request's locale writes it and sorted by
locale. The value of each option is the locale.

```rust
use laravel_rust_country_names_core::{SortBy, get};

let options: Vec<(&str, &str)> = get(Some("fr"), SortBy::Key)
    .iter()
    .map(|country| (country.locale, country.localized))
    .collect();

assert_eq!(options.len(), 129);
assert_eq!(options[0], ("af", "Afrique Du Sud"));
assert_eq!(options.iter().find(|option| option.0 == "de"), Some(&("de", "Allemagne")));
```

The list is a static slice: iterating it allocates nothing until you collect.

## A list sorted by name

Goal: countries in the order of their names, for a display where the name comes first.

```rust
use laravel_rust_country_names_core::{SortBy, get};

let by_name: Vec<&str> = get(Some("en"), SortBy::Value).iter().map(|country| country.localized).collect();

assert_eq!(by_name[0], "Afghanistan");
assert!(by_name.windows(2).all(|pair| pair[0] <= pair[1]));
```

Names compare by their bytes, as PHP's sorts compare strings: accented names come after `Z`.
Countries with the same name keep the order of the data file, by locale.

## One country, with its native name

Goal: the country of one locale, with its name in its own language and in the locale of the request.

```rust
use laravel_rust_country_names_core::country;

let japan = country("ja", Some("fr"));
assert_eq!(japan.map(|country| (country.code, country.native, country.localized)), Some(("JP", "日本", "Japon")));

// A locale that isn't one of the 129 has no country.
assert_eq!(country("ja-JP", Some("fr")), None);
```

## Native names only

Goal: each country in its own language, whatever the request's locale.

```rust
use laravel_rust_country_names_core::{DEFAULT, SortBy, get};

let native = get(Some(DEFAULT), SortBy::None);
assert!(native.iter().all(|country| country.native == country.localized));

// The default display locale: what an empty or unknown locale gives.
assert_eq!(get(None, SortBy::None), native);
assert_eq!(get(Some("qwerty"), SortBy::None), native);
```

## Another default display locale

Goal: an application whose users read French. An empty or unknown display locale gives the French
list instead of the native names, without touching a global.

```rust
use laravel_rust_country_names_core::{SortBy, get, get_or};

let french = get_or("fr", None, SortBy::None);
assert_eq!(french[0].localized, "Afrique Du Sud");
assert_eq!(get_or("fr", Some("qwerty"), SortBy::None), french);

// A display locale with a list still gives its own.
assert_eq!(get_or("fr", Some("de"), SortBy::None), get(Some("de"), SortBy::None));
```

In a Laravel for Rust application, set `COUNTRY_NAMES_DEFAULT_LOCALE` to `fr` and call `get()`; see
[Getting started](getting-started.md#configuration).

## Troubleshooting

### The names are in each country's own language, not in mine

Cause: the display locale is empty, `"0"`, or not one of the 129 canonical codes. The lookup is
case-sensitive, so `FR` and `fr_FR` have no list. Fix: pass the canonical code, `fr`. An unknown
code gives the native names, as PHP does.

### `SortBy::Value` gives another order than PHP

PHP's `SortBy::Value` leaves the list in the order of the file: it sorts by a `name` key that the
rows don't have. The port sorts by the name in the display locale. The "Differences from PHP"
section of the [README](../README.md#differences-from-php) says more.

### A locale has no country

`country()` returns `None` for anything that isn't one of the 129 locales. Compare the code with
`locales()` to see which ones have one.

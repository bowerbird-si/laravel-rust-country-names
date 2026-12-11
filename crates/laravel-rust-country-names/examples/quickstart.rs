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
    println!(
        "First in English: {} ({})",
        english[0].localized, english[0].locale
    );
    let first = locales()[0];
    let own = country(first, None)
        .map(|country| country.native)
        .unwrap_or_default();
    println!("The first locale, {first}, calls its country {own}");
}

//! The core against the fixtures that PHP generated: every list in every order, the edge cases,
//! and the places where the port differs on purpose.
//!
//! Every comparison names its case, so a failure points at the call PHP made.

use flate2::read::GzDecoder;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use laravel_rust_country_names_core::{
    Country, DEFAULT, SortBy, country, country_or, get, get_or, locales, provenance,
};
use serde_json::{Value, json};

const SORTS: [(&str, SortBy); 3] = [
    ("none", SortBy::None),
    ("key", SortBy::Key),
    ("value", SortBy::Value),
];

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures")
        .join(name)
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixture(name))
        .unwrap_or_else(|error| panic!("{}: {error}", fixture(name).display()))
}

/// The cases of a fixture, each with its id and its value. A `.jsonl` file holds one case per
/// line; a `.json` file holds them under `cases`. Panics with the file's name when it doesn't parse.
fn cases_of(name: &str, jsonl: bool) -> Vec<(String, Value)> {
    let text = read(name);
    let rows: Vec<Value> = if jsonl {
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{name}: {error}")))
            .collect()
    } else {
        let document: Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
        document["cases"]
            .as_array()
            .cloned()
            .unwrap_or_else(|| panic!("{name} has no cases"))
    };
    rows.into_iter()
        .map(|row| {
            let id = row["id"]
                .as_str()
                .unwrap_or_else(|| panic!("{name}: a case has no id"))
                .to_owned();
            (id, row["value"].clone())
        })
        .collect()
}

/// The cases of `countries.jsonl`: every data file in every sort order.
static SWEEP: LazyLock<Vec<(String, Value)>> = LazyLock::new(|| cases_of("countries.jsonl", true));

/// The cases of `countries.json`: the edge cases and the helpers.
static CASES: LazyLock<Vec<(String, Value)>> = LazyLock::new(|| cases_of("countries.json", false));

fn find(cases: &[(String, Value)], id: &str) -> Value {
    cases
        .iter()
        .find(|(case, _)| case == id)
        .map(|(_, value)| value.clone())
        .unwrap_or_else(|| panic!("no case {id}"))
}

/// The value of a case of `countries.json`.
fn case(id: &str) -> Value {
    find(&CASES, id)
}

/// The value of a case of `countries.jsonl`.
fn sweep(id: &str) -> Value {
    find(&SWEEP, id)
}

/// A list as the fixtures hold one: `[locale, [code, native, localized]]` rows, in their order.
fn as_value(list: &[Country]) -> Value {
    json!(
        list.iter()
            .map(|country| json!([country.locale, [country.code, country.native, country.localized]]))
            .collect::<Vec<_>>()
    )
}

/// A `CountryData` as the fixtures hold one, or null.
fn as_country(country: Option<Country>) -> Value {
    country
        .map(
            |country| json!({"code": country.code, "native": country.native, "localized": country.localized}),
        )
        .unwrap_or(Value::Null)
}

/// The value of an input id of the oracle. PHP reads a backed enum by its value.
fn input(id: &str) -> Option<&'static str> {
    match id {
        "null" => None,
        "empty" => Some(""),
        "zero" => Some("0"),
        "en" => Some("en"),
        "upper" => Some("FR"),
        "native" => Some("_native"),
        "unknown" => Some("qwerty"),
        "enum-fr" | "enum-other" => Some("fr"),
        "enum-nowhere" => Some("zz"),
        "enum-zero" => Some("0"),
        "enum-one" => Some("1"),
        other => panic!("no input {other}"),
    }
}

/// The display locale of a sweep id: `countries:<display locale>:<sort>`.
fn display_of(id: &str) -> &str {
    match id.trim_start_matches("countries:").rsplit_once(':') {
        Some((display, _)) => display,
        None => panic!("{id} doesn't end in its sort"),
    }
}

/// Compare a list with the value of a case of `countries.json`, naming the case when they differ.
fn assert_case(list: &[Country], id: &str) {
    assert_eq!(as_value(list), case(id), "{id}");
}

/// Compare one country with the value of a case of `countries.json`, naming the case when they differ.
fn assert_country(country: Option<Country>, id: &str) {
    assert_eq!(as_country(country), case(id), "{id}");
}

#[test]
fn lists_match_php_in_every_file_and_order() {
    // `countries:<display locale>:<none | key>`: 130 files, each in the order of the file and
    // sorted by locale.
    let mut compared = 0;
    for (id, expected) in SWEEP.iter() {
        if id.ends_with(":value") {
            continue;
        }
        let sort = if id.ends_with(":key") {
            SortBy::Key
        } else {
            SortBy::None
        };
        assert_eq!(as_value(get(Some(display_of(id)), sort)), *expected, "{id}");
        compared += 1;
    }
    assert_eq!(compared, 2 * 130);
}

#[test]
fn value_sort_sorts_by_the_localized_name() {
    // `countries:<display locale>:value`. PHP asks `sortBy('name')` for rows that have no `name`,
    // so its list keeps the order of the file; the port sorts by the localized name, stably.
    let mut compared = 0;
    for (id, php) in SWEEP.iter() {
        if !id.ends_with(":value") {
            continue;
        }
        let display = display_of(id);
        let file_order = format!("countries:{display}:none");
        assert_eq!(
            *php,
            sweep(&file_order),
            "{id}: PHP's value order is the order of the file"
        );

        let sorted = get(Some(display), SortBy::Value);
        let file = get(Some(display), SortBy::None);
        let mut locales_sorted = sorted.iter().map(|country| country.locale).collect::<Vec<_>>();
        let mut locales_file = file.iter().map(|country| country.locale).collect::<Vec<_>>();
        locales_sorted.sort_unstable();
        locales_file.sort_unstable();
        assert_eq!(locales_sorted, locales_file, "{id}: the same countries");
        assert!(
            sorted
                .windows(2)
                .all(|pair| pair[0].localized.as_bytes() <= pair[1].localized.as_bytes()),
            "{id}: by the localized name, by bytes"
        );
        for pair in sorted
            .windows(2)
            .filter(|pair| pair[0].localized == pair[1].localized)
        {
            let position = |locale: &str| file.iter().position(|country| country.locale == locale);
            assert!(
                position(pair[0].locale) < position(pair[1].locale),
                "{id}: {} comes before {} in the file",
                pair[0].locale,
                pair[1].locale
            );
        }
        compared += 1;
    }
    assert_eq!(compared, 130);
}

#[test]
fn edge_cases_match_php() {
    // `countries:get:<input>:<none | key>`.
    let inputs = [
        "null",
        "empty",
        "zero",
        "en",
        "upper",
        "native",
        "unknown",
        "enum-fr",
        "enum-other",
        "enum-nowhere",
        "enum-zero",
        "enum-one",
    ];
    for id in inputs {
        for (sort, sort_by) in SORTS.iter().filter(|(_, sort)| *sort != SortBy::Value) {
            let case_id = format!("countries:get:{id}:{sort}");
            assert_eq!(as_value(get(input(id), *sort_by)), case(&case_id), "{case_id}");
        }
    }

    assert_eq!(case("countries:get:count"), json!(129));
    assert_eq!(get(None, SortBy::None).len(), 129);
    assert_eq!(case("countries:get:default-is-not-english"), json!(false));
    assert_ne!(
        as_value(get(None, SortBy::None)),
        as_value(get(Some("en"), SortBy::None))
    );
    assert_eq!(
        case("countries:get:class"),
        json!("Illuminate\\Support\\Collection")
    );
    assert_eq!(
        case("countries:get:item-class"),
        json!("LaravelLang\\NativeCountryNames\\Data\\CountryData")
    );
}

#[test]
fn a_path_like_locale_gives_the_default_list() {
    // PHP joins the locale into the path of a data file, so `../data/en` reads the English file.
    for (id, file) in [("path", "en"), ("path-native", "_native"), ("path-root", "fr")] {
        let expected = sweep(&format!("countries:{file}:none"));
        assert_eq!(
            case(&format!("countries:get:{id}:none")),
            expected,
            "countries:get:{id}:none"
        );
    }
    assert_eq!(case("countries:get:path-is-english"), json!(true));
    assert_eq!(case("countries:get:path-root-is-french"), json!(true));

    for locale in ["../data/en", "_native/../fr", "/../data/fr"] {
        for sort in [SortBy::None, SortBy::Key, SortBy::Value] {
            assert_eq!(
                get(Some(locale), sort),
                get(None, sort),
                "countries:get:path:{locale}:{sort:?}"
            );
        }
    }
    assert_eq!(
        country("de", Some("../data/en")).map(|country| country.localized),
        Some("Deutschland")
    );
}

#[test]
fn a_changed_default_matches_php() {
    // `countries:default-fr:*`: `CountryNames::$default` set to `fr` before the call.
    assert_case(get_or("fr", None, SortBy::None), "countries:default-fr:null");
    assert_case(
        get_or("fr", Some("qwerty"), SortBy::None),
        "countries:default-fr:unknown",
    );
    assert_case(get_or("fr", Some(""), SortBy::None), "countries:default-fr:empty");
    assert_case(
        get_or("fr", Some("_native"), SortBy::None),
        "countries:default-fr:native",
    );
    assert_case(get_or("fr", None, SortBy::Key), "countries:default-fr:null-key");
    assert_eq!(DEFAULT, "_native");
    assert_eq!(
        get_or("fr", Some("de"), SortBy::None),
        get(Some("de"), SortBy::None)
    );
}

#[test]
fn a_default_without_a_list_gives_an_empty_list() {
    // `countries:default-missing:*`. PHP passes `false` where `load()` expects a path: a TypeError.
    for id in [
        "countries:default-missing:null",
        "countries:default-missing:unknown",
    ] {
        let php = case(id);
        assert_eq!(php["ok"], json!(false), "{id}");
        assert_eq!(php["error"], json!("TypeError"), "{id}");
        assert!(
            php["message"]
                .as_str()
                .is_some_and(|message| message.ends_with("on line 45")),
            "{id}"
        );
    }
    assert!(get_or("nowhere", None, SortBy::None).is_empty());
    assert!(get_or("nowhere", Some("qwerty"), SortBy::None).is_empty());
    assert_eq!(country_or("nowhere", "de", None), None);

    assert_eq!(
        case("countries:default-missing:en"),
        json!({"ok": true, "value": 129})
    );
    assert_eq!(get_or("nowhere", Some("en"), SortBy::None).len(), 129);
    assert_eq!(
        country_or("nowhere", "de", Some("fr")).map(|country| country.localized),
        Some("Allemagne")
    );
}

#[test]
fn one_country_matches_php() {
    // `countries:lookup:<display>:<sort>:<locale>`: `get($display, $sortBy)->get($locale)` in PHP.
    for sort in ["none", "key", "value"] {
        for locale in ["de", "de_CH"] {
            let id = format!("countries:lookup:fr:{sort}:{locale}");
            assert_eq!(as_country(country(locale, Some("fr"))), case(&id), "{id}");
        }
    }
    assert_eq!(
        country("zz", Some("fr")),
        None,
        "countries:lookup:fr:none:unknown"
    );
    assert_eq!(country("DE", Some("fr")), None, "countries:lookup:fr:none:upper");
    assert_country(country("de", None), "countries:lookup:default:none:de");
    assert_country(country("en", None), "countries:lookup:default:none:en");
    assert_eq!(
        country_or("fr", "de", Some("qwerty")).map(|country| country.localized),
        Some("Allemagne")
    );
}

#[test]
fn country_rows_match_php() {
    // `countries:data:*`: `CountryData` and its three values.
    let built = Country {
        locale: "fr",
        code: "FR",
        native: "France",
        localized: "Frankreich",
    };
    // A `CountryData` built by hand holds its three values, as PHP's `toArray()` and properties do.
    let values = json!([built.code, built.native, built.localized]);
    let expected = json!(["FR", "France", "Frankreich"]);
    assert_eq!(values, expected, "countries:data:to-array");
    assert_eq!(
        case("countries:data:to-array"),
        case("countries:data:properties"),
        "countries:data:properties"
    );
    assert_eq!(
        case("countries:data:to-array"),
        json!({"code": "FR", "native": "France", "localized": "Frankreich"}),
        "countries:data:to-array"
    );
    assert_eq!(
        case("countries:data:json"),
        json!("{\"code\":\"FR\",\"native\":\"France\",\"localized\":\"Frankreich\"}"),
        "countries:data:json"
    );

    let germany = country("de", Some("fr"));
    assert_eq!(
        as_country(germany),
        case("countries:data:collection"),
        "countries:data:collection"
    );
    assert_eq!(
        case("countries:data:collection"),
        case("countries:lookup:fr:none:de")
    );
    let first = get(Some("fr"), SortBy::Key).first().copied();
    assert_eq!(
        as_country(first),
        case("countries:data:first"),
        "countries:data:first"
    );
    assert_eq!(
        case("countries:get:json-object"),
        json!(true),
        "countries:get:json-object"
    );
    assert_eq!(
        case("countries:get:item-interfaces"),
        json!({"Illuminate\\Contracts\\Support\\Arrayable": "Illuminate\\Contracts\\Support\\Arrayable"}),
        "countries:get:item-interfaces"
    );
}

#[test]
fn sort_by_matches_php() {
    // `countries:sort-by-cases` and `countries:sort-by-default`.
    let cases = case("countries:sort-by-cases");
    let of_php: Vec<String> = cases
        .as_array()
        .unwrap_or_else(|| panic!("countries:sort-by-cases holds a list"))
        .iter()
        .map(|row| row[0].as_str().unwrap_or_default().to_owned())
        .collect();
    let ours: Vec<String> = [SortBy::None, SortBy::Key, SortBy::Value]
        .iter()
        .map(|sort| format!("{sort:?}"))
        .collect();
    assert_eq!(ours, of_php, "countries:sort-by-cases");
    assert_eq!(
        case("countries:sort-by-default"),
        json!(0),
        "countries:sort-by-default"
    );
    assert_eq!(SortBy::default(), SortBy::None, "countries:sort-by-default");
    // The numbers have no counterpart (`names.sort-by-enum.backing`): the fixture keeps them.
    assert_eq!(
        cases,
        json!([["None", 0], ["Key", 1], ["Value", 2]]),
        "countries:sort-by-cases"
    );
}

#[test]
fn the_locales_are_the_cases_of_the_locale_list() {
    // `countries:enum-values`: the `Locale` enum of laravel-lang/locale-list names every data file.
    let mut of_php = case("countries:enum-values")
        .as_array()
        .expect("a list of locale codes")
        .iter()
        .map(|value| value.as_str().expect("a locale code").to_owned())
        .collect::<Vec<_>>();
    of_php.sort_unstable();
    let mut ours = locales().to_vec();
    ours.sort_unstable();
    assert_eq!(ours, of_php);
    assert_eq!(case("countries:enum-without-file"), json!([]));
    assert_eq!(case("countries:file-without-enum"), json!([]));
    assert_eq!(case("countries:enum-fr"), json!("fr"));
    assert!(locales().contains(&"fr"));
    assert_eq!(locales().len(), 129);
}

#[test]
fn the_helpers_differ_from_php() {
    // PHP's helpers work on files and on arrays of any shape; the port has none of them. These
    // cases record what PHP does.
    assert_eq!(
        case("countries:arr-sort-named-by-value"),
        case("countries:arr-sort")
    );
    assert_eq!(
        case("countries:arr-sort-rows-without-name"),
        json!([["b", {"code": "DE"}], ["a", {"code": "FR"}]])
    );
    assert_eq!(
        case("countries:arr-sort-keeps-equal-in-file-order"),
        json!(["c", "b", "a"])
    );
    assert_eq!(case("countries:arr-sort-bytes-not-letters"), json!(["z", "e"]));
    assert_eq!(
        case("countries:arr-sort-by-value"),
        json!([["b", "2"], ["a", "10"], ["c", "x"]])
    );

    assert_eq!(
        case("countries:path-resolve-real"),
        json!("<package>/data/en.json")
    );
    assert_eq!(case("countries:path-exists:../data/en"), json!([true, true]));
    assert_eq!(case("countries:path-exists:unknown"), json!([false, false]));

    assert_eq!(case("countries:filesystem-load-missing"), json!([]));
    assert_eq!(case("countries:filesystem-store")["ok"], json!(false));
    assert_eq!(case("countries:filesystem-load-native"), json!(129));
}

#[test]
fn the_bundle_is_the_pinned_package() {
    let manifest: Value = serde_json::from_str(&read("manifest.json")).expect("manifest.json parses");
    let recorded: Value = serde_json::from_str(provenance::JSON).expect("PROVENANCE.json parses");
    assert_eq!(
        recorded["source"]["package"],
        json!("laravel-lang/native-country-names")
    );
    assert_eq!(
        recorded["source"]["version"],
        manifest["packages"]["laravel-lang/native-country-names"]
    );
    assert_eq!(recorded["source"]["commit"], manifest["upstream_commit"]);
    assert_eq!(recorded["source"]["license"], json!("MIT"));

    let mut text = String::new();
    GzDecoder::new(&include_bytes!("../data/country-names.json.gz")[..])
        .read_to_string(&mut text)
        .expect("the bundle decompresses");
    let bundle: BTreeMap<String, Vec<Vec<String>>> = serde_json::from_str(&text).expect("the bundle parses");
    assert_eq!(bundle.len(), 130);
    assert_eq!(bundle.values().map(Vec::len).sum::<usize>(), 130 * 129);
    assert_eq!(recorded["bundle"]["display_locales"], json!(130));
    assert_eq!(recorded["bundle"]["rows"], json!(130 * 129));
    for (display, rows) in &bundle {
        let expected = sweep(&format!("countries:{display}:none"));
        let locales = rows.iter().map(|row| row[0].as_str()).collect::<Vec<_>>();
        let of_php = expected
            .as_array()
            .expect("a list of rows")
            .iter()
            .map(|row| row[0].as_str().expect("a locale code"))
            .collect::<Vec<_>>();
        assert_eq!(locales, of_php, "countries:{display}:none");
    }
}

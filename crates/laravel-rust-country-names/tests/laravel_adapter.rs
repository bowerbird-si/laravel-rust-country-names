//! The adapter against the same fixtures as the core: the provider, the helpers and the configured
//! default display locale, in a Laravel for Rust application.
//!
//! Every comparison names its case, so a failure points at the call PHP made.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use laravel::config::Env;
use laravel::foundation::{Application, ApplicationBuilder};
use laravel_rust_country_names::core::{SortBy, country, get};
use laravel_rust_country_names::{Country, CountryNames, CountryNamesConfig, CountryNamesServiceProvider};
use serde_json::{Value, json};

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

fn as_country(country: Option<Country>) -> Value {
    country
        .map(
            |country| json!({"code": country.code, "native": country.native, "localized": country.localized}),
        )
        .unwrap_or(Value::Null)
}

/// Compare a list with the value of a case of `countries.json`, naming the case when they differ.
fn assert_case(list: &[Country], id: &str) {
    assert_eq!(as_value(list), case(id), "{id}");
}

/// An application with the provider. Its environment holds the default display locale when given.
fn app_with(
    default_locale: Option<&str>,
    configure: impl FnOnce(ApplicationBuilder) -> ApplicationBuilder,
) -> Application {
    let root = std::env::temp_dir().join(format!(
        "laravel-rust-country-names-adapter/{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).unwrap_or_else(|error| panic!("{}: {error}", root.display()));
    let mut env = vec![
        ("APP_BASE_PATH", root.to_string_lossy().to_string()),
        (
            "APP_KEY",
            "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=".to_owned(),
        ),
        ("APP_ENV", "testing".to_owned()),
    ];
    if let Some(locale) = default_locale {
        env.push(("COUNTRY_NAMES_DEFAULT_LOCALE", locale.to_owned()));
    }
    configure(
        Application::configure()
            .replace_env(Env::from_iter(env))
            .with_providers(|providers| {
                providers.add(CountryNamesServiceProvider::new());
            }),
    )
    .create()
}

fn app(default_locale: Option<&str>) -> Application {
    app_with(default_locale, |builder| builder)
}

#[tokio::test]
async fn provider_registers_the_service() {
    // Without a setting, the default display locale is PHP's: `_native`.
    let application = app(None);
    application
        .scope(async || {
            let names = laravel::resolve::<CountryNames>().await?;
            assert_eq!(names.default_locale(), "_native");
            assert_case(names.get(None, SortBy::None), "countries:get:null:none");
            assert_eq!(
                as_country(names.country("de", None)),
                case("countries:lookup:default:none:de"),
                "countries:lookup:default:none:de"
            );

            let names = laravel_rust_country_names::country_names().await?;
            assert_eq!(names.default_locale(), "_native");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn helpers_match_the_fixtures() {
    // Through the helpers, with the default display locale.
    let application = app(None);
    application
        .scope(async || {
            for (sort, sort_by) in [("none", SortBy::None), ("key", SortBy::Key)] {
                let id = format!("countries:get:null:{sort}");
                assert_eq!(
                    as_value(laravel_rust_country_names::get(None, sort_by).await?),
                    case(&id),
                    "{id}"
                );
                let id = format!("countries:get:unknown:{sort}");
                assert_eq!(
                    as_value(laravel_rust_country_names::get(Some("qwerty"), sort_by).await?),
                    case(&id),
                    "{id}"
                );
                let id = format!("countries:fr:{sort}");
                assert_eq!(
                    as_value(laravel_rust_country_names::get(Some("fr"), sort_by).await?),
                    sweep(&id),
                    "{id}"
                );
            }
            for sort in ["none", "key", "value"] {
                for locale in ["de", "de_CH"] {
                    let id = format!("countries:lookup:fr:{sort}:{locale}");
                    assert_eq!(
                        as_country(laravel_rust_country_names::country(locale, Some("fr")).await?),
                        case(&id),
                        "{id}"
                    );
                }
            }
            assert_eq!(
                laravel_rust_country_names::country("de", None).await?,
                country("de", None),
                "countries:lookup:default:none:de"
            );
            assert_eq!(
                laravel_rust_country_names::country("zz", None).await?,
                None,
                "countries:lookup:fr:none:unknown"
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn the_default_locale_comes_from_the_environment() {
    // `countries:default-fr:*`: `CountryNames::$default` set to `fr` before the call.
    let application = app(Some("fr"));
    application
        .scope(async || {
            let names = laravel::resolve::<CountryNames>().await?;
            assert_eq!(names.default_locale(), "fr");
            assert_case(names.get(None, SortBy::None), "countries:default-fr:null");
            assert_case(
                names.get(Some("qwerty"), SortBy::None),
                "countries:default-fr:unknown",
            );
            assert_case(names.get(Some(""), SortBy::None), "countries:default-fr:empty");
            assert_case(
                names.get(Some("_native"), SortBy::None),
                "countries:default-fr:native",
            );
            assert_case(names.get(None, SortBy::Key), "countries:default-fr:null-key");

            let list = laravel_rust_country_names::get(None, SortBy::None).await?;
            assert_eq!(
                as_value(list),
                case("countries:default-fr:null"),
                "countries:default-fr:null"
            );
            let germany = laravel_rust_country_names::country("de", None).await?;
            assert_eq!(
                as_country(germany),
                case("countries:lookup:fr:none:de"),
                "countries:lookup:fr:none:de"
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn the_default_locale_can_be_set_in_code() {
    let application = app_with(None, |builder| {
        builder.with_config(|config, _| {
            config.section_mut::<CountryNamesConfig>().default_locale = "de".to_owned();
        })
    });
    application
        .scope(async || {
            let names = laravel::resolve::<CountryNames>().await?;
            assert_eq!(names.default_locale(), "de");
            assert_eq!(names.get(None, SortBy::None), get(Some("de"), SortBy::None));
            assert_eq!(names.get(Some("fr"), SortBy::None), get(Some("fr"), SortBy::None));
            assert_eq!(
                names.country("fr", None).map(|country| country.localized),
                Some("Frankreich")
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

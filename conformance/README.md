# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case through
laravel-lang/native-country-names and writes the results to `fixtures/`. The tests compare the
package's output with those fixtures and name the case's id when one differs.

```text
conformance/
├── php/            the Composer project: laravel-lang/native-country-names 1.8.0 and
│                   laravel-lang/locale-list 20.2.0 (its `Locale` enum is one kind of input),
│                   pinned by composer.lock
│   └── generate.php  writes every fixture; the cases are the calls it makes
├── fixtures/       PHP's output, generated and committed, never edited by hand
└── generate.sh     the regeneration command named in parity.toml
```

## The fixtures

Every case is an object with an `"id"`. A `.jsonl` file holds one case per line, for the sweep over
the 130 data files; a `.json` file holds one pretty-printed document whose `cases` are the rows of
one section. A case that may fail is an outcome: `ok` and `value`, or `ok: false` with the class
and message of PHP's exception. An absolute path of the install is written as `<package>` or `<repo>`.

| File | What PHP did |
| --- | --- |
| `inventory.json` | Every public method and public property the package declares. No cases. |
| `manifest.json` | Where the fixtures came from: PHP, the packages, the upstream commit. No cases. |
| `countries.jsonl` | `CountryNames::get()` for every data file, in each of the three sort orders, with the keys of the collection. |
| `countries.json` | `get()` with no locale, an empty, a `"0"`, an unknown, an upper-case and a path-like locale, and with backed enums; a changed default, and one without a data file; one country out of the collection; `CountryData`; `SortBy`; `Path`; `Filesystem`; `Arr`. |

**A case is one object with an `"id"`, in any fixture file but `inventory.json` and
`manifest.json`.** `parity.toml` gives that number as `[fixtures] count`, and `manifest.json`
repeats it as `cases`.

A case id names its parts separated by colons: `countries:<display locale>:<sort>` in the sweep,
`countries:get:<input>:<sort>` and `countries:<helper>:<what>` in the other file.

## Regenerate

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Without Docker, `scripts/kit parity regenerate --local` runs the PHP on this machine; commit what
the pinned image produced, as CI's `kit parity check` compares against that.

Never edit a fixture by hand. The php-parity skill describes diffs and differences from PHP.

## Rebuild the data

The core crate embeds the names. After a re-pin, rebuild the bundle from the package Composer
installed, then commit it with the fixtures:

```sh
conformance/generate.sh     # installs the pinned packages into conformance/php/vendor/
scripts/embed-data          # rewrites crates/laravel-rust-country-names-core/data/
```

## Share the fixtures

The Go port of the same package follows this set. It sets `[fixtures] source` in its `parity.toml`
to this repository at a commit, runs `scripts/kit parity sync`, keeps the ability ids of this
repository's `parity.toml`, and never edits its copy. Format changes go through this repository.

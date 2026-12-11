# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-11

### Added

- `laravel-rust-country-names-core`: `get`, the country of every Laravel-Lang locale as a display
  locale names it, in three sort orders; `country`, the country of one locale; `locales`. The data
  of `laravel-lang/native-country-names` 1.8.0, compiled into the binary.
- `laravel-rust-country-names`: `CountryNamesServiceProvider`, `CountryNamesConfig`,
  the `CountryNames` service and a helper for each call, for Laravel for Rust.

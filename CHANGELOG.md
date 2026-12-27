# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-country-names = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-country-names = "0.5"
```

If you use only `laravel-rust-country-names-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-country-names = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-country-names = "0.4"
```

If you use only `laravel-rust-country-names-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-country-names = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-country-names = "0.3"
```

If you use only `laravel-rust-country-names-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-11

Requires `laravel-rust` 0.3 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.3 (was 0.2).

### Migration from 0.1

Update the framework and package dependencies together.

```toml
# Before
[dependencies]
laravel-rust = "0.2"
laravel-rust-country-names = "0.1"
```

```toml
# After
[dependencies]
laravel-rust = "0.3"
laravel-rust-country-names = "0.2"
```

If you only depend on the standalone core crate, change its version from `0.1` to `0.2`.

## [0.1.0] - 2026-12-11

### Added

- `laravel-rust-country-names-core`: `get`, the country of every Laravel-Lang locale as a display
  locale names it, in three sort orders; `country`, the country of one locale; `locales`. The data
  of `laravel-lang/native-country-names` 1.8.0, compiled into the binary.
- `laravel-rust-country-names`: `CountryNamesServiceProvider`, `CountryNamesConfig`,
  the `CountryNames` service and a helper for each call, for Laravel for Rust.

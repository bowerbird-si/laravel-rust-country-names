# 0002: One bundle, compiled in, and a slice of values

Date: 2026-12-11.

## Context

PHP reads one JSON file per display locale and builds a `Collection` of `CountryData` objects on
every call. Its `Path`, `Arr` and `Filesystem` helpers exist for that: they resolve, sort and store
those files.

## Decision

`scripts/embed-data` packs the 130 files into one gzip bundle (101 KB) that the core crate embeds
and decompresses once, at first use. `get()` returns a static slice of `Country` values, each with
its locale; the sorted orders are built the first time they are asked for. The helpers have no
counterpart and their rows are `diverged`.

The Laravel for Rust adapter is thin because the package has no service: it holds the default
display locale in a configuration section, registers a service built from it, and gives a helper
for each call of the core.

## Consequences

No file is read at runtime. The first call decompresses the tables, and the first sorted lookup of
a display locale builds its order and keeps it; after that a list allocates nothing until it is
collected. A default display locale that has no data can't fail: it gives an empty list, where PHP
throws a `TypeError`.

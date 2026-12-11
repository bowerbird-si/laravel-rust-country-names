//! Rust port of laravel-lang/native-country-names: the country of every Laravel-Lang locale, named in its own language and in every other locale, for Laravel for Rust and for programs without a framework.
//!
//! Upstream: <https://github.com/Laravel-Lang/native-country-names>
//!
//! ```
//! assert_eq!(laravel_rust_country_names::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_country_names::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

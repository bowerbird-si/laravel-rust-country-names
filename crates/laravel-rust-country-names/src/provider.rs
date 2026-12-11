//! The service provider.

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::CountryNamesConfig;
use crate::service::CountryNames;

/// Registers the `CountryNamesConfig` section and the [`CountryNames`] service.
///
/// Add it to the application's providers:
///
/// ```
/// use laravel::Application;
/// use laravel_rust_country_names::CountryNamesServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(CountryNamesServiceProvider::new());
/// });
/// ```
///
/// The service is built the first time something asks for it, from the final configuration.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct CountryNamesServiceProvider;

impl CountryNamesServiceProvider {
    /// The provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ServiceProvider for CountryNamesServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            let default_locale = app
                .config()
                .section::<CountryNamesConfig>()
                .default_locale
                .clone();
            Ok(CountryNames::new(default_locale))
        });
    }
}

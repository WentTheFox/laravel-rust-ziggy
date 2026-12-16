//! The integration with a Laravel for Rust application: the `ziggy:generate` command, the [`Ziggy`] config section and, with the
//! `minijinja` feature, the `ziggy_routes()` template function.
//!
//! ```no_run
//! # let builder = laravel::Application::configure();
//! builder
//!     .with_providers(|providers| {
//!         providers.add(laravel_rust_ziggy::laravel::ZiggyServiceProvider::new());
//!     })
//!     .with_config(|config, _| {
//!         let ziggy = config.section_mut::<laravel_rust_ziggy::laravel::Ziggy>();
//!         ziggy.except = vec!["laravel.*".into(), "internal.*".into()];
//!     });
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::config::{Config, Env};
use laravel::console::{Console, command};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::Routes;

/// What the application shares with its frontend, like `config/ziggy.php`. Change it in `with_config`.
#[derive(Debug, Clone)]
pub struct Ziggy {
    /// Share only the routes whose names match one of these patterns. Empty shares all of them.
    pub only: Vec<String>,
    /// Never share the routes whose names match one of these patterns.
    pub except: Vec<String>,
    /// Named sets of patterns, for `ziggy_routes("name")` to share a part of the routes.
    pub groups: BTreeMap<String, Vec<String>>,
    /// Where `ziggy:generate` writes the routes, relative to the application's base path.
    pub output: PathBuf,
    /// Where `ziggy:generate` writes the TypeScript declaration, relative to the application's base path.
    pub types: PathBuf,
}

impl Default for Ziggy {
    fn default() -> Self {
        Self {
            only: Vec::new(),
            except: Vec::new(),
            groups: BTreeMap::new(),
            output: "resources/js/ziggy/routes.json".into(),
            types: "resources/js/types/routes.d.ts".into(),
        }
    }
}

impl Ziggy {
    /// The routes of the application that `only` and `except` leave.
    pub fn routes(&self, app: &Application) -> Routes {
        Routes::from_table(app.routes())
            .only(&self.only)
            .except(&self.except)
    }
}

/// Registers the [`Ziggy`] config section, the `ziggy:generate` command and the template function.
#[derive(Debug, Clone, Default)]
pub struct ZiggyServiceProvider {
    #[cfg_attr(not(feature = "minijinja"), allow(dead_code))]
    embedded: Option<&'static str>,
}

impl ZiggyServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The generated routes, for `{{ ziggy_routes() }}` in templates. Embedding them keeps a deployed binary independent of
    /// the file: `.with_routes(include_str!("../resources/js/ziggy/routes.json"))`.
    #[cfg(feature = "minijinja")]
    #[must_use]
    pub fn with_routes(mut self, json: &'static str) -> Self {
        self.embedded = Some(json);
        self
    }
}

impl ServiceProvider for ZiggyServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(Ziggy::default());
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        #[cfg(feature = "minijinja")]
        if let Some(json) = self.embedded {
            template::register(app, json);
        }
    }
}

/// Write the application's named routes and their TypeScript declaration for the frontend.
#[command("ziggy:generate")]
pub async fn generate(
    /// Write nothing, and fail if the files are not up to date.
    #[arg(long)]
    check: bool,
    app: &Application,
    console: &mut Console,
) -> laravel::Result<u8> {
    let config = laravel::config();
    let ziggy = config.section::<Ziggy>();
    let routes = ziggy.routes(app);
    let files = [
        (&ziggy.output, serde_json::to_string_pretty(&routes)? + "\n"),
        (&ziggy.types, routes.declaration()),
    ];

    let mut stale = false;
    for (relative, contents) in files {
        let path = config.app.base_path.join(relative);
        let current = std::fs::read_to_string(&path).is_ok_and(|existing| existing == contents);

        if current {
            console.info(format!("{} is up to date.", relative.display()));
        } else if check {
            console.error(format!(
                "{} is out of date. Run `ziggy:generate`.",
                relative.display()
            ));
            stale = true;
        } else {
            write(&path, &contents)?;
            console.success(format!("Wrote {}.", relative.display()));
        }
    }

    Ok(u8::from(stale))
}

fn write(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::write(path, contents)
}

#[cfg(feature = "minijinja")]
mod template {
    use laravel::container::Registrar;
    use minijinja::value::{Kwargs, Value};
    use minijinja::{Error, ErrorKind};

    use super::Ziggy;
    use crate::Routes;

    pub(super) fn register(app: &mut Registrar, json: &'static str) {
        let routes: Routes = serde_json::from_str(json)
            .expect("the embedded routes are what `ziggy:generate` wrote");
        let routes = routes.with_url(app.config().app.url.clone());
        let groups = app.config().section::<Ziggy>().groups.clone();

        app.views().minijinja(move |environment| {
            let (routes, groups) = (routes.clone(), groups.clone());

            environment.add_function(
                "ziggy_routes",
                move |group: Option<String>, options: Kwargs| -> Result<Value, Error> {
                    let shared = match &group {
                        None => routes.clone(),
                        Some(name) => {
                            let patterns = groups.get(name).ok_or_else(|| {
                                Error::new(
                                    ErrorKind::InvalidOperation,
                                    format!("there is no Ziggy route group `{name}`"),
                                )
                            })?;

                            if patterns.is_empty() {
                                routes.clone().filter(|_| false)
                            } else {
                                routes.clone().only(patterns)
                            }
                        }
                    };
                    let nonce: Option<String> = options.get("nonce")?;
                    options.assert_all_used()?;

                    Ok(Value::from_safe_string(script(&shared, nonce.as_deref())))
                },
            );
        });
    }

    fn script(routes: &Routes, nonce: Option<&str>) -> String {
        // `<` is escaped so no value can close the script element
        let json = serde_json::to_string(routes)
            .unwrap_or_default()
            .replace('<', "\\u003c");
        let nonce = nonce.map_or_else(String::new, |nonce| {
            let nonce = nonce.replace('&', "&amp;").replace('"', "&quot;");

            format!(" nonce=\"{nonce}\"")
        });

        format!("<script{nonce}>window.Ziggy = {json};</script>")
    }
}

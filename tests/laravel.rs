#![cfg(feature = "laravel")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_rust_ziggy::laravel::{Ziggy, ZiggyServiceProvider};

mod handlers {
    pub mod users {
        pub async fn show() -> &'static str {
            "user"
        }
    }

    pub mod admin {
        pub async fn index() -> &'static str {
            "admin"
        }
    }
}

struct Output(PathBuf);

impl Output {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);

        Self(std::env::temp_dir().join(format!(
            "laravel-rust-ziggy-{}-{number}",
            std::process::id()
        )))
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap()
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn configure(output: &Output, except: &'static [&'static str]) -> ApplicationBuilder {
    let directory = output.0.clone();

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ZiggyServiceProvider::new());
        })
        .with_config(move |config, _| {
            let ziggy = config.section_mut::<Ziggy>();
            ziggy.only = vec!["*users.*".into(), "*admin.*".into()];
            ziggy.except = except.iter().map(|&pattern| pattern.to_owned()).collect();
            ziggy.output = directory.join("routes.json");
            ziggy.types = directory.join("routes.d.ts");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/users/{user}", handlers::users::show);
                route.get("/admin", handlers::admin::index);
            });
        })
}

#[tokio::test]
async fn the_command_writes_the_routes_and_their_declaration() {
    let output = Output::new();
    let app = configure(&output, &[]).create();

    app.command("ziggy:generate").await.assert_successful();

    let routes = output.read("routes.json");
    assert!(routes.contains("/users/{user}"), "{routes}");
    assert!(routes.contains("/admin"), "{routes}");
    assert!(output.read("routes.d.ts").contains("interface Register"));
}

#[tokio::test]
async fn excepted_routes_are_left_out() {
    let output = Output::new();
    let app = configure(&output, &["*admin.*"]).create();

    app.command("ziggy:generate").await.assert_successful();

    let routes = output.read("routes.json");
    assert!(routes.contains("/users/{user}"), "{routes}");
    assert!(!routes.contains("/admin"), "{routes}");
}

#[tokio::test]
async fn checking_fails_until_the_files_are_up_to_date_and_writes_nothing() {
    let output = Output::new();
    let app = configure(&output, &[]).create();

    app.command("ziggy:generate --check")
        .await
        .assert_exit_code(1);
    assert!(!output.0.exists());

    app.command("ziggy:generate").await.assert_successful();
    app.command("ziggy:generate --check")
        .await
        .assert_successful();

    std::fs::write(output.0.join("routes.json"), "{}").unwrap();
    app.command("ziggy:generate --check")
        .await
        .assert_exit_code(1);
    assert_eq!(output.read("routes.json"), "{}");
}

#[cfg(feature = "minijinja")]
mod templates {
    use super::*;

    const ROUTES: &str = r#"{"routes":{
        "users.show":{"uris":["/users/{user}"],"methods":["GET"]},
        "admin.index":{"uris":["/admin</script>"],"methods":["GET"]}
    }}"#;

    async fn render(view: &'static str) -> laravel::testing::TestResponse {
        Application::configure()
            .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
            .with_providers(|providers| {
                providers.add(ZiggyServiceProvider::new().with_routes(ROUTES));
            })
            .with_config(|config, _| {
                let ziggy = config.section_mut::<Ziggy>();
                ziggy.groups.insert("public".into(), vec!["users.*".into()]);
            })
            .with_routing(move |routing, _| {
                routing.web(move |route| {
                    route.get("/", move || async move {
                        laravel::view::view(view, laravel::view::data! {})
                    });
                });
            })
            .create()
            .get("/")
            .await
    }

    #[tokio::test]
    async fn the_routes_are_printed_as_a_script_that_cannot_be_closed_early() {
        let response = render("all").await;

        response
            .assert_ok()
            .assert_see_html("<script>window.Ziggy = {")
            .assert_see_html("/admin\\u003c/script>");
    }

    #[tokio::test]
    async fn a_group_shares_only_its_routes() {
        let response = render("group").await;

        response
            .assert_ok()
            .assert_see_html("users.show")
            .assert_dont_see_html("admin.index");
    }

    #[tokio::test]
    async fn the_script_can_carry_a_nonce() {
        let response = render("nonce").await;

        response
            .assert_ok()
            .assert_see_html("<script nonce=\"abc123\">");
    }
}

use laravel_rust_ziggy::{Route, Routes};

fn get(handler: &str, uri: &str) -> Route {
    Route::new(handler, uri, ["GET", "HEAD"])
}

#[test]
fn a_handlers_routes_share_one_name_and_keep_every_uri() {
    let routes = Routes::new([
        get("app::http::handlers::pages::legal", "/legal"),
        get("app::http::handlers::pages::legal", "/{language}/legal"),
        get("app::http::handlers::pages::legal", "/legal"),
    ]);

    let legal = routes.get("pages.legal").unwrap();
    assert_eq!(legal.uris, ["/legal", "/{language}/legal"]);
    assert_eq!(legal.methods, ["GET", "HEAD"]);
}

#[test]
fn routes_without_a_handler_are_left_out() {
    let routes = Routes::new([
        get("view about", "/about"),
        get("redirect 302 → /home", "/old"),
        get("app::http::handlers::home::show", "/home"),
    ]);

    assert_eq!(routes.routes.keys().collect::<Vec<_>>(), ["home.show"]);
}

#[test]
fn closures_have_no_stable_name_and_are_left_out() {
    let routes = Routes::new([
        get("app::routes::web::routes::{{closure}}", "/{fallback}"),
        get("app::http::handlers::home::show", "/"),
    ]);

    assert_eq!(routes.routes.keys().collect::<Vec<_>>(), ["home.show"]);
}

#[test]
fn the_url_loses_its_trailing_slash() {
    assert_eq!(
        Routes::default()
            .with_url("https://example.com/")
            .url
            .unwrap(),
        "https://example.com"
    );
}

#[test]
fn filtering_drops_routes_by_name() {
    let routes = Routes::new([
        get("app::http::handlers::status::show", "/status"),
        get("app::http::handlers::home::show", "/"),
    ])
    .filter(|name| name != "status.show");

    assert_eq!(routes.routes.keys().collect::<Vec<_>>(), ["home.show"]);
}

#[test]
fn it_serializes_to_what_the_frontend_reads() {
    let routes =
        Routes::new([get("app::http::handlers::home::show", "/")]).with_url("https://example.com");

    assert_eq!(
        serde_json::to_string(&routes).unwrap(),
        r#"{"url":"https://example.com","routes":{"home.show":{"uris":["/"],"methods":["GET","HEAD"]}}}"#
    );
}

#[test]
fn the_declaration_types_each_routes_parameters() {
    let declaration = Routes::new([
        get("app::http::handlers::users::show", "/users/{user}"),
        get("app::http::handlers::pages::legal", "/legal"),
        get("app::http::handlers::pages::legal", "/{language}/legal"),
        get("app::http::handlers::archive::index", "/archive/{year?}"),
    ])
    .declaration();

    assert!(
        declaration.contains("'users.show': { 'user': string | number };"),
        "{declaration}"
    );
    assert!(
        declaration
            .contains("'pages.legal': Record<never, never> | { 'language': string | number };"),
        "{declaration}"
    );
    assert!(
        declaration.contains("'archive.index': { 'year'?: string | number };"),
        "{declaration}"
    );
}

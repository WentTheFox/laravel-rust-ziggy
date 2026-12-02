use std::collections::{BTreeMap, BTreeSet};

/// The name a handler gets when it is unique: the path below `handlers`, with dots, such as `users.show` for
/// `app::http::handlers::users::show`. A handler outside a `handlers` module keeps its whole path.
fn short(handler: &str) -> String {
    let path = handler
        .split_once("::handlers::")
        .map_or(handler, |(_, below)| below);

    path.replace("::", ".")
}

/// A name for each handler. Two handlers that would share a short name keep their whole paths instead, so a route's name never
/// depends on which other routes exist for long.
pub(crate) fn of_handlers<'a>(handlers: impl Iterator<Item = &'a str>) -> BTreeMap<String, String> {
    let handlers: BTreeSet<&str> = handlers.collect();
    let mut owners: BTreeMap<String, usize> = BTreeMap::new();
    for handler in &handlers {
        *owners.entry(short(handler)).or_default() += 1;
    }

    handlers
        .into_iter()
        .map(|handler| {
            let short = short(handler);
            let name = if owners[&short] > 1 {
                handler.replace("::", ".")
            } else {
                short
            };

            (handler.to_owned(), name)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handlers_are_named_below_their_handlers_module() {
        let names =
            of_handlers(["app::http::handlers::users::show", "app::other::report"].into_iter());

        assert_eq!(names["app::http::handlers::users::show"], "users.show");
        assert_eq!(names["app::other::report"], "app.other.report");
    }

    #[test]
    fn clashing_short_names_keep_their_whole_path() {
        let names =
            of_handlers(["a::handlers::users::show", "b::handlers::users::show"].into_iter());

        assert_eq!(names["a::handlers::users::show"], "a.handlers.users.show");
        assert_eq!(names["b::handlers::users::show"], "b.handlers.users.show");
    }
}

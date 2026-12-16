/// Whether `name` matches `pattern`, in which `*` stands for any characters, dots included.
fn matches(pattern: &str, name: &str) -> bool {
    let Some((prefix, rest)) = pattern.split_once('*') else {
        return pattern == name;
    };
    let Some(name) = name.strip_prefix(prefix) else {
        return false;
    };

    name.char_indices()
        .map(|(index, _)| index)
        .chain([name.len()])
        .any(|index| matches(rest, &name[index..]))
}

pub(crate) fn matches_any<P: AsRef<str>>(patterns: &[P], name: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| matches(pattern.as_ref(), name))
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn patterns_match_whole_names() {
        assert!(matches("users.show", "users.show"));
        assert!(!matches("users.show", "users.show.more"));
        assert!(matches("users.*", "users.posts.show"));
        assert!(!matches("users.*", "admin.users.show"));
        assert!(matches("*.show", "users.show"));
        assert!(matches("*.users.*", "admin.users.show"));
        assert!(matches("*", "anything"));
        assert!(!matches("*.edit", "users.show"));
    }
}

//! `mod.rs` purity: only comments, attributes, `mod` declarations and `use` re-exports.

/// Returns the first offending statement of a `mod.rs` file, if any.
pub fn first_impure_statement(text: &str) -> Option<String> {
    let code = strip_comments(text);
    code.split(';')
        .map(strip_attributes)
        .map(|statement| statement.trim().to_owned())
        .filter(|statement| !statement.is_empty())
        .find(|statement| !is_declaration(statement))
}

fn is_declaration(statement: &str) -> bool {
    let without_visibility = statement
        .strip_prefix("pub(crate) ")
        .or_else(|| statement.strip_prefix("pub(super) "))
        .or_else(|| statement.strip_prefix("pub "))
        .unwrap_or(statement);
    without_visibility.starts_with("mod ") || without_visibility.starts_with("use ")
}

fn strip_comments(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(index) => &line[..index],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_attributes(statement: &str) -> &str {
    let mut rest = statement.trim_start();
    while rest.starts_with("#[") || rest.starts_with("#![") {
        match rest.find(']') {
            Some(end) => rest = rest[end + 1..].trim_start(),
            None => break,
        }
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::first_impure_statement;

    #[test]
    fn accepts_declarations() {
        let text = "//! Doc\n#[cfg(test)]\nmod tests;\npub mod a;\npub use a::{B,\n C};\n";
        assert_eq!(first_impure_statement(text), None);
    }

    #[test]
    fn rejects_logic() {
        assert!(first_impure_statement("pub mod a;\npub fn f() {}\n").is_some());
    }
}

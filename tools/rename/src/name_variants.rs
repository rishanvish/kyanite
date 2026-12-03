//! Spellings of an engine name.

/// The lowercase, Capitalized and UPPERCASE spellings of a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameVariants {
    /// `kyanite`-style spelling (crates, ids, folders).
    pub lower: String,
    /// `Kyanite`-style spelling (display name).
    pub title: String,
    /// `KYANITE`-style spelling (environment variables).
    pub upper: String,
}

impl NameVariants {
    /// Validates a name (ASCII lowercase letters and digits, starting with a letter, 3 to 32 chars).
    pub fn new(name: &str) -> Result<Self, String> {
        let valid = (3..=32).contains(&name.len())
            && name.starts_with(|first: char| first.is_ascii_lowercase())
            && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !valid {
            return Err(format!(
                "invalid engine name `{name}`: use 3-32 lowercase ASCII letters or digits, starting with a letter"
            ));
        }
        let mut title = name.to_owned();
        title[..1].make_ascii_uppercase();
        Ok(Self { lower: name.to_owned(), title, upper: name.to_ascii_uppercase() })
    }

    /// Replaces every spelling of `self` by the matching spelling of `to`.
    pub fn replace_in(&self, text: &str, to: &NameVariants) -> String {
        text.replace(&self.upper, &to.upper).replace(&self.title, &to.title).replace(&self.lower, &to.lower)
    }
}

#[cfg(test)]
mod tests {
    use super::NameVariants;

    #[test]
    fn variants() {
        let name = NameVariants::new("polyrune").unwrap();
        assert_eq!((name.title.as_str(), name.upper.as_str()), ("Polyrune", "POLYRUNE"));
    }

    #[test]
    fn rejects_bad_names() {
        assert!(NameVariants::new("Bad-Name").is_err());
        assert!(NameVariants::new("1abc").is_err());
    }

    #[test]
    fn replaces_all_spellings() {
        let from = NameVariants::new("kyanite").unwrap();
        let to = NameVariants::new("polyrune").unwrap();
        assert_eq!(
            from.replace_in("kyanite_core Kyanite KYANITE_LOG", &to),
            "polyrune_core Polyrune POLYRUNE_LOG"
        );
    }
}

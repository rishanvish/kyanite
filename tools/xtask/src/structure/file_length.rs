//! Line counting.

/// Number of lines of a source text.
pub fn line_count(text: &str) -> usize {
    text.lines().count()
}

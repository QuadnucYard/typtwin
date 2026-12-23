//! Literal forms that must remain inert across both languages.

/// Validate one line of literal code. TeX would collapse repeated spaces
/// and give active characters special meaning inside a command argument.
pub fn inline_code(text: &str) -> bool {
    !text.is_empty()
        && !text.contains("  ")
        && text
            .bytes()
            .all(|c| (b' '..=b'~').contains(&c) && !b"\\^~{}#$%&`".contains(&c))
}

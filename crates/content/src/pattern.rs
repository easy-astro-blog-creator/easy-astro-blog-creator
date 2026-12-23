//! easy-abc-content - Regular expressions
//! ======================================
//!
//! Keeps the boilerplate away from the patterns.

/// `regex!("[0-9]+")` is a `&Regex` that is compiled once.
macro_rules! regex {
    ($pattern:expr) => {{
        static PATTERN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new($pattern).expect("valid pattern"));
        &*PATTERN
    }};
}

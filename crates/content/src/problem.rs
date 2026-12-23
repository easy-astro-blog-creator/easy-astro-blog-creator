//! easy-abc-content - Problems
//! ===========================
//!
//! What an author has to fix, in words that need no technical knowledge.

use super::*;

/// Every problem that kept the site from loading. Never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems(Vec<Problem>);

impl Problems {
    /// Returns `None` when there is nothing to report.
    #[must_use]
    pub fn from_vec(problems: Vec<Problem>) -> Option<Self> {
        (!problems.is_empty()).then_some(Self(problems))
    }

    #[must_use]
    pub fn in_markdown(file: &str, err: MarkdownErr) -> Self {
        let MarkdownErr::Images(errors) = err else {
            return Problem::new(file, err).into();
        };
        debug_assert!(
            !errors.is_empty(),
            "an error about images names one of them"
        );
        let problems = errors.into_iter().map(|err| Problem::new(file, err));
        Self(problems.collect())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Problem> {
        self.0.iter()
    }

    /// Joins two results. When both failed, the problems of both are kept.
    pub fn both<A, B>(first: Result<A, Self>, second: Result<B, Self>) -> Result<(A, B), Self> {
        match (first, second) {
            (Ok(first), Ok(second)) => Ok((first, second)),
            (Err(problems), Ok(_)) | (Ok(_), Err(problems)) => Err(problems),
            (Err(mut problems), Err(more)) => {
                problems.0.extend(more.0);
                Err(problems)
            }
        }
    }

    /// Like collecting into a `Result`, but keeps the problems of every item.
    pub fn collect<T>(results: impl IntoIterator<Item = Result<T, Self>>) -> Result<Vec<T>, Self> {
        let mut items = Vec::new();
        let mut problems = Vec::new();
        for result in results {
            match result {
                Ok(item) => items.push(item),
                Err(more) => problems.extend(more.0),
            }
        }
        Self::from_vec(problems).map_or(Ok(items), Err)
    }
}

impl From<Problem> for Problems {
    fn from(problem: Problem) -> Self {
        Self(vec![problem])
    }
}

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(index, problem)| {
            let separator = if index == 0 { "" } else { "\n" };
            write!(f, "{separator}{problem}")
        })
    }
}

impl std::error::Error for Problems {}

/// Something the author has to fix in one of their files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Path relative to the blog's folder, with forward slashes.
    pub file: String,
    pub message: String,
}

impl Problem {
    pub fn new(file: impl Into<String>, message: impl fmt::Display) -> Self {
        Self {
            file: file.into(),
            message: message.to_string(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

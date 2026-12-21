use std::{error::Error, fmt::Display, iter};

/// Prints `message` as a warning to stderr, followed by `error` and its sources, indented.
pub(super) fn warn(message: impl Display, error: &dyn Error) {
    eprintln!("warning: {message}");

    for cause in iter::successors(Some(error), |&e| e.source()) {
        for line in cause.to_string().lines() {
            eprintln!("  {line}");
        }
    }
}

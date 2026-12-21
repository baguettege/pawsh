use std::{error::Error, fmt::Arguments, iter};
use owo_colors::OwoColorize as _;
use anstream::eprintln;

#[doc(hidden)]
pub(super) fn __warning(message: Arguments<'_>, error: Option<&dyn Error>) {
    eprintln!("{} {message}", "warning:".yellow());

    for cause in iter::successors(error, |&e| e.source()) {
        for line in cause.to_string().lines() {
            eprintln!("  {line}");
        }
    }
}

/// Prints a yellow `warning:` message to stderr.
macro_rules! warning {
    (error = $error:expr, $($arg:tt)+) => {
        {
            use $crate::commands::warning::__warning;
            use ::std::{format_args, option::Option::Some};

            __warning(format_args!($($arg)+), Some($error))
        }
    };
    ($($arg:tt)+) => {
        {
            use $crate::commands::warning::__warning;
            use ::std::{format_args, option::Option::None};

            __warning(format_args!($($arg)+), None)
        }
    };
}

pub(crate) use warning;

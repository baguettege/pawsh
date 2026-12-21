use std::path::Path;
use jiff::Timestamp;
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{InitError, RollingFileAppender, Rotation},
};
use tracing_subscriber::EnvFilter;

/// Starts logging to a new file in `dir`, named after the current time.
/// 
/// Logs `info` and above from `pawsh` and `warn` and above from everything else,
/// unless the `RUST_LOG` environment variable overrides it.
/// 
/// # Panics
/// 
/// Panics if a global tracing subscriber is already set.
pub(crate) fn init(dir: impl AsRef<Path>) -> Result<WorkerGuard, InitError> {
    let started = Timestamp::now().strftime("%Y%m%dT%H%M%S");

    let appender = RollingFileAppender::builder()
        .rotation(Rotation::NEVER)
        .filename_prefix(started.to_string())
        .filename_suffix("log")
        .build(dir)?;

    let (writer, guard) = tracing_appender::non_blocking(appender);
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,pawsh=info"));

    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_env_filter(env_filter)
        .init();

    Ok(guard)
}

//! Diagnostic logging setup; logs go to stderr to keep stdout clean.

use crate::cli::GlobalArgs;

use tracing_subscriber::EnvFilter;

/// Environment variable that overrides the `-v`/`-q` derived filter.
const FILTER_ENV: &str = "RUST_LOG";

/// Install the global tracing subscriber; a second call is a no-op.
pub fn init(globals: &GlobalArgs) {
    let filter = match EnvFilter::try_from_env(FILTER_ENV) {
        Ok(filter) => filter,
        Err(_) => EnvFilter::new(globals.log_level().to_string()),
    };

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(globals.color.should_colorize())
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(globals.verbose >= 2)
        .try_init();
}

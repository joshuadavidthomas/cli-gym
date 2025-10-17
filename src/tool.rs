mod ripgrep;

pub use ripgrep::Ripgrep;
pub use ripgrep::ensure_rg_on_path;

use anyhow::Result;
use std::path::Path;

pub trait Tool {
    fn name(&self) -> &'static str;
    /// Run the tool with a raw args line (no tool name expected).
    fn run(&self, cwd: &Path, args_line: &str) -> Result<RunResult>;
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub exit_code: i32,
    pub duration_ms: u128,
}

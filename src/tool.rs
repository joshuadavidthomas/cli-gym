mod ripgrep;

pub use ripgrep::Ripgrep;

use anyhow::Context;
use anyhow::Result;
use std::path::Path;

pub trait Tool {
    fn name(&self) -> &'static str;
    fn run(&self, cwd: &Path, args_line: &str) -> Result<RunResult>;

    fn ensure_on_path(&self) -> Result<String> {
        which::which(self.name())
            .with_context(|| format!("{} not found on PATH", self.name()))
            .map(|p| p.to_string_lossy().to_string())
    }
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub exit_code: i32,
    pub duration_ms: u128,
}

use super::{RunResult, Tool};
use anyhow::{Context, Result, anyhow};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::Instant,
};

pub struct Ripgrep;

impl Tool for Ripgrep {
    fn name(&self) -> &'static str {
        "rg"
    }

    fn run(&self, cwd: &Path, args_line: &str) -> Result<RunResult> {
        // User types just the args (e.g., `-n TODO src`)
        let args = shlex::split(args_line).ok_or_else(|| anyhow!("failed to parse args"))?;

        // Spawn ripgrep and inherit stdio so user sees matches live
        let start = Instant::now();
        let status = Command::new("rg")
            .args(&args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| "failed to spawn `rg` (is ripgrep installed?)")?;
        let dur = start.elapsed();

        Ok(RunResult {
            exit_code: status.code().unwrap_or(-1),
            duration_ms: dur.as_millis(),
        })
    }
}

/// Optional helper: verify rg is available and return its path or a friendly error.
pub fn ensure_rg_on_path() -> Result<String> {
    let p = which::which("rg").context("ripgrep (`rg`) not found on PATH")?;
    Ok(p.to_string_lossy().to_string())
}

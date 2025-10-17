use crate::tool::Tool;
use crate::tool::{Ripgrep, ensure_rg_on_path};
use anyhow::{Result, anyhow};
use rustyline::{DefaultEditor, error::ReadlineError};
use std::{
    env,
    path::{Path, PathBuf},
};

pub struct Repl {
    cwd: PathBuf,
    last_line: Option<String>,
    last_ms: Option<u128>,
    tool_name: &'static str, // "rg" today; replaceable later
}

impl Repl {
    pub fn new() -> Result<Self> {
        let cwd = env::current_dir()?;
        Ok(Self {
            cwd,
            last_line: None,
            last_ms: None,
            tool_name: "rg",
        })
    }

    fn prompt(&self) -> String {
        format!("{}> ", self.tool_name) // e.g., "rg> "
    }

    fn help_text() -> &'static str {
        r#":help               show this help
:pwd                print working directory
:cd <path>          change directory
:last               show last args
:time               show last run time
:quit / :q / :exit  leave the REPL

Everything else is passed as args to `rg`.
Example:
  -n TODO src
  -S "foo|bar" -g '*.rs' -n
"#
    }

    pub fn run(&mut self) -> Result<()> {
        // Ensure rg exists
        let where_rg = ensure_rg_on_path();
        if let Ok(path) = &where_rg {
            println!("using ripgrep at: {}", path);
        } else if let Err(e) = where_rg {
            eprintln!("{e:#}");
        }

        let mut rl = DefaultEditor::new()?;
        let hist_path = history_path();
        let _ = rl.load_history(&hist_path);

        let rg = Ripgrep; // concrete tool

        println!("ripgrep REPL. type :help for commands.");
        loop {
            match rl.readline(&self.prompt()) {
                Ok(line) => {
                    let input = line.trim();
                    if input.is_empty() {
                        continue;
                    }
                    rl.add_history_entry(input)?;

                    if input.starts_with(':') {
                        if let Err(e) = self.handle_cmd(input) {
                            eprintln!("err: {e:#}");
                        }
                        continue;
                    }

                    // run as rg args
                    match rg.run(&self.cwd, input) {
                        Ok(res) => {
                            self.last_line = Some(input.to_string());
                            self.last_ms = Some(res.duration_ms);
                            println!("⏱️  {} ms  (exit {})", res.duration_ms, res.exit_code);
                        }
                        Err(e) => eprintln!("run error: {e:#}"),
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    println!("(Ctrl-C)");
                }
                Err(ReadlineError::Eof) => {
                    println!("bye");
                    break;
                }
                Err(err) => {
                    eprintln!("readline error: {err}");
                    break;
                }
            }
        }

        let _ = rl.save_history(&hist_path);
        Ok(())
    }

    fn handle_cmd(&mut self, input: &str) -> Result<()> {
        let parts: Vec<&str> = input[1..].trim().split_whitespace().collect();
        let Some(cmd) = parts.first().cloned() else {
            return Ok(());
        };
        match cmd {
            "help" => println!("{}", Self::help_text()),
            "pwd" => println!("{}", self.cwd.display()),
            "cd" => {
                let Some(arg) = parts.get(1) else {
                    return Err(anyhow!("usage: :cd <path>"));
                };
                let p = Path::new(arg);
                let new = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    self.cwd.join(p)
                };
                if new.is_dir() {
                    self.cwd = new.canonicalize()?;
                    println!("cwd: {}", self.cwd.display());
                } else {
                    return Err(anyhow!("no such directory: {}", new.display()));
                }
            }
            "last" => {
                if let Some(s) = &self.last_line {
                    println!("{s}");
                } else {
                    println!("(none)");
                }
            }
            "time" => {
                if let Some(ms) = self.last_ms {
                    println!("{ms} ms");
                } else {
                    println!("(none)");
                }
            }
            "quit" | "q" | "exit" => std::process::exit(0),
            other => println!("unknown cmd :{other} (see :help)"),
        }
        Ok(())
    }
}

fn history_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rg_repl_history.txt")
}

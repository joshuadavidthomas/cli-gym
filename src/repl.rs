use std::env;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use owo_colors::OwoColorize;
use rustyline::Context;
use rustyline::Editor;
use rustyline::Helper;
use rustyline::completion::Completer;
use rustyline::completion::Pair;
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;

use crate::commands::Command;
use crate::tool::Tool;

pub struct Repl {
    pub(crate) cwd: PathBuf,
    pub(crate) last_line: Option<String>,
    pub(crate) last_ms: Option<u128>,
    tool: Box<dyn Tool>,
}

impl Repl {
    pub fn new(tool: Box<dyn Tool>) -> Result<Self> {
        let cwd = env::current_dir()?;
        Ok(Self {
            cwd,
            last_line: None,
            last_ms: None,
            tool,
        })
    }

    fn prompt(&self) -> String {
        format!("{}> ", self.tool.name().cyan())
    }

    pub fn run(&mut self) -> Result<()> {
        let tool_path = self.tool.ensure_on_path();
        if let Ok(path) = &tool_path {
            println!("using {} at: {}", self.tool.name(), path);
        } else if let Err(e) = tool_path {
            eprintln!("{e:#}");
        }

        let mut rl = Editor::<ReplHelper, DefaultHistory>::with_history(
            rustyline::Config::default(),
            DefaultHistory::new(),
        )?;
        rl.set_helper(Some(ReplHelper));
        let hist_path = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(format!("{}_repl_history.txt", self.tool.name()));
        let _ = rl.load_history(&hist_path);

        println!("{} REPL. type :help for commands.", self.tool.name());
        let mut last_ctrl_c: Option<Instant> = None;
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

                    match self.tool.run(&self.cwd, input) {
                        Ok(res) => {
                            self.last_line = Some(input.to_string());
                            self.last_ms = Some(res.duration_ms);
                            println!(
                                "⏱️  {} {}  (exit {})",
                                res.duration_ms.to_string().yellow(),
                                "ms".bright_black(),
                                res.exit_code
                            );
                        }
                        Err(e) => eprintln!("{}: {e:#}", "run error".red()),
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    if let Some(last_time) = last_ctrl_c
                        && last_time.elapsed().as_secs() < 1
                    {
                        println!("bye");
                        break;
                    }
                    println!("Ctrl-C again to exit");
                    last_ctrl_c = Some(Instant::now());
                }
                Err(ReadlineError::Eof) => {
                    println!("bye!");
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
        let cmd_input = &input[1..];
        let cmd = Command::parse(cmd_input)?;
        cmd.execute(self)
    }
}

struct ReplHelper;

impl Completer for ReplHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        if line.starts_with(':') {
            let input = &line[..pos];
            let matches: Vec<Pair> = Command::all_names()
                .iter()
                .map(|name| format!(":{name}"))
                .filter(|cmd| cmd.starts_with(input))
                .map(|cmd| Pair {
                    display: cmd.clone(),
                    replacement: cmd,
                })
                .collect();
            Ok((0, matches))
        } else {
            Ok((0, vec![]))
        }
    }
}

impl Hinter for ReplHelper {
    type Hint = String;
}

impl Highlighter for ReplHelper {}

impl Validator for ReplHelper {}

impl Helper for ReplHelper {}

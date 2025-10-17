use anyhow::{Result, anyhow};
use owo_colors::OwoColorize;
use std::path::PathBuf;

use crate::repl::Repl;

pub struct CommandMeta {
    name: &'static str,
    aliases: &'static [&'static str],
    help: &'static str,
}

pub enum Command {
    Help,
    Pwd,
    Cd { path: PathBuf },
    Last,
    Time,
    Quit,
}

impl Command {
    const METADATA: &'static [CommandMeta] = &[
        CommandMeta {
            name: "help",
            aliases: &[],
            help: "show this help",
        },
        CommandMeta {
            name: "pwd",
            aliases: &[],
            help: "print working directory",
        },
        CommandMeta {
            name: "cd",
            aliases: &[],
            help: "change directory",
        },
        CommandMeta {
            name: "last",
            aliases: &[],
            help: "show last args",
        },
        CommandMeta {
            name: "time",
            aliases: &[],
            help: "show last run time",
        },
        CommandMeta {
            name: "quit",
            aliases: &["q", "exit"],
            help: "leave the REPL",
        },
    ];

    pub fn all_names() -> Vec<&'static str> {
        let mut names = Vec::new();
        for meta in Self::METADATA {
            names.push(meta.name);
            names.extend(meta.aliases);
        }
        names
    }

    pub fn parse(input: &str, repl: &Repl) -> Result<Self> {
        let parts: Vec<&str> = input.split_whitespace().collect();
        let Some(cmd_name) = parts.first() else {
            return Err(anyhow!("empty command"));
        };

        let meta = Self::METADATA
            .iter()
            .find(|m| m.name == *cmd_name || m.aliases.contains(cmd_name));

        let Some(meta) = meta else {
            return Err(anyhow!("unknown cmd :{cmd_name} (see :help)"));
        };

        match meta.name {
            "help" => Ok(Self::Help),
            "pwd" => Ok(Self::Pwd),
            "cd" => {
                let Some(arg) = parts.get(1) else {
                    return Err(anyhow!("usage: :cd <path>"));
                };
                let p = std::path::Path::new(arg);
                let path = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    repl.cwd.join(p)
                };
                Ok(Self::Cd { path })
            }
            "last" => Ok(Self::Last),
            "time" => Ok(Self::Time),
            "quit" => Ok(Self::Quit),
            _ => unreachable!("unknown command in metadata"),
        }
    }

    pub fn execute(self, repl: &mut Repl) -> Result<()> {
        match self {
            Self::Help => {
                println!("{}", help_text());
            }
            Self::Pwd => {
                println!("{}", repl.cwd.display().to_string().blue());
            }
            Self::Cd { path } => {
                if path.is_dir() {
                    repl.cwd = path.canonicalize()?;
                    println!(
                        "{} {}",
                        "cwd:".green(),
                        repl.cwd.display().to_string().blue()
                    );
                } else {
                    return Err(anyhow!("no such directory: {}", path.display()));
                }
            }
            Self::Last => {
                if let Some(s) = &repl.last_line {
                    println!("{s}");
                } else {
                    println!("{}", "(none)".bright_black());
                }
            }
            Self::Time => {
                if let Some(ms) = repl.last_ms {
                    println!("{} {}", ms.to_string().yellow(), "ms".bright_black());
                } else {
                    println!("{}", "(none)".bright_black());
                }
            }
            Self::Quit => {
                std::process::exit(0);
            }
        }
        Ok(())
    }
}

pub fn help_text() -> String {
    let mut lines = Vec::new();

    for meta in Command::METADATA {
        let mut cmd_line = format!(":{}", meta.name.cyan());
        if !meta.aliases.is_empty() {
            let aliases = meta
                .aliases
                .iter()
                .map(|a| format!(":{}", a.cyan()))
                .collect::<Vec<_>>()
                .join(" / ");
            cmd_line = format!("{cmd_line} / {aliases}");
        }
        lines.push(format!("{:<37} {}", cmd_line, meta.help));
    }

    lines.push(String::new());
    lines.push("Everything else is passed as args to `rg`.".to_string());
    lines.push(format!("{}:", "Example".bold()));
    lines.push(format!("  {}", "-n TODO src".bright_black()));
    lines.push(format!(
        "  {}",
        "-S \"foo|bar\" -g '*.rs' -n".bright_black()
    ));

    lines.join("\n")
}

mod commands;
mod repl;
mod tool;

use anyhow::Result;
use anyhow::anyhow;
use clap::Parser;
use tool::Ripgrep;
use tool::Tool;

#[derive(Parser)]
#[command(name = "cli-gym")]
#[command(about = "Interactive REPL for practicing CLI tools")]
struct Cli {
    /// Tool to practice (rg, fd, bat, etc.)
    #[arg(default_value = "rg")]
    tool: String,

    /// List available tools
    #[arg(long)]
    list_tools: bool,
}

fn get_all_tools() -> Vec<Box<dyn Tool>> {
    vec![
        Box::new(Ripgrep),
    ]
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli {
        Cli {
            list_tools: true, ..
        } => {
            println!("Available tools:");
            for tool in get_all_tools() {
                println!("  {:<4} - {}", tool.name(), tool.description());
            }
            Ok(())
        }
        Cli { tool, .. } => {
            let tool = get_all_tools()
                .into_iter()
                .find(|t| t.name() == tool)
                .ok_or_else(|| anyhow!(
                    "Unknown tool: {tool}\nRun 'cli-gym --list-tools' to see available tools"
                ))?;
            let mut repl = repl::Repl::new(tool)?;
            repl.run()
        }
    }
}

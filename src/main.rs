mod commands;
mod repl;
mod tool;

use anyhow::Result;
use anyhow::anyhow;
use clap::Parser;
use tool::Ripgrep;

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

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.list_tools {
        println!("Available tools:");
        println!("  rg    - ripgrep (recursive grep)");
        return Ok(());
    }

    let tool = match cli.tool.as_str() {
        "rg" => Box::new(Ripgrep) as Box<dyn tool::Tool>,
        other => {
            return Err(anyhow!(
                "Unknown tool: {other}\nRun 'cli-gym --list-tools' to see available tools"
            ));
        }
    };

    let mut repl = repl::Repl::new(tool)?;
    repl.run()
}

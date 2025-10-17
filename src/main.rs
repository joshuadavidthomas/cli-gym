mod repl;
mod tool;

use anyhow::Result;

fn main() -> Result<()> {
    let mut repl = repl::Repl::new()?;
    repl.run()
}

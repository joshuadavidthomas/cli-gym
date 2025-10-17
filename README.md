# cli-gym

cli-gym is a thin wrapper around command-line tools that gives you a REPL interface. It runs the actual tools directly, so it's not a "safe" sandbox - it's just a convenient way to stay in one terminal window while practicing commands.

This is mainly a playground for implementing a REPL and working with the terminal. Future plans include adding challenges and exercises to help you learn CLI tools more effectively.

## Requirements

- Rust (latest stable recommended)
- The CLI tools you want to practice (e.g., `ripgrep` for the `rg` tool) installed and available on your PATH

## Installation

```bash
cargo install --path .
```

## Usage

Start the ripgrep REPL:
```bash
cli-gym
```

Or specify a tool:
```bash
cli-gym rg
```

List available tools:
```bash
cli-gym --list-tools
```

### REPL Commands

- `:help` - Show available commands
- `:pwd` - Print current working directory
- `:last` - Show last command executed
- `:time` - Show execution time of last command
- `:quit` / `:q` / `:exit` - Exit the REPL

### Example

```
rg> -n TODO src
⏱️  12 ms  (exit 0)

rg> :last
-n TODO src

rg> :time  
12 ms
```

Everything else is passed directly as arguments to the tool.

## Roadmap

- Add more CLI tools (fd, bat, etc.)
- Implement challenges and exercises
- Add progress tracking
- Create guided tutorials

## Development

```bash
cargo build
cargo check
cargo clippy
cargo fmt
```

## License

cli-gym is licensed under the MIT license. See the [`LICENSE`](LICENSE) file for more information.

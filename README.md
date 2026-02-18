# siols

A simple `ls` command implementation written in Rust.

## Features

- List files and directories with colored output
- Long listing format with permissions, owner, group, size, and modification time
- Human-readable file sizes (e.g., 1K, 234M)
- Recursive directory listing
- Sort by name (case-insensitive), modification time, or file size
- Reverse sort order
- Show or hide hidden files (dotfiles)
- One-file-per-line output mode

## Installation

```sh
git clone <repository-url>
cd siols
cargo build --release
```

The binary will be at `target/release/siols`.

You can also run directly without installing:

```sh
cargo run -- [OPTIONS] [PATHS]...
```

## Usage

```
siols [OPTIONS] [PATHS]...
```

### Options

| Option | Description |
|--------|-------------|
| `-a`, `--all` | Show hidden files (starting with `.`) |
| `-l` | Use long listing format |
| `-R`, `--recursive` | List subdirectories recursively |
| `-r`, `--reverse` | Reverse order while sorting |
| `-t` | Sort by modification time, newest first |
| `-S` | Sort by file size, largest first |
| `-h`, `--human-readable` | Print human-readable sizes (e.g., 1K 234M) |
| `-1` | List one file per line |
| `--help` | Print help |

### Examples

```sh
# List current directory
siols

# List all files including hidden ones
siols -a

# Long format with human-readable sizes
siols -lh

# Recursive listing sorted by modification time
siols -Rt

# List multiple directories
siols /tmp /var

# Sort by size in reverse order
siols -Sr
```

## Development

```sh
cargo check     # Fast compile check
cargo test      # Run all tests
cargo clippy    # Lint
cargo fmt       # Format code
```

## License

MIT

use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "siols",
    about = "List directory contents",
    disable_help_flag = true
)]
pub struct Args {
    /// Show hidden files (starting with .)
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// Use long listing format
    #[arg(short = 'l')]
    pub long: bool,

    /// List subdirectories recursively
    #[arg(short = 'R', long = "recursive")]
    pub recursive: bool,

    /// Reverse order while sorting
    #[arg(short = 'r', long = "reverse")]
    pub reverse: bool,

    /// Sort by modification time, newest first
    #[arg(short = 't')]
    pub time_sort: bool,

    /// Sort by file size, largest first
    #[arg(short = 'S')]
    pub size_sort: bool,

    /// Print human readable sizes (e.g., 1K 234M)
    #[arg(short = 'h', long = "human-readable")]
    pub human_readable: bool,

    /// List one file per line
    #[arg(short = '1')]
    pub one_per_line: bool,

    /// Print help
    #[arg(long = "help", action = clap::ArgAction::Help)]
    pub help: Option<bool>,

    /// Paths to list
    #[arg(default_value = ".")]
    pub paths: Vec<String>,
}

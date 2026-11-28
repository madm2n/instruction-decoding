use clap::Parser;

/// Analyzes performance data
#[derive(Parser)]
#[command(name = "perf-tool", version, about)]
pub struct Arguments {
    /// Path to the file to analyze
    #[arg(value_name = "FILE")]
    pub filename: String,
}

impl Arguments {
    pub fn new() -> Self {
        Self::parse()
    }
}

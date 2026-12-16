mod problems;

use clap::Parser;

/// Project Euler.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The problem to run.
    problem: u16,
}

fn main() {
    let cli = Cli::parse();
    problems::run(cli.problem);
}

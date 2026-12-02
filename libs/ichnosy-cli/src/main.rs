use clap::Parser;
use crate::cli::CLI;

mod cli;

fn main() {
    let cli = CLI::parse();

    cli.print_help();
}

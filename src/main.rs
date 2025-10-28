mod cli;
mod interactive;
mod command_mode;
mod logic;
mod todo;
mod saver;
mod errors;

use cli::Cli;
use clap::Parser;
use saver::init_file;

fn main() {
    let cli = Cli::parse();

    init_file().expect("Impossible de créer le fichier");

    match cli.command {
        Some(cmd) => {
            command_mode::handle_command(cmd);
        }
        None => {
            interactive::run();
        }
    }
}

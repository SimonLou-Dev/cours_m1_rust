use std::fmt::format;
use crate::{cli::Cli, command_mode::handle_command};
use std::io::{self, Write};
use clap::Parser;
use colored::*;
use clap::CommandFactory; // pour le help automatique

fn print_banner() {
    let banner = r#"
########################################
#        RUST TODO CLI             #
########################################
"#;

    println!("{}", banner.blue().bold());

    let mut cmd = Cli::command();
    let _ = cmd.print_help();
    println!();
}
pub fn run() {
    print_banner();

    loop {
        print!("rust_todo> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            println!("{}", "Erreur de lecture...".to_string().red().bold());
            continue;
        }

        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }


        let args = std::iter::once("todo".to_string())
            .chain(line.split_whitespace().map(|s| s.to_string()))
            .collect::<Vec<_>>();

        match Cli::try_parse_from(args) {
            Ok(cli) => {
                if let Some(cmd) = cli.command {
                    if !handle_command(cmd) {
                        break;
                    }
                }
            }
            Err(e) => {
                e.print().unwrap();
            }
        }
    }
}

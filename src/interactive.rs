use crate::{cli::Cli, command_mode::handle_command};
use std::io::{self, Write};
use clap::Parser;

pub fn run() {
    println!("📋 Bienvenue dans ton TODO CLI interactif !");
    println!("Commandes : add <texte>, list, start <id>, done <id>, quit");
    println!("(↑ pour rappeler la dernière commande)\n");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            println!("Erreur de lecture...");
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

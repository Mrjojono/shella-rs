mod app;
mod cli;
mod cmd;
mod commands;
mod config;
mod parsing;
mod prompt;
mod templates;
mod ui;

use clap::Parser;
use cli::Cli;
use parsing::ParserInput;
use std::io::{self, Write};

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if let Some(dir) = &cli.config_dir {
        config::set_config_dir_override(dir);
    }

    if cli.setup {
        config::setup()?;
        if cli.command.is_none() {
            return Ok(());
        }
    }

    if cli.refresh_templates {
        templates::refresh()?;
        if cli.command.is_none() {
            return Ok(());
        }
    }

    let config = config::load_or_onboard()?;
    templates::ensure_extracted()?;

    // Mode "une commande" : `shella-rs project create demo --template rust`
    if cli.command.is_some() {
        return app::run(&cli, &config);
    }

    // Mode shell interactif
    loop {
        print!("$ ");
        io::stdout().flush()?;

        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }

        let parts = ParserInput::new(line).parse();
        if parts.is_empty() {
            continue;
        }
        if parts[0] == "exit" {
            break;
        }

        if cli::Cli::builtin_names().contains(&parts[0].as_str()) {
            match Cli::try_parse_from(parts.clone()) {
                Ok(shell_cli) => {
                    app::run(&shell_cli, &config).unwrap_or_else(|err| eprintln!("Error: {err:#}"))
                }
                Err(err) => {
                    err.print().expect("écriture du message clap");
                }
            }
            continue;
        }

        cmd::run_external(&parts[0], &parts[1..])?;
    }

    Ok(())
}

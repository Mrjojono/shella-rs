use crate::cli::{Cli, Commands, ProjectAction};
use crate::commands;
use crate::config::Config;
use crate::templates;
use anyhow::{Result, bail};

pub fn run(cli: &Cli, config: &Config) -> Result<()> {
    match &cli.command {
        None => Ok(()),

        Some(Commands::Echo { words }) => {
            println!("{}", words.join(" "));
            Ok(())
        }

        Some(Commands::Pwd) => {
            println!("{}", std::env::current_dir()?.display());
            Ok(())
        }

        Some(Commands::Cd { path }) => {
            let home = std::env::var("HOME")?;
            let target = match path.as_deref() {
                None | Some("~") => home,
                Some(p) if p.starts_with("~/") => format!("{}/{}", home, &p[2..]),
                Some(p) => p.to_string(),
            };

            if std::env::set_current_dir(&target).is_err() {
                bail!("cd: {target}: No such file or directory");
            }
            Ok(())
        }

        Some(Commands::Type { name }) => commands::type_of(name),

        Some(Commands::Help) => {
            commands::help::show();
            Ok(())
        }

        // `ui` ouvre l'écran alternatif ; le reste du match reste le CLI classique.
        Some(Commands::Ui) => crate::ui::run(config),

        Some(Commands::Templates) => {
            let templates = templates::list()?;
            if templates.is_empty() {
                println!("Aucun template.");
            } else {
                for template in templates {
                    println!("{:<12} {}", template.name, template.description);
                }
            }
            Ok(())
        }

        Some(Commands::Project { action }) => match action {
            ProjectAction::List => commands::project::list(config),
            ProjectAction::Create {
                name,
                template,
                dir,
                git,
                no_git,
            } => commands::project::create(
                name.as_deref(),
                template.as_deref(),
                dir.as_deref(),
                (*git, *no_git),
                config,
            ),
        },
    }
}

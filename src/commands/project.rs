use crate::config::{self, Config};
use crate::prompt;
use crate::templates;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

/// Crée un projet. Les valeurs viennent de clap ; les manquantes sont demandées
/// via `prompt.rs` uniquement si on est dans un terminal.
pub fn create(
    name: Option<&str>,
    template: Option<&str>,
    dir: Option<&Path>,
    git_flags: (bool, bool),
    config: &Config,
) -> Result<()> {
    let project_name = match name {
        Some(name) => name.to_string(),
        None => {
            if !prompt::is_interactive() {
                bail!("project create: nom du projet manquant");
            }
            prompt::ask_validated("Nom du projet :", validate_project_name)?
        }
    };

    if let Err(message) = validate_project_name(&project_name) {
        bail!("project create: {message}");
    }

    let chosen = match template {
        Some(name) => templates::find(name)?,
        None if !prompt::is_interactive() => templates::find(&config.default_template)?,
        None => choose_template(config)?,
    };

    let use_git = match git_flags {
        (true, _) => true,
        (_, true) => false,
        _ if prompt::is_interactive() => {
            prompt::ask_yes_no("Initialiser un dépôt git ?", config.default_git)?
        }
        _ => config.default_git,
    };

    let base = match dir {
        Some(dir) => dir.to_path_buf(),
        None => config::expand_home(&config.projects_dir),
    };
    let target = base.join(&project_name);

    if target.exists() {
        bail!("project create: {} existe déjà", target.display());
    }

    std::fs::create_dir_all(&target)
        .with_context(|| format!("création de {}", target.display()))?;

    println!(
        "→ création de {project_name:?} avec le template {}",
        chosen.name
    );

    if let Err(err) = templates::run(&chosen, &project_name, &target, use_git) {
        let _ = std::fs::remove_dir_all(&target);
        return Err(err);
    }

    if use_git {
        init_git_repo(&target)?;
    }

    println!("Projet créé dans {}", target.display());
    Ok(())
}

/// Menu interactif des templates, avec la description lue dans le script.
fn choose_template(config: &Config) -> Result<templates::Template> {
    let available = templates::list()?;

    if available.is_empty() {
        bail!(
            "project create: aucun template dans {}",
            templates::templates_dir()?.display()
        );
    }

    let labels: Vec<String> = available
        .iter()
        .map(|item| format!("{} — {}", item.name, item.description))
        .collect();
    let refs: Vec<&str> = labels.iter().map(|label| label.as_str()).collect();

    let default = available
        .iter()
        .position(|item| item.name.as_str() == config.default_template.as_str())
        .unwrap_or(0);

    let index = prompt::ask_choice("Template :", &refs, default)?;

    available
        .into_iter()
        .nth(index)
        .context("choix de template invalide")
}

pub fn list(config: &Config) -> Result<()> {
    let projects_dir = config::expand_home(&config.projects_dir);

    if !projects_dir.exists() {
        println!(
            "Aucun projet : {} n'existe pas encore.",
            projects_dir.display()
        );
        return Ok(());
    }

    let mut names = Vec::new();

    for entry in std::fs::read_dir(&projects_dir)
        .with_context(|| format!("lecture de {}", projects_dir.display()))?
    {
        let path = entry?.path();

        if path.is_dir()
            && let Some(name) = path.file_name().and_then(|name| name.to_str())
        {
            names.push(name.to_string());
        }
    }

    names.sort();

    if names.is_empty() {
        println!("Aucun projet dans {}.", projects_dir.display());
    } else {
        println!("Projets dans {} :", projects_dir.display());
        for name in names {
            println!("  {name}");
        }
    }

    Ok(())
}

fn init_git_repo(target: &Path) -> Result<()> {
    let status = Command::new("git")
        .arg("init")
        .arg("-q")
        .current_dir(target)
        .status()
        .with_context(|| format!("git init dans {}", target.display()))?;

    if !status.success() {
        bail!("git init a échoué dans {}", target.display());
    }

    Ok(())
}

/// Valide le nom d'un projet : non vide, sans séparateur de chemin, pas `.`/`..`.
fn validate_project_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Le nom du projet ne peut pas être vide.".to_string());
    }

    if name.contains('/') || name.contains('\\') {
        return Err("Le nom du projet ne peut pas contenir de séparateur de chemin.".to_string());
    }

    if name == "." || name == ".." {
        return Err("Le nom du projet ne peut pas être « . » ou « .. ».".to_string());
    }

    Ok(())
}

//! Point d'entrée de l'interface plein écran (TUI).
//!
//! Le principe : ce module ne contient QUE la boucle d'affichage.
//! Toute la logique métier reste dans `crate::commands` et `crate::config`.
//! Comme ça, si on remplace ratatui plus tard, le reste du programme ne bouge pas.

pub mod action;
pub mod app;
pub mod render;
pub mod theme;
pub mod views;

use crate::config::Config;
use anyhow::{Context, Result, bail};
use app::App;
use std::path::Path;
use std::process::Command;

/// Ouvre l'interface. Le CLI classique (`shella-rs project ...`) reste disponible.
pub fn run(config: &Config) -> Result<()> {
    // On sépare la boucle pour pouvoir TOUJOURS appeler `restore()`, même en cas
    // d'erreur. Sinon le terminal resterait en mode raw après un crash.
    let result = run_loop(config);
    ratatui::restore();
    result
}

/// La boucle : dessiner → lire une touche → mettre à jour l'état → recommencer.
fn run_loop(config: &Config) -> Result<()> {
    let mut app = App::new(config.clone())?;
    let mut terminal = ratatui::init();

    loop {
        // `draw` ne fait que lire l'état : il ne modifie rien.
        terminal.draw(|frame| render::draw(frame, &app))?;

        // `read()` bloque jusqu'à ce que l'utilisateur appuie sur une touche.
        let event = crossterm::event::read()?;
        app.handle(action::from_event(event))?;

        if app.should_quit() {
            return Ok(());
        }

        // L'éditeur a besoin du terminal "normal" : on le rend, on lance le
        // programme, puis on crée un nouveau terminal pour redessiner l'UI.
        if let Some(path) = app.take_editor() {
            ratatui::restore();
            let result = launch_editor(&path);
            app.editor_finished(result);
            terminal = ratatui::init();
        }
    }
}

/// Lance `$VISUAL` (ou `$EDITOR`, ou `vi`) sur le fichier choisi.
fn launch_editor(path: &Path) -> Result<()> {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".to_string());

    // On découpe pour accepter `EDITOR="code --wait"` en plus d'un simple `nvim`.
    let mut parts = editor.split_whitespace();
    let program = parts.next().unwrap_or("vi");
    let mut command = Command::new(program);
    command.args(parts).arg(path);

    let status = command
        .status()
        .with_context(|| format!("lancement de {program}"))?;

    if !status.success() {
        bail!("{program} s'est terminé avec {status}");
    }
    Ok(())
}

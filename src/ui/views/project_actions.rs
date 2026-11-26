//! Actions sur un projet : le renommer ou le supprimer.
//!
//! Ces opérations sont propres à l'UI : elles ne modifient pas
//! `commands/project.rs`, qui garde sa logique de création.

use crate::config;
use crate::ui::action::Action;
use crate::ui::app::{App, Panel, RightView, collect_projects};
use crate::ui::{render as root_render, theme};
use anyhow::Result;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

/// La modale ouverte pour agir sur le projet sélectionné.
pub enum Dialog {
    /// `current` = nom d'origine, `input` = ce que l'utilisateur tape.
    Rename { current: String, input: String },
    /// On demande confirmation avant `remove_dir_all`.
    Delete { name: String },
}

/// Ouvre la modale de renommage avec le nom actuel déjà rempli.
pub fn open_rename(app: &mut App) {
    let Some(name) = app.projects.get(app.project_index).cloned() else {
        return;
    };
    app.dialog = Some(Dialog::Rename {
        current: name.clone(),
        input: name,
    });
    app.status = "Renommer · Entrée valider · Échap annuler".to_string();
}

/// Ouvre la modale de suppression (toujours avec confirmation).
pub fn open_delete(app: &mut App) {
    let Some(name) = app.projects.get(app.project_index).cloned() else {
        return;
    };
    app.dialog = Some(Dialog::Delete { name });
    app.status = "Supprimer le projet ? y confirmer · n annuler".to_string();
}

/// Commandes quand une modale d'action est ouverte.
pub fn handle(app: &mut App, action: Action) -> Result<()> {
    match action {
        Action::Quit => app.quit(),
        Action::Esc => cancel(app),
        Action::Enter => return confirm(app),
        Action::Backspace => {
            if let Some(Dialog::Rename { input, .. }) = app.dialog.as_mut() {
                input.pop();
            }
        }
        Action::Char(c) => return handle_char(app, c),
        _ => {}
    }
    Ok(())
}

/// Dans une modale de suppression, une seule lettre suffit : y ou n.
fn handle_char(app: &mut App, c: char) -> Result<()> {
    if matches!(app.dialog, Some(Dialog::Delete { .. })) {
        match c {
            'y' | 'Y' => return confirm(app),
            'n' | 'N' => cancel(app),
            _ => {}
        }
        return Ok(());
    }

    if let Some(Dialog::Rename { input, .. }) = app.dialog.as_mut() {
        input.push(c);
    }
    Ok(())
}

fn cancel(app: &mut App) {
    app.dialog = None;
    app.status = "Action annulée.".to_string();
}

/// `confirm` retire d'abord la modale de `app` : ensuite on peut modifier
/// l'état librement sans garder de borrow dessus.
fn confirm(app: &mut App) -> Result<()> {
    match app.dialog.take() {
        Some(Dialog::Rename { current, input }) => rename(app, current, input.trim().to_string()),
        Some(Dialog::Delete { name }) => delete(app, name),
        None => Ok(()),
    }
}

/// Valide le nom puis renomme le dossier sur le disque.
fn rename(app: &mut App, old: String, new: String) -> Result<()> {
    if new.is_empty() || new == "." || new == ".." || new.contains(['/', '\\']) {
        app.status = "Nom invalide (vide, « . », « .. » ou séparateur).".to_string();
        return Ok(());
    }

    let base = config::expand_home(&app.config.projects_dir);
    let from = base.join(&old);
    let to = base.join(&new);

    if to.exists() {
        app.status = format!("{new} existe déjà.");
        return Ok(());
    }

    std::fs::rename(&from, &to)?;

    // Si on explorait ce projet, on suit son nouveau chemin.
    if app.project_root.as_deref() == Some(from.as_path()) {
        app.project_root = Some(to.clone());
        app.current_dir = Some(to);
    }

    app.projects = collect_projects(&app.config)?;
    app.project_index = app
        .projects
        .iter()
        .position(|name| name == &new)
        .unwrap_or(0);
    app.status = format!("{old} → {new}");
    Ok(())
}

/// Supprime le dossier après confirmation, puis referme l'explorateur si besoin.
fn delete(app: &mut App, name: String) -> Result<()> {
    let base = config::expand_home(&app.config.projects_dir);
    let path = base.join(&name);
    std::fs::remove_dir_all(&path)?;

    if app.project_root.as_deref() == Some(path.as_path()) {
        app.current_dir = None;
        app.project_root = None;
        app.files.clear();
        app.right_view = RightView::Templates;
        app.panel = Panel::Projects;
    }

    app.projects = collect_projects(&app.config)?;
    app.project_index = app.project_index.min(app.projects.len().saturating_sub(1));
    app.status = format!("Projet {name} supprimé.");
    Ok(())
}

/// Dessine la modale par-dessus l'écran courant.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let Some(dialog) = app.dialog.as_ref() else {
        return;
    };

    frame.render_widget(Clear, area);
    root_render::render_header(frame, Rect { height: 3, ..area }, app);

    let (title, lines) = match dialog {
        Dialog::Rename { input, .. } => (String::from(" Renommer "), rename_lines(input)),
        Dialog::Delete { name } => (String::from(" Supprimer "), delete_lines(name)),
    };

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title)
        .border_style(theme::border(true));

    frame.render_widget(
        Paragraph::new(lines).block(block),
        super::centered(area, 62, 8),
    );
}

/// Contenu de la modale de renommage : le champ est surligné.
fn rename_lines(input: &str) -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled("  Nouveau nom :", theme::title())),
        Line::raw(" "),
        Line::from(vec![Span::styled(
            format!("  [ {input} ]"),
            theme::selected(),
        )]),
        Line::raw(" "),
        Line::from(vec![
            Span::styled(" Entrée ", theme::accent()),
            Span::raw("valider · "),
            Span::styled("Échap ", theme::accent()),
            Span::raw("annuler"),
        ]),
    ]
}

/// Contenu de la modale de suppression : on rappelle ce qui va partir.
fn delete_lines(name: &str) -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled(
            format!("  Supprimer « {name} » ?"),
            theme::title(),
        )),
        Line::raw(" "),
        Line::from(Span::styled(
            "  Le dossier et tout son contenu seront effacés.",
            theme::muted(),
        )),
        Line::raw(" "),
        Line::from(vec![
            Span::styled(" y ", theme::accent()),
            Span::raw("confirmer · "),
            Span::styled(" n ", theme::accent()),
            Span::raw("annuler"),
        ]),
    ]
}

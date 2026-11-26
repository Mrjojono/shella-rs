//! Explorateur du projet sélectionné.
//!
//! Quand on appuie sur `Entrée` sur un projet, ce module remplace le panneau
//! des templates par le contenu réel du dossier. Il gère aussi l'aperçu
//! des fichiers texte et l'ouverture dans l'éditeur.

use crate::ui::action::Action;
use crate::ui::app::{App, Panel, RightView};
use crate::ui::{render as root_render, theme};
use anyhow::Result;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, List, ListState, Paragraph};
use std::path::{Path, PathBuf};

/// Nombre maximal de lignes lues pour l'aperçu (les gros fichiers sont tronqués).
const MAX_LINES: usize = 500;
/// Nombre de lignes sautées par PageUp / PageDown.
const PAGE: usize = 12;

/// Une entrée du dossier courant (fichier ou sous-dossier).
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub path: PathBuf,
}

/// Aperçu d'un fichier texte, avec défilement et numéros de ligne.
#[derive(Debug)]
pub struct Viewer {
    pub title: String,
    pub path: PathBuf,
    pub lines: Vec<String>,
    pub offset: usize,
    pub truncated: bool,
}

/// Ouvre le dossier du projet sélectionné dans le panneau droit.
pub fn open_project(app: &mut App) -> Result<()> {
    let Some(name) = app.projects.get(app.project_index).cloned() else {
        return Ok(());
    };

    // Le chemin vient de la config, exactement comme pour `project create`.
    let root = crate::config::expand_home(&app.config.projects_dir).join(&name);
    load_dir(app, &root)?;

    app.current_dir = Some(root.clone());
    app.project_root = Some(root);
    app.right_view = RightView::Files;
    app.panel = Panel::Files;
    app.status = format!("Fichiers de {name} · Entrée ouvrir · e éditer · ← parent");
    Ok(())
}

/// Relit le dossier courant (appelé par `r`).
pub fn reload(app: &mut App) -> Result<()> {
    if let Some(dir) = app.current_dir.clone() {
        load_dir(app, &dir)?;
    }
    Ok(())
}

/// Lit un dossier et classe les entrées : dossiers d'abord, puis alphabétique.
fn load_dir(app: &mut App, dir: &Path) -> Result<()> {
    let mut entries = Vec::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = path.is_dir();

        entries.push(FileEntry { name, is_dir, path });
    }

    // `true` > `false`, donc `b.is_dir.cmp(&a.is_dir)` met les dossiers en tête.
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));

    app.files = entries;
    app.file_index = 0;
    Ok(())
}

/// Commandes quand le panneau des fichiers a le focus.
pub fn handle(app: &mut App, action: Action) -> Result<()> {
    match action {
        Action::Quit => app.quit(),
        Action::Char('q') => app.quit(),
        Action::Up => move_cursor(app, -1),
        Action::Down => move_cursor(app, 1),
        Action::Enter => open_selected(app)?,
        // 'e' est une lettre comme les autres, mais ici on l'interprète :
        // dans un formulaire, la même touche doit bien écrire un « e ».
        Action::Char('e') => request_editor(app),
        // `←` remonte d'un dossier ; à la racine du projet, il revient aux projets.
        // `Backspace` fait la même chose, et `Tab` revient toujours aux projets.
        Action::Left => go_parent_or_projects(app)?,
        Action::Backspace => go_parent(app)?,
        Action::Tab(_) => app.panel = Panel::Projects,
        Action::Right => app.panel = Panel::Files,
        Action::Esc => {
            app.right_view = RightView::Templates;
            app.panel = Panel::Projects;
            app.status = "Retour aux templates.".to_string();
        }
        Action::Char('r') => reload(app)?,
        _ => {}
    }
    Ok(())
}

/// Déplace la sélection dans la liste des fichiers, avec rebouclage.
fn move_cursor(app: &mut App, delta: isize) {
    if app.files.is_empty() {
        return;
    }

    let len = app.files.len() as isize;
    let next = app.file_index as isize + delta;
    app.file_index = next.rem_euclid(len) as usize;
}

/// Demande à la boucle principale d'ouvrir le fichier dans $EDITOR.
/// On ne lance jamais l'éditeur ici : il faut d'abord quitter l'écran alternatif.
fn request_editor(app: &mut App) {
    let Some(entry) = app.files.get(app.file_index) else {
        return;
    };
    if entry.is_dir {
        app.status = "La touche e ouvre un fichier, pas un dossier.".to_string();
        return;
    }
    app.pending_editor = Some(entry.path.clone());
    app.status = "Ouverture dans l'éditeur…".to_string();
}

/// `Entrée` : descend dans un dossier, ou ouvre un fichier texte.
fn open_selected(app: &mut App) -> Result<()> {
    let Some(entry) = app.files.get(app.file_index).cloned() else {
        return Ok(());
    };

    if entry.is_dir {
        let path = entry.path.clone();
        load_dir(app, &path)?;
        app.current_dir = Some(path.clone());
        app.status = format!("{}", path.display());
        return Ok(());
    }

    // Un fichier binaire renverra une erreur de décodage : on l'affiche
    // dans la barre de statut au lieu de faire planter l'application.
    match std::fs::read_to_string(&entry.path) {
        Ok(content) => {
            let total = content.lines().count();
            app.viewer = Some(Viewer {
                title: entry.name.clone(),
                path: entry.path.clone(),
                lines: content
                    .lines()
                    .take(MAX_LINES)
                    .map(str::to_string)
                    .collect(),
                offset: 0,
                truncated: total > MAX_LINES,
            });
            app.status = format!(
                "Aperçu de {} · e éditer · ↑↓ défiler · Échap fermer",
                entry.name
            );
        }
        Err(err) => {
            app.status = format!("Impossible de lire {} : {err}", entry.name);
        }
    }

    Ok(())
}

/// `←` : remonte d'un niveau ; si on est déjà à la racine, retour aux projets.
fn go_parent_or_projects(app: &mut App) -> Result<()> {
    let at_root = app.current_dir.as_ref() == app.project_root.as_ref();
    if at_root {
        app.panel = Panel::Projects;
        return Ok(());
    }
    go_parent(app)
}

/// Remonte d'un niveau, sans jamais sortir du projet.
fn go_parent(app: &mut App) -> Result<()> {
    let Some(root) = app.project_root.clone() else {
        return Ok(());
    };

    let parent = app
        .current_dir
        .as_ref()
        .and_then(|dir| dir.parent())
        .map(Path::to_path_buf);

    let Some(parent) = parent else {
        app.status = "Déjà à la racine du projet.".to_string();
        return Ok(());
    };

    // `starts_with` garantit qu'on ne remonte pas dans ~/Projects.
    if !parent.starts_with(&root) {
        app.status = "Déjà à la racine du projet.".to_string();
        return Ok(());
    }

    load_dir(app, &parent)?;
    app.current_dir = Some(parent.clone());
    app.status = format!("{}", parent.display());
    Ok(())
}

/// Commandes quand l'aperçu d'un fichier est ouvert.
pub fn handle_viewer(app: &mut App, action: Action) {
    match action {
        Action::Quit => app.quit(),
        Action::Esc | Action::Enter | Action::Char('q') => close_viewer(app),
        // Même touche `e` que dans la liste : on retient le chemin du fichier.
        Action::Char('e') => {
            if let Some(viewer) = app.viewer.as_ref() {
                app.pending_editor = Some(viewer.path.clone());
            }
            close_viewer(app);
        }
        Action::Up => scroll(app, -1),
        Action::Down => scroll(app, 1),
        Action::PageUp => scroll(app, -(PAGE as isize)),
        Action::PageDown => scroll(app, PAGE as isize),
        Action::Home => set_offset(app, 0),
        Action::End => set_offset(app, usize::MAX),
        _ => {}
    }
}

fn close_viewer(app: &mut App) {
    app.viewer = None;
    app.status = "Aperçu fermé.".to_string();
}

/// Défile de `delta` lignes, en s'arrêtant aux bornes du fichier.
fn scroll(app: &mut App, delta: isize) {
    if let Some(viewer) = app.viewer.as_mut() {
        let last = viewer.lines.len().saturating_sub(1) as isize;
        viewer.offset = (viewer.offset as isize + delta).clamp(0, last) as usize;
    }
}

fn set_offset(app: &mut App, value: usize) {
    if let Some(viewer) = app.viewer.as_mut() {
        viewer.offset = value.min(viewer.lines.len().saturating_sub(1));
    }
}

/// Dessine le panneau droit quand il affiche les fichiers.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.panel == Panel::Files;

    let items: Vec<_> = if app.files.is_empty() {
        vec![ratatui::widgets::ListItem::new("  Dossier vide.")]
    } else {
        app.files
            .iter()
            .map(|entry| {
                // Le triangle indique un dossier, un espace aligne les fichiers.
                let icon = if entry.is_dir { "▸" } else { " " };
                ratatui::widgets::ListItem::new(Line::from(vec![
                    Span::styled(format!(" {icon} "), theme::accent()),
                    Span::raw(entry.name.as_str()),
                ]))
            })
            .collect()
    };

    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(format!(" {} ", short_title(app)))
                .border_style(theme::border(focused)),
        )
        .style(theme::muted())
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");

    let mut state = ListState::default();
    state.select((!app.files.is_empty()).then_some(app.file_index));
    frame.render_stateful_widget(list, area, &mut state);
}

/// Titre court : `demo/src` plutôt que le chemin absolu du projet.
fn short_title(app: &App) -> String {
    let (Some(dir), Some(root)) = (app.current_dir.as_deref(), app.project_root.as_deref()) else {
        return app
            .current_dir
            .as_ref()
            .map(|dir| dir.display().to_string())
            .unwrap_or_else(|| "Fichiers".to_string());
    };

    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "projet".to_string());

    match dir.strip_prefix(root) {
        Ok(relative) if relative.as_os_str().is_empty() => name,
        Ok(relative) => format!("{name}/{}", relative.display()),
        Err(_) => dir.display().to_string(),
    }
}

/// Dessine la modale d'aperçu d'un fichier texte.
pub fn render_viewer(frame: &mut Frame, area: Rect, app: &App) {
    let Some(viewer) = app.viewer.as_ref() else {
        return;
    };

    frame.render_widget(Clear, area);
    root_render::render_header(frame, Rect { height: 3, ..area }, app);

    let popup = super::centered(
        area,
        area.width.saturating_sub(8),
        area.height.saturating_sub(6),
    );
    let visible_count = popup.height.saturating_sub(2) as usize;

    let visible: Vec<Line> = viewer
        .lines
        .iter()
        .skip(viewer.offset)
        .take(visible_count)
        .enumerate()
        .map(|(row, line)| numbered_line(viewer.offset + row + 1, line))
        .collect();

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(viewer_title(viewer))
        .border_style(theme::border(true));

    frame.render_widget(Paragraph::new(visible).block(block), popup);
}

/// Une ligne `  12 │ contenu` : le numéro aide à repérer une erreur.
fn numbered_line(number: usize, text: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{number:>4} │ "), theme::muted()),
        Span::raw(text.to_string()),
    ])
}

/// Titre avec position de défilement et mention si le fichier est tronqué.
fn viewer_title(viewer: &Viewer) -> String {
    let position = if viewer.lines.is_empty() {
        0
    } else {
        viewer.offset + 1
    };
    let suffix = if viewer.truncated {
        " · tronqué à 500"
    } else {
        ""
    };
    format!(" {} · {}/{} ", viewer.title, position, viewer.lines.len()) + suffix
}

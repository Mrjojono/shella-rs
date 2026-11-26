//! Dessin de l'interface.
//!
//! `draw` est une fonction pure : elle lit `App` et écrit dans `Frame`.
//! Elle ne modifie jamais l'état, donc on peut redessiner autant de fois
//! que nécessaire (resize, changement de focus…) sans effet de bord.

use super::app::{App, Panel, RightView};
use super::theme;
use super::views::{create_form, dashboard, file_explorer, project_actions};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

/// Découpe l'écran en 3 bandes : en-tête / contenu / pied de page.
pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::vertical([
        Constraint::Length(3), // en-tête : 3 lignes (bordure incluse)
        Constraint::Min(5),    // contenu : le reste de la place
        Constraint::Length(3), // pied de page : 3 lignes
    ])
    .split(frame.area());

    render_header(frame, chunks[0], app);
    dashboard::render(frame, chunks[1], app);
    render_footer(frame, chunks[2], app);

    // Les modales sont dessinées EN DERNIER pour passer devant le reste.
    // Une seule peut être ouverte à la fois, mais l'ordre rend le code sûr.
    if app.dialog.is_some() {
        project_actions::render(frame, frame.area(), app);
    } else if app.viewer.is_some() {
        file_explorer::render_viewer(frame, frame.area(), app);
    } else if app.form.is_some() {
        create_form::render(frame, frame.area(), app);
    }
}

/// En-tête : nom de l'outil et dossier où les projets sont créés.
pub(super) fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let title = Line::from(vec![
        Span::styled(" shella-rs ", theme::title()),
        Span::styled("│ ", theme::muted()),
        Span::styled("projets ", theme::muted()),
        Span::raw(app.config.projects_dir.as_str()),
    ]);

    let block = Block::new()
        .borders(Borders::BOTTOM)
        .border_style(theme::border(false));

    frame.render_widget(Paragraph::new(title).block(block), area);
}

/// Pied de page : raccourcis contextuels + message de statut.
fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let status = Line::from(vec![
        Span::styled("● ", theme::ok()),
        Span::raw(app.status.as_str()),
    ]);

    let paragraph = Paragraph::new(vec![footer_keys(app), status]).block(
        Block::new()
            .borders(Borders::TOP)
            .border_style(theme::border(false)),
    );

    frame.render_widget(paragraph, area);
}

/// Les raccourcis affichés s'adaptent à ce que l'utilisateur fait.
fn footer_keys(app: &App) -> Line<'static> {
    if app.dialog.is_some() {
        return Line::from(vec![
            key("Entrée"),
            Span::raw(" confirmer  "),
            key("Échap"),
            Span::raw(" annuler"),
        ]);
    }
    if app.viewer.is_some() {
        return viewer_keys();
    }
    if app.form.is_some() {
        return form_keys();
    }
    if app.panel == Panel::Files || app.right_view == RightView::Files {
        return file_keys();
    }
    normal_keys()
}

fn viewer_keys() -> Line<'static> {
    Line::from(vec![
        key("↑↓"),
        Span::raw(" ligne  "),
        key("PgUp/PgDn"),
        Span::raw(" page  "),
        key("e"),
        Span::raw(" éditer  "),
        key("Échap"),
        Span::raw(" fermer"),
    ])
}

fn form_keys() -> Line<'static> {
    Line::from(vec![
        key("↑↓"),
        Span::raw(" template  "),
        key("g"),
        Span::raw(" git  "),
        key("Entrée"),
        Span::raw(" valider  "),
        key("Échap"),
        Span::raw(" annuler"),
    ])
}

fn file_keys() -> Line<'static> {
    Line::from(vec![
        key("↑↓"),
        Span::raw(" fichiers  "),
        key("Entrée"),
        Span::raw(" ouvrir  "),
        key("e"),
        Span::raw(" éditer  "),
        key("←"),
        Span::raw(" parent"),
    ])
}

fn normal_keys() -> Line<'static> {
    Line::from(vec![
        key("↑↓"),
        Span::raw(" naviguer  "),
        key("Entrée"),
        Span::raw(" ouvrir  "),
        key("Ctrl+R"),
        Span::raw(" renommer  "),
        key("Suppr"),
        Span::raw(" effacer  "),
        key("n"),
        Span::raw(" nouveau  "),
        key("q"),
        Span::raw(" quitter"),
    ])
}

/// Petit helper pour styliser une touche dans la barre de raccourcis.
fn key(text: &str) -> Span<'static> {
    Span::styled(
        format!(" {text} "),
        theme::accent().add_modifier(Modifier::BOLD),
    )
}

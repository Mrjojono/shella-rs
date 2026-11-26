//! Vue principale : panneaux Projets et Templates.

use super::file_explorer;
use crate::ui::app::{App, Panel, RightView};
use crate::ui::theme;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState};

/// Dessine les deux panneaux côte à côte dans la zone centrale.
/// Le panneau droit montre les templates ou les fichiers du projet ouvert.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let body = Layout::horizontal([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)]).split(area);
    render_projects(frame, body[0], app);

    match app.right_view {
        RightView::Templates => render_templates(frame, body[1], app),
        RightView::Files => file_explorer::render(frame, body[1], app),
    }
}

/// Panneau gauche : la liste des projets.
fn render_projects(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.panel == Panel::Projects;

    // État vide : on donne l'action suivante au lieu de laisser un cadre vide.
    let items: Vec<ListItem> = if app.projects.is_empty() {
        vec![ListItem::new(Line::from(vec![
            Span::styled("  Aucun projet. ", theme::muted()),
            Span::styled("n", theme::accent()),
            Span::styled(" pour en créer un.", theme::muted()),
        ]))]
    } else {
        app.projects
            .iter()
            .map(|name| ListItem::new(name.as_str()))
            .collect()
    };

    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(format!(" Projets · {} ", app.projects.len()))
                // La couleur de la bordure indique quel panneau a le focus.
                .border_style(theme::border(focused)),
        )
        .style(theme::muted())
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");

    // `ListState` dit au widget quelle ligne surligner.
    let mut state = ListState::default();
    state.select((!app.projects.is_empty()).then_some(app.project_index));
    frame.render_stateful_widget(list, area, &mut state);
}

/// Panneau droit : les templates, avec leur description lue dans le script.
fn render_templates(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.panel == Panel::Templates;

    let items: Vec<ListItem> = if app.templates.is_empty() {
        vec![ListItem::new(
            "  Aucun template dans le dossier de configuration.",
        )]
    } else {
        app.templates
            .iter()
            .map(|template| {
                ListItem::new(Line::from(vec![
                    // Nom du template en accent, description en gris.
                    Span::styled(format!("{:<12}", template.name), theme::accent()),
                    Span::raw(" "),
                    Span::styled(template.description.as_str(), theme::muted()),
                ]))
            })
            .collect()
    };

    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(format!(" Templates · {} ", app.templates.len()))
                .border_style(theme::border(focused)),
        )
        .style(theme::muted())
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");

    let mut state = ListState::default();
    state.select((!app.templates.is_empty()).then_some(app.template_index));
    frame.render_stateful_widget(list, area, &mut state);
}

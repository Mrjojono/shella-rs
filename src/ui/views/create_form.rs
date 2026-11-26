//! Modale de création de projet : état, saisie et rendu.

use crate::commands::project;
use crate::ui::action::Action;
use crate::ui::app::{App, Panel, collect_projects};
use crate::ui::{render as root_render, theme};
use anyhow::Result;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

/// Champ actuellement actif dans la modale de création.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Template,
    Git,
}

/// Données saisies dans le formulaire de création.
#[derive(Debug)]
pub struct Form {
    pub name: String,
    pub template: usize, // index dans `App::templates`
    pub git: bool,
    pub field: Field,
}

impl Form {
    pub fn new(template: usize, git: bool) -> Self {
        Self {
            name: String::new(),
            template,
            git,
            field: Field::Name,
        }
    }
}

/// Commandes quand la modale est ouverte.
pub fn handle(app: &mut App, action: Action) -> Result<()> {
    match action {
        // Ctrl+C doit fonctionner même quand le formulaire a le focus.
        Action::Quit => app.quit(),
        Action::Esc => {
            app.form = None;
            app.status = "Création annulée.".to_string();
        }
        // Entrée = valider le champ courant ou créer le projet si on est sur git.
        Action::Enter => return advance(app),
        Action::Tab(shift) => {
            if let Some(form) = app.form.as_mut() {
                form.field = next_field(form.field, shift);
            }
        }
        Action::Up => move_cursor(app, -1),
        Action::Down => move_cursor(app, 1),
        Action::Backspace => {
            // On n'efface que le champ texte ; les autres sont des booléens/index.
            if let Some(form) = app.form.as_mut()
                && form.field == Field::Name
            {
                form.name.pop();
            }
        }
        Action::Char(c) => handle_char(app, c),
        _ => {}
    }
    Ok(())
}

fn handle_char(app: &mut App, c: char) {
    // On lit d'abord le champ sur une référence immutable, puis on
    // modifie `app` dans un second temps : le borrow checker est content.
    let field = app.form.as_ref().map(|form| form.field);
    match field {
        Some(Field::Name) => {
            if let Some(form) = app.form.as_mut() {
                form.name.push(c);
            }
        }
        Some(Field::Git) if c == 'g' => {
            if let Some(form) = app.form.as_mut() {
                form.git = !form.git;
            }
        }
        // raccourcis vim dans la liste des templates
        Some(Field::Template) if c == 'j' => move_cursor(app, 1),
        Some(Field::Template) if c == 'k' => move_cursor(app, -1),
        _ => {}
    }
}

/// Change le template sélectionné dans la modale (flèches ou j/k).
fn move_cursor(app: &mut App, delta: isize) {
    let field = app.form.as_ref().map(|form| form.field);
    if field != Some(Field::Template) || app.templates.is_empty() {
        return;
    }

    let len = app.templates.len() as isize;
    if let Some(form) = app.form.as_mut() {
        form.template = (form.template as isize + delta).rem_euclid(len) as usize;
    }
}

/// Entrée dans le formulaire : soit on passe au champ suivant, soit on crée.
fn advance(app: &mut App) -> Result<()> {
    // On copie les valeurs tout de suite pour ne pas garder de borrow sur app.
    let Some(form) = app.form.as_ref() else {
        return Ok(());
    };
    let (field, name, template_index, git) = (
        form.field,
        form.name.trim().to_string(),
        form.template,
        form.git,
    );

    if field != Field::Git {
        // Validation en place : on refuse un nom vide sans fermer la modale.
        if field == Field::Name && name.is_empty() {
            app.status = "Le nom ne peut pas être vide.".to_string();
            return Ok(());
        }

        let next = next_field(field, false);
        if let Some(form) = app.form.as_mut() {
            form.field = next;
        }
        return Ok(());
    }

    let template_name = app
        .templates
        .get(template_index)
        .map(|item| item.name.clone())
        .unwrap_or_default();

    // On appelle exactement la même fonction que le CLI. Aucune logique dupliquée.
    // (git, !git) encode les deux flags clap : true → (true,false), false → (false,true).
    project::create(
        Some(&name),
        Some(&template_name),
        None,
        (git, !git),
        &app.config,
    )?;

    // Création réussie : on ferme la modale et on recharge la liste des projets.
    app.form = None;
    app.projects = collect_projects(&app.config)?;
    app.project_index = app.projects.len().saturating_sub(1);
    app.panel = Panel::Projects;
    app.status = format!("Projet {name} créé avec le template {template_name}.");
    Ok(())
}

/// Ordre des champs dans la modale : Nom → Template → Git → Nom…
/// `shift = true` fait le chemin inverse.
fn next_field(field: Field, shift: bool) -> Field {
    match (field, shift) {
        (Field::Name, false) => Field::Template,
        (Field::Name, true) => Field::Git,
        (Field::Template, false) => Field::Git,
        (Field::Template, true) => Field::Name,
        (Field::Git, false) => Field::Name,
        (Field::Git, true) => Field::Template,
    }
}

/// Modale centrée de création de projet.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let Some(form) = app.form.as_ref() else {
        return;
    };

    // `Clear` efface la zone derrière la modale pour ne pas laisser
    // transparaître la liste des projets.
    frame.render_widget(Clear, area);
    root_render::render_header(frame, Rect { height: 3, ..area }, app);

    let popup = super::centered(area, 64, 13);
    let lines = vec![
        Line::from(Span::styled(" Nouveau projet", theme::title())),
        Line::raw(" "),
        field_line("Nom", form.name.as_str(), form.field == Field::Name),
        Line::raw(" "),
        field_line(
            "Template",
            selected_name(app, form.template),
            form.field == Field::Template,
        ),
        Line::raw(" "),
        field_line(
            "Git",
            if form.git {
                "oui  (g pour basculer)"
            } else {
                "non  (g pour basculer)"
            },
            form.field == Field::Git,
        ),
        Line::raw(" "),
        Line::from(vec![
            Span::styled(" Entrée ", theme::accent()),
            Span::raw("valide ou passe au champ · "),
            Span::styled("Échap ", theme::accent()),
            Span::raw("annule"),
        ]),
    ];

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Création ")
        .border_style(theme::border(true));

    frame.render_widget(Paragraph::new(lines).block(block), popup);
}

/// Une ligne "label [ valeur ]", avec la valeur en inverse vidéo si le champ est actif.
fn field_line(label: &str, value: &str, active: bool) -> Line<'static> {
    let style = if active {
        theme::accent()
    } else {
        theme::muted()
    };

    Line::from(vec![
        Span::styled(format!("  {label:<9}"), style),
        Span::styled(
            format!("[ {value} ]"),
            if active { theme::selected() } else { style },
        ),
    ])
}

/// Nom du template sélectionné, ou un tiret si la liste est vide.
fn selected_name(app: &App, index: usize) -> &str {
    app.templates
        .get(index)
        .map(|template| template.name.as_str())
        .unwrap_or("—")
}

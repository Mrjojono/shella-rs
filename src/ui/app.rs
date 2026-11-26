//! État et logique de l'interface.
//!
//! Ce module ne sait RIEN de ratatui : il ne connaît que des données
//! (projets, templates, fichiers, index de sélection) et des actions.
//! C'est ce qui permet de tester la logique sans terminal.

use crate::config::{self, Config};
use crate::templates::{self, Template};
use crate::ui::action::Action;
use crate::ui::views::create_form::{self, Form};
use crate::ui::views::file_explorer::{self, FileEntry, Viewer};
use crate::ui::views::project_actions::{self, Dialog};
use anyhow::Result;
use std::path::PathBuf;

/// Le panneau qui a le focus (celui où les flèches agissent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Projects,
    Templates,
    Files,
}

/// Ce que montre le panneau droit : soit les templates, soit les fichiers
/// du projet sélectionné. On garde ce champ séparé de `Panel` car le focus
/// peut être à gauche alors que le panneau droit affiche les fichiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightView {
    Templates,
    Files,
}

/// L'état complet de l'application. Les champs sont publics parce que
/// les vues les lisent, mais c'est bien ce module (et ses vues) qui les modifient.
pub struct App {
    pub config: Config,
    pub projects: Vec<String>,
    pub templates: Vec<Template>,
    pub panel: Panel,
    pub right_view: RightView,

    pub project_index: usize,
    pub template_index: usize,

    // --- explorateur de fichiers ---
    pub files: Vec<FileEntry>,
    pub file_index: usize,
    /// Dossier actuellement affiché dans le panneau droit.
    pub current_dir: Option<PathBuf>,
    /// Racine du projet, pour empêcher de remonter au-dessus avec `←`.
    pub project_root: Option<PathBuf>,

    /// Aperçu d'un fichier texte (modale).
    pub viewer: Option<Viewer>,
    /// Modale de renommage ou de suppression.
    pub dialog: Option<Dialog>,
    /// Chemin à ouvrir dans $EDITOR : la boucle s'en occupe, pas cette vue.
    pub pending_editor: Option<PathBuf>,

    pub status: String,
    pub form: Option<Form>,
    quitting: bool,
}

impl App {
    /// Construit l'état initial en lisant la config et le dossier des projets.
    pub fn new(config: Config) -> Result<Self> {
        let projects = collect_projects(&config)?;
        let templates = templates::list()?;

        // On présélectionne le template par défaut de la config.
        let template_index = templates
            .iter()
            .position(|item| item.name == config.default_template)
            .unwrap_or(0);

        Ok(Self {
            config,
            projects,
            templates,
            panel: Panel::Projects,
            right_view: RightView::Templates,
            project_index: 0,
            template_index,
            files: Vec::new(),
            file_index: 0,
            current_dir: None,
            project_root: None,
            viewer: None,
            dialog: None,
            pending_editor: None,
            status: "↑↓ naviguer · Entrée ouvrir un projet · n nouveau · q quitter".to_string(),
            form: None,
            quitting: false,
        })
    }

    /// La boucle de `mod.rs` s'arrête quand ce drapeau est vrai.
    pub fn should_quit(&self) -> bool {
        self.quitting
    }

    /// Les vues appellent cette méthode pour demander la fermeture (Ctrl+C).
    pub fn quit(&mut self) {
        self.quitting = true;
    }

    /// La boucle récupère le chemin à éditer, puis le retire de l'état.
    pub fn take_editor(&mut self) -> Option<PathBuf> {
        self.pending_editor.take()
    }

    /// La boucle rapporte le résultat de l'éditeur ; on l'affiche en bas.
    pub fn editor_finished(&mut self, result: Result<()>) {
        self.status = match result {
            Ok(()) => "Édition terminée.".to_string(),
            Err(err) => format!("Édition impossible : {err:#}"),
        };
    }

    /// Une action n'a pas du tout le même sens selon ce qui est ouvert.
    /// Priorité : action projet > aperçu > formulaire > explorateur > dashboard.
    pub fn handle(&mut self, action: Action) -> Result<()> {
        if self.dialog.is_some() {
            return project_actions::handle(self, action);
        }
        if self.viewer.is_some() {
            file_explorer::handle_viewer(self, action);
            return Ok(());
        }
        if self.form.is_some() {
            return create_form::handle(self, action);
        }
        if self.panel == Panel::Files {
            return file_explorer::handle(self, action);
        }
        self.handle_normal(action)
    }

    /// Commandes quand aucune modale ni explorateur n'a le focus.
    fn handle_normal(&mut self, action: Action) -> Result<()> {
        match action {
            // 'q' n'est une touche normale que hors formulaire/aperçu.
            Action::Quit | Action::Char('q') => self.quitting = true,
            Action::Up => self.move_cursor(-1),
            Action::Down => self.move_cursor(1),
            Action::Left => self.panel = Panel::Projects,
            Action::Right => self.focus_right(),
            Action::Tab(_) => {
                if self.panel == Panel::Projects {
                    self.focus_right();
                } else {
                    self.panel = Panel::Projects;
                }
            }
            Action::Enter => self.activate_selection()?,
            Action::Esc => self.escape(),
            Action::Backspace if self.right_view == RightView::Files => {
                return file_explorer::handle(self, Action::Backspace);
            }
            Action::Char('n') => self.open_form(self.template_index),
            Action::Char('r') => self.reload()?,
            Action::Char('e') => {
                self.status = "Choisis un fichier dans un projet, puis e.".to_string();
            }
            Action::Char('d') => project_actions::open_delete(self),
            Action::Rename => project_actions::open_rename(self),
            Action::Delete => project_actions::open_delete(self),
            _ => {}
        }
        Ok(())
    }

    /// Donne le focus au panneau droit, templates ou fichiers selon l'état.
    fn focus_right(&mut self) {
        self.panel = match self.right_view {
            RightView::Templates => Panel::Templates,
            RightView::Files => Panel::Files,
        };
    }

    /// `Entrée` : sur un projet on ouvre ses fichiers, sur un template sa création.
    fn activate_selection(&mut self) -> Result<()> {
        match self.panel {
            Panel::Projects => file_explorer::open_project(self)?,
            // "Lancer" un template = créer un projet avec lui. La logique
            // reste dans `project::create`, on ne réécrit pas le script.
            Panel::Templates => self.open_form(self.template_index),
            Panel::Files => return file_explorer::handle(self, Action::Enter),
        }
        Ok(())
    }

    /// `Échap` : quitter l'explorateur revient aux templates, sinon simple message.
    fn escape(&mut self) {
        if self.right_view == RightView::Files {
            self.right_view = RightView::Templates;
            self.panel = Panel::Projects;
            self.status = "Retour aux templates.".to_string();
        } else {
            self.status = "Échap : utilise q pour quitter.".to_string();
        }
    }

    /// Déplace la sélection dans le panneau actif.
    /// `rem_euclid` fait "reboucler" : en haut on retombe en bas.
    fn move_cursor(&mut self, delta: isize) {
        match self.panel {
            Panel::Projects if !self.projects.is_empty() => {
                let len = self.projects.len() as isize;
                self.project_index = (self.project_index as isize + delta).rem_euclid(len) as usize;
            }
            Panel::Templates if !self.templates.is_empty() => {
                let len = self.templates.len() as isize;
                self.template_index =
                    (self.template_index as isize + delta).rem_euclid(len) as usize;
            }
            _ => {}
        }
    }

    /// Ouvre la modale de création, avec le template choisi présélectionné.
    fn open_form(&mut self, template: usize) {
        if self.templates.is_empty() {
            self.status = "Aucun template disponible.".to_string();
            return;
        }

        self.form = Some(Form::new(template, self.config.default_git));
        self.status = "Nouveau projet : nom → template → git. Entrée continue.".to_string();
    }

    /// Recharge les listes (utile si un script a créé un projet pendant la session).
    fn reload(&mut self) -> Result<()> {
        self.projects = collect_projects(&self.config)?;
        self.templates = templates::list()?;
        file_explorer::reload(self)?;
        self.status = "Listes rafraîchies.".to_string();
        Ok(())
    }
}

/// Lit le dossier des projets et renvoie les noms des sous-dossiers, triés.
pub(super) fn collect_projects(config: &Config) -> Result<Vec<String>> {
    let dir = config::expand_home(&config.projects_dir);
    let mut names = Vec::new();

    if dir.exists() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();

            if path.is_dir()
                && let Some(name) = path.file_name().and_then(|name| name.to_str())
            {
                names.push(name.to_string());
            }
        }
    }

    names.sort();
    Ok(names)
}

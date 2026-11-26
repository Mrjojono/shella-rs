//! Traduction des événements clavier en actions métier.
//!
//! Séparer cette couche permet de changer de bibliothèque de terminal
//! sans toucher à `app.rs` : celui-ci ne voit que l'enum `Action`.

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Tout ce que l'utilisateur peut faire avec le clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
    Up,
    Down,
    Left,
    Right,
    Tab(bool), // true = Maj+Tab (on recule dans le formulaire)
    Enter,
    Esc,
    Backspace,
    PageUp,
    PageDown,
    Home,
    End,
    Rename, // Ctrl+R ou F2 : renommer le projet sélectionné
    Delete, // Suppr : supprimer le projet sélectionné
    Char(char),
    Other, // souris, redimensionnement, touche non gérée…
}

/// crossterm renvoie des `Event` (clavier, souris, resize…).
/// On ne garde que les touches et on ignore le reste.
pub fn from_event(event: Event) -> Action {
    match event {
        Event::Key(key) => from_key(key),
        _ => Action::Other,
    }
}

/// Mappe une touche physique vers une action logique.
fn from_key(key: KeyEvent) -> Action {
    // Sur certaines plateformes, crossterm émet un événement "Press" ET "Release".
    // Sans ce filtre, une seule frappe déplacerait la sélection de deux crans.
    if key.kind != KeyEventKind::Press {
        return Action::Other;
    }

    // Ctrl+C quitte toujours, même au milieu d'un formulaire.
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return Action::Quit;
    }

    // Certains terminaux n'envoient pas F2 correctement : Ctrl+R fait la même
    // chose et reste fiable partout.
    if key.code == KeyCode::Char('r') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return Action::Rename;
    }

    match key.code {
        KeyCode::Esc => Action::Esc,
        KeyCode::Enter => Action::Enter,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Home => Action::Home,
        KeyCode::End => Action::End,
        KeyCode::Delete => Action::Delete,
        KeyCode::F(2) => Action::Rename,
        KeyCode::Up => Action::Up,
        KeyCode::Down => Action::Down,
        KeyCode::Left => Action::Left,
        KeyCode::Right => Action::Right,
        KeyCode::Tab => Action::Tab(key.modifiers.contains(KeyModifiers::SHIFT)),
        // On ne transforme PAS 'e', 'd' ou 'q' en action ici : ce sont aussi
        // des lettres qu'on doit pouvoir taper dans les formulaires.
        // 'q' doit écrire un q. C'est `app.rs` qui décide selon le contexte.
        KeyCode::Char(c) => Action::Char(c),
        _ => Action::Other,
    }
}

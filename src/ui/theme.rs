//! Palette et styles.
//!
//! Toutes les couleurs passent par ce module : si on veut changer de thème,
//! on ne modifie que ce fichier, pas le code de rendu.

use ratatui::style::{Color, Modifier, Style};

/// Titre principal : cyan gras, pour attirer l'œil en haut de l'écran.
pub fn title() -> Style {
    Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)
}

/// Accent : les raccourcis clavier et les noms de templates.
pub fn accent() -> Style {
    Style::new().fg(Color::Cyan)
}

/// Bordure des panneaux. Cyan quand le panneau a le focus, gris sinon.
pub fn border(focused: bool) -> Style {
    if focused {
        Style::new().fg(Color::Cyan)
    } else {
        Style::new().fg(Color::DarkGray)
    }
}

/// Ligne sélectionnée : inverse vidéo + gras, pour un contraste immédiat.
pub fn selected() -> Style {
    Style::new()
        .fg(Color::White)
        .bg(Color::DarkGray)
        .add_modifier(Modifier::BOLD)
}

/// Texte secondaire (descriptions, messages discrets).
pub fn muted() -> Style {
    Style::new().fg(Color::Gray)
}

/// Pastille de statut en bas de l'écran.
pub fn ok() -> Style {
    Style::new().fg(Color::Green)
}

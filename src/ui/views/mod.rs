pub mod create_form;
pub mod dashboard;
pub mod file_explorer;
pub mod project_actions;

use ratatui::layout::Rect;

/// Rectangle centré, rétréci si le terminal est trop petit.
/// Partagé par les modales (création, aperçu, renommage…).
pub(super) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);

    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

pub mod help;
pub mod project;

use anyhow::Result;

/// `type` : builtin, template ou exécutable trouvé dans le PATH.
pub fn type_of(name: &str) -> Result<()> {
    // Vérifie si le nom est un builtin ou un exécutable dans le PATH.
    if crate::cli::Cli::builtin_names().contains(&name) {
        println!("{name} is a shell builtin");
    } else if let Some(path) = pathsearch::find_executable_in_path(name) {
        // Si l'exécutable est trouvé, on l'affiche.
        println!("{name} is {}", path.display());
    } else {
        // Si le nom n'est ni un builtin ni un exécutable, on affiche un message d'erreur.
        println!("{name}: not found");
    }
    Ok(())
}

use anyhow::Result;
use std::process::Command;

/// Exécute une commande externe trouvée dans le PATH.
pub fn run_external(name: &str, args: &[String]) -> Result<()> {
    match Command::new(name).args(args).spawn() {
        Ok(mut child) => {
            child.wait()?;
            Ok(())
        }
        Err(_) => {
            println!("{name}: command not found");
            Ok(())
        }
    }
}

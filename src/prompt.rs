use anyhow::{Result, anyhow};
use inquire::error::{CustomUserError, InquireError};
use inquire::validator::Validation;
use inquire::{Confirm, Select, Text};
use std::io::IsTerminal;

/// `true` si stdin est un terminal : on peut poser des questions.
/// En mode redirigé (`echo ... | shella-rs`, CI), on ne doit rien demander.
pub fn is_interactive() -> bool {
    std::io::stdin().is_terminal()
}

/// Convertit une erreur inquire en erreur anyhow lisible.
fn prompt_error(err: InquireError) -> anyhow::Error {
    let message = match err {
        InquireError::OperationCanceled => "annulé (Échap)".to_string(),
        InquireError::OperationInterrupted => "interrompu (Ctrl+C)".to_string(),
        InquireError::NotTTY => {
            "pas de terminal interactif : passe les valeurs en options de commande".to_string()
        }
        other => other.to_string(),
    };

    anyhow!(message)
}

/// Pose une question avec validation en place :
/// le message d'erreur s'affiche sous le prompt pendant la saisie.
pub fn ask_validated(
    question: &str,
    validate: impl Fn(&str) -> std::result::Result<(), String> + Clone + 'static,
) -> Result<String> {
    let validator = move |input: &str| -> std::result::Result<Validation, CustomUserError> {
        match validate(input.trim()) {
            Ok(()) => Ok(Validation::Valid),
            Err(message) => Ok(Validation::Invalid(message.into())),
        }
    };

    Text::new(question)
        .with_validator(validator)
        .prompt()
        .map(|answer| answer.trim().to_string())
        .map_err(prompt_error)
}

/// Question oui/non avec valeur par défaut (Entrée = défaut).
pub fn ask_yes_no(question: &str, default: bool) -> Result<bool> {
    Confirm::new(question)
        .with_default(default)
        .prompt()
        .map_err(prompt_error)
}

/// Menu avec les flèches. Renvoie l'index choisi (0-based).
pub fn ask_choice(question: &str, options: &[&str], default: usize) -> Result<usize> {
    assert!(!options.is_empty(), "ask_choice: options vide");
    assert!(default < options.len(), "ask_choice: default hors bornes");

    let labels: Vec<String> = options.iter().map(|option| (*option).to_string()).collect();

    let answer = Select::new(question, labels)
        .with_starting_cursor(default)
        .prompt()
        .map_err(prompt_error)?;

    Ok(options
        .iter()
        .position(|option| *option == answer.as_str())
        .unwrap_or(default))
}

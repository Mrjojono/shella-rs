//todo!("ajouter les autres commande de texte ");

//  fonction qui gère la commande `help` et ses sous-commandes (list, et un menu interactif si aucune sous-commande n'est fournie).
pub fn show() {
    let contenu = include_str!("../utils/help.txt");
    for ligne in contenu.lines() {
        println!("{}", ligne);
    }
}

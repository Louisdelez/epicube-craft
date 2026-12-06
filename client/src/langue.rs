//! G21 : la langue de l'interface (l'écran « Langue » de Minecraft) : le français, la langue du jeu, ou l'anglais.
//! - le choix se garde dans les paramètres (`langue=fr|en`) ;
//! - la traduction se fait au moment de dessiner : un texte connu est remplacé tel quel ; un texte « libellé : valeur »
//!   voit son libellé traduit, et sa valeur aussi quand c'est un mot connu (oui, non, auto…) ; « libellé (n) » garde
//!   son nombre ;
//! - les noms des blocs, des objets et des créatures restent japonais ou français : ce sont des noms propres du jeu.
use std::borrow::Cow;
use std::cell::Cell;

/// Les langues : (code, nom dans sa langue).
pub const LANGS: [(&str, &str); 2] = [("fr", "Français"), ("en", "English")];

thread_local! {
    static LANG: Cell<u8> = const { Cell::new(0) };
}

pub fn set(lang: u8) {
    LANG.with(|l| l.set(lang.min(LANGS.len() as u8 - 1)));
}

pub fn get() -> u8 {
    LANG.with(|l| l.get())
}

/// Le code d'une langue (« fr », « en ») vers son numéro.
pub fn of_code(code: &str) -> Option<u8> {
    LANGS.iter().position(|l| l.0 == code).map(|k| k as u8)
}

/// Les textes de l'interface et leur traduction anglaise.
const EN: &[(&str, &str)] = &[
    ("Accessibilité", "Accessibility"),
    ("Ajouter un ami : son pseudo", "Add a friend: their name"),
    ("Amis", "Friends"),
    ("Annonce", "Now playing toast"),
    ("Attaquer : bascule", "Attack: toggle"),
    ("Aucun message.", "No messages."),
    ("Balancement de la caméra", "View bobbing"),
    ("Bibliothèque", "Library"),
    ("Bibliothèque indisponible", "Library unavailable"),
    ("Capture d'écran", "Take screenshot"),
    ("Carnet du pèlerin", "Pilgrim's notebook"),
    ("Champ de vision", "FOV"),
    ("Changer de mode de jeu", "Switch game mode"),
    ("Effets de spectateur", "Toggle spectator shader effects"),
    ("Changer de vue", "Toggle perspective"),
    ("Chargement...", "Loading..."),
    ("Charger une barre (créatif)", "Load hotbar (creative)"),
    ("Caméra cinématique", "Cinematic camera"),
    ("Bordures des chunks", "Chunk borders"),
    ("Barre des amis", "Friends bar"),
    ("Complet", "Full"),
    ("Compte", "Account"),
    ("Confirmer ?", "Confirm?"),
    ("Contour du bloc contrasté", "High contrast block outline"),
    ("Contours à l'encre", "Ink outlines"),
    ("Contrôles", "Controls"),
    ("Courir", "Sprint"),
    ("Courir : bascule", "Sprint: toggle"),
    ("Demandes envoyées", "Sent requests"),
    ("Demandes reçues", "Received requests"),
    ("Difficulté", "Difficulty"),
    ("Distance de vue", "Render distance"),
    ("Distance de simulation", "Simulation distance"),
    ("Distance des entités", "Entity distance"),
    ("Distorsions", "Distortion effects"),
    ("Double appui pour courir", "Sprint window"),
    ("Durée des notifications", "Notification time"),
    ("Effets sur le champ", "FOV effects"),
    ("Emaki des exploits", "Advancements"),
    ("Exploits", "Advancements"),
    ("Exporter les ressources", "Export resources"),
    ("Fond des textes", "Text background opacity"),
    ("Garder la barre (créatif)", "Save hotbar (creative)"),
    ("Hors ligne", "Offline"),
    ("Images par seconde", "Max framerate"),
    ("Images à l'inactivité", "Inactivity FPS limit"),
    ("Inclinaison au coup", "Damage tilt"),
    ("Indicateur d'attaque", "Attack indicator"),
    ("Infos de débogage réduites", "Reduced debug info"),
    ("Informations à l'écran", "Debug screen"),
    ("Interface basse résolution", "Low resolution interface"),
    ("Inventaire", "Inventory"),
    ("Jeter l'objet tenu", "Drop selected item"),
    ("Jouer", "Play"),
    ("Langue", "Language"),
    ("Le carnet arrive...", "The notebook is coming..."),
    ("Le rouleau se déroule...", "The scroll unrolls..."),
    ("Luminosité", "Brightness"),
    ("Masquer l'interface", "Hide HUD"),
    ("Masquer l'éclat des éclairs", "Hide lightning flashes"),
    ("Mes amis", "My friends"),
    ("Micro", "Microphone"),
    ("Micro indisponible", "Microphone unavailable"),
    ("Mode de jeu", "Game mode"),
    ("Mods", "Mods"),
    ("Musique", "Music frequency"),
    ("Narrateur", "Narrator"),
    ("Nuages", "Clouds"),
    ("Options du chat", "Chat settings"),
    ("Ouvrir le chat", "Open chat"),
    ("Paramètres", "Options"),
    ("Parler au micro", "Push to talk"),
    ("Particules", "Particles"),
    ("Parties indisponibles", "Games unavailable"),
    ("Pause", "Game menu"),
    ("Pays", "Country"),
    ("Performances", "Performance"),
    ("Personne pour le moment.", "Nobody yet."),
    ("Plein écran", "Fullscreen"),
    ("Privée", "Private"),
    ("Précédent", "Previous"),
    ("Pseudo", "Name"),
    ("Pulsation de l'obscurité", "Darkness effect"),
    ("Quitter", "Quit"),
    ("Recharger les ressources", "Reload resources"),
    ("Rechercher un mode", "Search a mode"),
    ("Rechercher une partie", "Search a game"),
    ("Rejoindre", "Join"),
    ("Reprendre", "Back to game"),
    ("Retour", "Done"),
    ("Rien encore : tout commence avec un établi.", "Nothing yet: everything starts with a workbench."),
    ("Rien encore.", "Nothing yet."),
    ("Réinitialiser", "Reset"),
    ("Résolution", "Resolution"),
    ("Définition", "Fullscreen Resolution"),
    ("S'accroupir : bascule", "Sneak: toggle"),
    ("S'accroupir, descendre en vol", "Sneak, fly down"),
    ("S'entendre (test du micro)", "Hear yourself (mic test)"),
    ("Saut automatique", "Auto-jump"),
    ("Sauter, nager, monter en vol", "Jump, swim, fly up"),
    ("Sensibilité", "Sensitivity"),
    ("Seuil de la voix", "Voice threshold"),
    ("Skin", "Skin"),
    ("Son", "Music & Sounds"),
    ("Souris inversée (gauche-droite)", "Invert mouse X"),
    ("Souris inversée (haut-bas)", "Invert mouse Y"),
    ("Sous-titres", "Show subtitles"),
    ("Statistiques", "Statistics"),
    ("Suivant", "Next"),
    ("Supprimer", "Delete"),
    ("Synchro verticale", "VSync"),
    ("Taille de l'interface", "GUI scale"),
    ("Type de monde", "World type"),
    ("Utiliser : bascule", "Use: toggle"),
    ("Avancer", "Walk forwards"),
    ("Reculer", "Walk backwards"),
    ("Aller à gauche", "Strafe left"),
    ("Aller à droite", "Strafe right"),
    ("Échanger les mains", "Swap item with offhand"),
    ("Appuyez sur la nouvelle touche", "Press the new key"),
    ("Contraste élevé", "High contrast"),
    ("Flou des menus", "Menu background blur"),
    ("Lueur des enchantements", "Glint speed"),
    ("Force de la lueur", "Glint strength"),
    ("Ombres des créatures", "Entity shadows"),
    ("Fondu des chunks", "Chunk fade"),
    ("Feuillage", "Leaves"),
    ("Niveaux de mipmap", "Mipmap levels"),
    ("Filtrage", "Texture filtering"),
    ("Sortie du son", "Device"),
    ("Molette", "Scroll sensitivity"),
    ("Défilement discret", "Discrete scrolling"),
    ("Objets d'opérateur", "Operator items tab"),
    ("Tourner avec le chariot", "Rotate with minecarts"),
    ("Vitesse du panorama", "Panorama scroll speed"),
    ("Logo monochrome", "Monochrome logo"),
    ("Masquer les phrases du titre", "Hide splash texts"),
    ("Chat", "Chat"),
    ("Couleurs du chat", "Colors"),
    ("Liens", "Web links"),
    ("Confirmer les liens", "Prompt on links"),
    ("Opacité du chat", "Chat text opacity"),
    ("Fond des lignes", "Text background opacity"),
    ("Taille du texte", "Chat text size"),
    ("Interligne", "Line spacing"),
    ("Délai du chat", "Chat delay"),
    ("Largeur", "Width"),
    ("Hauteur (ouvert)", "Focused height"),
    ("Hauteur (fermé)", "Unfocused height"),
    ("Masquer les noms correspondants", "Hide matched names"),
    ("Seulement le chat signé", "Only show secure chat"),
    ("Joueurs", "Players"),
    ("Masquer", "Hide"),
    ("Montrer", "Show"),
    ("Masqué", "Hidden"),
    ("Écran titre", "Title screen"),
    ("Réapparaître", "Respawn"),
    ("Renoncer", "Give up"),
    ("Valider", "Done"),
    ("Fermer", "Close"),
    ("Coffre", "Chest"),
    ("Four", "Furnace"),
    ("Établi", "Crafting table"),
    ("Enclume", "Anvil"),
    ("Sauvegarde", "Saving world"),
    ("Mode spectateur", "Spectator mode"),
    ("Vol activé", "Flying"),
    ("Échap pour ouvrir le menu", "Press Esc for the menu"),
    ("Recueil de recettes", "Recipe book"),
    ("Recueil des cuissons", "Smelting recipes"),
    ("Toutes les recettes", "Showing all"),
    ("Fabricables seulement", "Showing craftable"),
    ("Nouvelles recettes !", "New recipes unlocked!"),
    ("Voyez votre recueil", "Check your recipe book"),
    ("Aucune recette ici", "No recipes here"),
    ("Vous", "You"),
];

/// Les valeurs courtes des réglages.
const EN_VALUES: &[(&str, &str)] = &[
    ("oui", "ON"),
    ("non", "OFF"),
    ("auto", "Auto"),
    ("illimitées", "Unlimited"),
    ("toutes", "All"),
    ("réduites", "Decreased"),
    ("minimales", "Minimal"),
    ("sombre", "Moody"),
    ("lumineuse", "Bright"),
    ("ordinaire", "Default"),
    ("fréquente", "Frequent"),
    ("continue", "Constant"),
    ("jamais", "Never"),
    ("coupé", "Off"),
    ("désactivé", "Off"),
    ("tout", "Narrates all"),
    ("chat", "Narrates chat"),
    ("système", "Narrates system"),
    ("sous le viseur", "Crosshair"),
    ("à côté de la barre", "Hotbar"),
    ("aucun", "Off"),
    ("rapides", "Fast"),
    ("actuelle", "Current"),
    ("détaillées", "Fancy"),
    ("caché", "Hidden"),
    ("commandes seulement", "Commands only"),
    ("montré", "Shown"),
];

fn find(table: &[(&'static str, &'static str)], s: &str) -> Option<&'static str> {
    table.iter().find(|(fr, _)| *fr == s).map(|(_, en)| *en)
}

/// Le texte dans la langue choisie.
pub fn tr(s: &str) -> Cow<'_, str> {
    if get() == 0 || s.is_empty() {
        return Cow::Borrowed(s);
    }
    if let Some(t) = find(EN, s) {
        return Cow::Borrowed(t);
    }
    // « Libellé : valeur » : la valeur suit son libellé quand c'est un mot connu.
    if let Some((label, value)) = s.split_once(" : ") {
        if let Some(t) = find(EN, label) {
            let v = find(EN_VALUES, value).map_or(Cow::Borrowed(value), Cow::Borrowed);
            return Cow::Owned(format!("{t}: {v}"));
        }
    }
    // « Libellé (n) ».
    if let Some((label, rest)) = s.split_once(" (") {
        if let Some(t) = find(EN, label) {
            return Cow::Owned(format!("{t} ({rest}"));
        }
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interface_speaks_english() {
        set(0);
        assert_eq!(tr("Paramètres"), "Paramètres");
        set(of_code("en").unwrap());
        assert_eq!(tr("Paramètres"), "Options");
        assert_eq!(tr("Plein écran : oui"), "Fullscreen: ON");
        assert_eq!(tr("Distance de vue : 12 chunks"), "Render distance: 12 chunks");
        assert_eq!(tr("Amis (3)"), "Friends (3)");
        // Une ligne du chat n'est pas touchée.
        assert_eq!(tr("Ren : oui"), "Ren : oui");
        assert_eq!(tr("Tamahagane"), "Tamahagane");
        // Chaque texte n'a qu'une traduction.
        for (k, (fr, _)) in EN.iter().enumerate() {
            assert!(!EN[..k].iter().any(|(f, _)| f == fr), "{fr}");
        }
        set(0);
    }
}

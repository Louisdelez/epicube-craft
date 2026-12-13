//! Mon mod, côté serveur : un modèle de mod en Rust, pour les cas où il faut Rust (calculs lourds, code existant
//! à reprendre). Pour la plupart des mods, Go suffit et se construit plus simplement : voir modeles/mod-go.
//!
//! - un minerai d'ambre semé dans le monde, sa gemme, une recette, une cuisson, une commande ;
//! - le compte des minerais cassés par chaque joueur, gardé avec le monde et montré à son écran.
use epicube_mod::server::*;

epicube_mod::start!(init);

/// Le nom complet d'un bloc ou d'un objet du mod.
const MINERAI: &str = "mon-mod-rust:minerai";
const AMBRE: &str = "mon-mod-rust:ambre";

fn init() {
    // Le contenu se déclare au démarrage.
    blocks::register(Block::new("minerai").name("Minerai d'ambre").hardness(3.0).tool(Tool::Pick).drop(Drop::Item("ambre".into())));
    items::register(Item::new("ambre").name("Ambre").texture("ambre.png"));
    recipes::shaped("torche", 4, &["A", "B"], &[('A', "ambre"), ('B', "baton")]);
    recipes::smelt("minerai", "ambre");
    worldgen::ore(Ore::new("minerai").veins(6, 5).height(8, 70));

    // Chaque minerai cassé est compté, gardé avec le monde, et montré à l'écran du joueur.
    on_break(|p, _pos, block| {
        if block == MINERAI {
            let n = count(p) + 1;
            store::set(&format!("mines:{}", p.name), &n.to_string());
            p.send("mines", &n.to_string());
            // Un réglage que l'hôte choisit (mod.json, « reglages ») : de l'ambre en plus.
            let bonus = store::reglage_num("recompense", 0.0) as u32;
            if bonus > 0 {
                p.give(AMBRE, bonus);
            }
        }
        true
    });

    // À son arrivée, le joueur retrouve son compte à l'écran.
    on_join(|p| p.send("mines", &count(p).to_string()));

    command("ambre", "Dit combien de minerais d'ambre vous avez cassés", |p, _args| Some(format!("{} minerais d'ambre cassés.", count(p))));
}

/// Le nombre de minerais cassés par ce joueur.
fn count(p: &Player) -> u32 {
    store::get(&format!("mines:{}", p.name)).and_then(|v| v.parse().ok()).unwrap_or(0)
}

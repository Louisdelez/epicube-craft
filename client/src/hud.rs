//! Interface en jeu : barre rapide, vie, faim, fenetres d'inventaire et liste des recettes.
use crate::models::Model;
use crate::ui::Ui;
use glam::{EulerRot, Mat3, Quat, Vec3};
use crate::{App, Input};
use shared::blocks::t;
use shared::craft::{self, Recipe};
use shared::items::{self, Slot};
use shared::proto::{ClientMsg, SlotRef, WindowKind};

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// G46 : la couleur du nom d'un objet selon sa rarete (Rarity : blanc, jaune, turquoise, mauve).
fn rarity_color(r: u8) -> [f32; 4] {
    match r {
        1 => [1.0, 1.0, 0.333, 1.0],
        2 => [0.333, 1.0, 1.0, 1.0],
        3 => [1.0, 0.333, 1.0, 1.0],
        _ => WHITE,
    }
}
const PANEL: [f32; 4] = [0.137, 0.184, 0.333, 0.97];
const PANEL_LIGHT: [f32; 4] = [0.36, 0.44, 0.68, 1.0];
const PANEL_DARK: [f32; 4] = [0.06, 0.08, 0.17, 1.0];
const SLOT: [f32; 4] = [0.086, 0.114, 0.227, 1.0];
const SLOT_HOT: [f32; 4] = [0.24, 0.31, 0.53, 1.0];
/// Colonnes de la liste des recettes.
const RCOLS: usize = 7;
/// L'icone du filtre « fabricables » du recueil : l'etabli.
const CRAFT_ICON: shared::items::Id = shared::blocks::CRAFT as shared::items::Id;

pub struct Layout {
    /// Inventaire creatif : (objet, x, y) des cases affichees.
    pub palette: Vec<(shared::items::Id, f32, f32)>,
    pub cell: f32,
    pub panel: [f32; 4],
    pub slots: Vec<(SlotRef, f32, f32)>,
    pub rpanel: [f32; 4],
    /// (indice de la recette, x, y)
    pub recipes: Vec<(usize, f32, f32)>,
    /// Coin haut-gauche de la zone superieure (grille, four ou coffre).
    pub top: (f32, f32),
    /// Offres d'un villageois : (indice, x, y), chacune large de quatre cases.
    pub trades: Vec<(usize, f32, f32)>,
    /// G13 : les onglets du recueil ou du creatif : (onglet, x, y).
    pub tabs: Vec<(u8, f32, f32)>,
    /// G13 : le bouton « fabricables seulement » du recueil.
    pub toggle: Option<(f32, f32)>,
    /// G13 : le champ de recherche du creatif : x, y, largeur, hauteur.
    pub search: Option<[f32; 4]>,
    /// G13 : les cuissons du recueil d'un four : (objet a cuire, x, y).
    pub smelts: Vec<(shared::items::Id, f32, f32)>,
}

fn inside(m: (f32, f32), x: f32, y: f32, size: f32) -> bool {
    m.0 >= x && m.0 < x + size && m.1 >= y && m.1 < y + size
}

/// Case en creux : bord sombre en haut a gauche.
/// G21 : les lignes de l'ecran F3 que l'on peut regler (F3 + F6) : leur nom et le debut de leur texte.
pub(crate) const DEBUG_ENTRIES: [(&str, &str); 29] = [
    ("Images par seconde", "Epicube Craft"),
    ("Rendu", "Rendu :"),
    ("Chunks affichés", "Chunks :"),
    ("Partie", "Partie :"),
    ("Entités", "Entités :"),
    ("Position", "XYZ :"),
    ("Bloc", "Bloc :"),
    ("Chunk", "Chunk :"),
    ("Regard", "Regard :"),
    ("Lumière", "Lumière :"),
    ("Biome", "Biome :"),
    ("Sous-sol", "Sous-sol :"),
    ("Structure proche", "Structure proche :"),
    ("Heure", "Heure :"),
    ("Graine", "Graine :"),
    ("Ping", "Ping :"),
    ("Serveur", "Serveur :"),
    ("Autres joueurs", "Autres joueurs :"),
    ("Objet tenu", "Tenu :"),
    ("Effets", "Effets :"),
    ("Bloc visé", "Bloc visé :"),
    ("Débit du réseau", "Réseau :"),
    ("Position GPS", "GPS :"),
    ("Cap et soleil", "Cap :"),
    ("Heure légale", "Heure légale :"),
    ("Température", "Température :"),
    ("Vent", "Air :"),
    ("Pression et humidité", "Pression :"),
    ("Courant marin", "Mer :"),
];
/// Chaque ligne : 0 avec F3, 1 toujours, 2 jamais.
pub(crate) const DEBUG_STATES: [&str; 3] = ["avec F3", "toujours", "jamais"];
pub(crate) const DEBUG_PAGE: usize = 5;
const DEBUG_FILE: &str = "debug.cfg";

pub(crate) fn load_debug_rules() -> Vec<u8> {
    let text = crate::plat::load(DEBUG_FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let mut v: Vec<u8> = text.trim().split(',').map(|w| w.trim().parse::<u8>().unwrap_or(0).min(2)).collect();
    v.resize(DEBUG_ENTRIES.len(), 0);
    v
}

pub(crate) fn save_debug_rules(v: &[u8]) {
    let text: Vec<String> = v.iter().map(|k| k.to_string()).collect();
    let _ = crate::plat::store(DEBUG_FILE, text.join(",").as_bytes());
}

/// G21 : le generique de fin, a nous : un court poeme du voyage, puis les remerciements.
const CREDITS: [&str; 34] = [
    "§6EPICUBE CRAFT",
    "",
    "Au-delà du torii céleste, le voyage s'achève.",
    "Le dragon de Takamagahara dort enfin,",
    "et le vent du ciel porte ton nom.",
    "",
    "Tu as creusé la terre et bâti des maisons,",
    "allumé des lanternes dans la nuit,",
    "traversé Yomi sans t'y perdre.",
    "",
    "Le monde est fait de blocs,",
    "mais ce que tu y as construit est à toi.",
    "",
    "Le voyage continue : il reste toujours",
    "une colline à gravir, un cerisier à planter.",
    "",
    "",
    "§6Générique",
    "",
    "§eConception et développement",
    "L'équipe Epicube",
    "",
    "§eDécors, musiques et bruitages",
    "L'équipe Epicube",
    "",
    "§eAvec l'aide de",
    "Claude (Anthropic)",
    "",
    "§eInspiré par",
    "les jeux de blocs et les contes du Japon",
    "",
    "Merci à toutes celles et à tous ceux qui jouent.",
    "",
    "§6Merci d'avoir joué !",
];
/// La duree du generique : il defile de 14 points par seconde, puis sort par le haut.
pub(crate) const CREDITS_SECS: f32 = (CREDITS.len() as f32 * 12.0 + 420.0) / 14.0;

fn slot(ui: &mut Ui, x: f32, y: f32, size: f32, s: f32, hot: bool) {
    ui.bevel(x, y, size, size, s, if hot { SLOT_HOT } else { SLOT }, PANEL_DARK, PANEL_LIGHT);
}

/// Ce dont depend la liste du recueil : la liste des recettes, la fenetre, l'onglet, le filtre, et ce que l'on porte.
type RecipeKey = (usize, WindowKind, u8, bool, Vec<Slot>);
/// La liste du creatif : l'onglet, la recherche, le contenu de la partie, les objets d'operateur.
pub(crate) type CreativeCache = std::cell::RefCell<crate::fond::Fond<(u8, String, u32, bool, bool), Vec<shared::items::Id>>>;
/// La liste du recueil et ce qui l'a faite.
pub(crate) type RecipeCache = std::cell::RefCell<Option<(RecipeKey, Vec<(usize, &'static Recipe)>)>>;

impl App {
    /// Recettes proposees dans la fenetre ouverte.
    /// G13 : le recueil n'en montre que les recettes apprises, de l'onglet choisi, et seulement celles que l'on
    /// peut faire si le filtre est mis (l'inventaire et la grille comptent).
    fn recipe_list(&self) -> Vec<(usize, &'static Recipe)> {
        let pool = self.craft_pool();
        let toutes = craft::recipes();
        let cle = (toutes.as_ptr() as usize, self.window, self.book_tab, self.book_craftable, pool);
        if let Some((_, v)) = self.recipe_cache.borrow().as_ref().filter(|(k, _)| *k == cle) {
            return v.clone();
        }
        // Faisables avec ce que l'on porte : les index donnent les candidates, parmi cent mille s'il le faut.
        let pool = &cle.4;
        let porte: Vec<shared::items::Id> = pool.iter().flatten().map(|s| s.id).collect();
        let faisables: std::collections::HashSet<usize> = craft::possibles(&porte).into_iter().filter(|i| craft::can_craft(&toutes[*i], pool)).collect();
        let all: Vec<(usize, &'static Recipe)> = toutes
            .iter()
            .enumerate()
            .filter(|(i, r)| shared::recueil::shown(r) && self.recipes_known.contains(&(*i as shared::items::Id)))
            .filter(|(_, r)| match self.window {
                WindowKind::Table => true,
                WindowKind::Inventory => r.w <= 2 && r.h <= 2,
                _ => false,
            })
            .filter(|(_, r)| self.book_tab == shared::recueil::ALL || shared::recueil::tab(r.out) == self.book_tab)
            .filter(|(i, _)| !self.book_craftable || faisables.contains(i))
            .collect();
        // Une seule variante par groupe : la premiere que l'inventaire permet, sinon la premiere.
        let mut shown = std::collections::HashMap::new();
        for (i, r) in &all {
            if r.group != 0 {
                let ok = faisables.contains(i);
                shown.entry(r.group).and_modify(|e: &mut (usize, bool)| if ok && !e.1 { *e = (*i, true) }).or_insert((*i, ok));
            }
        }
        let v: Vec<(usize, &'static Recipe)> = all.into_iter().filter(|(i, r)| r.group == 0 || shown.get(&r.group).is_some_and(|e| e.0 == *i)).collect();
        *self.recipe_cache.borrow_mut() = Some((cle, v.clone()));
        v
    }

    /// G13 : les cuissons du recueil du four ouvert : celles que l'on sait, de l'onglet choisi, et seulement celles
    /// dont on porte l'objet si le filtre est mis.
    fn smelt_list(&self) -> Vec<shared::items::Id> {
        self.smelt_list
            .iter()
            .copied()
            .filter(|i| shared::apport::machine_de(self.oven) || self.smelts_known.contains(i))
            .filter(|i| self.book_tab == 0 || shared::recueil::oven_tab(*i) == self.book_tab)
            .filter(|i| !self.book_craftable || items::find_slot(&self.inv, *i).is_some())
            .collect()
    }

    /// Ce que l'on a pour fabriquer : l'inventaire et ce que porte deja la grille.
    pub(crate) fn craft_pool(&self) -> Vec<Slot> {
        self.inv.iter().chain(self.craft.iter()).copied().collect()
    }

    /// G13 : les objets de l'onglet choisi du creatif (ou ceux que trouve la recherche), gardes d'une image a
    /// l'autre tant que rien ne change.
    /// G21 : l'onglet des objets d'operateur : l'option, et le droit aux commandes.
    pub(crate) fn op_tab(&self) -> bool {
        self.opts.op_tab && self.rules.cheats
    }

    /// G21 : la lueur d'un objet enchante, a la vitesse et a la force que reglent les options d'accessibilite.
    pub(crate) fn glint(&self, phase: f32) -> f32 {
        (0.16 + 0.08 * (self.clock * 6.0 * self.opts.glint_speed + phase).sin()) * self.opts.glint_strength / 0.75
    }

    pub(crate) fn creative_items(&self) -> Vec<shared::items::Id> {
        // G24 : les barres gardees, a lire telles qu'elles sont (une case vide : 0).
        if self.creative_tab == shared::creatif::BARS {
            return self.saved_bars().iter().flatten().map(|s| s.map_or(0, |s| s.id)).collect();
        }
        // G21 : les objets d'operateur ne se montrent (ni dans leur onglet, ni a la recherche) qu'avec l'option.
        let cle = (self.creative_tab, self.creative_search.clone(), shared::mods::edition(), self.op_tab(), self.dim == shared::terre::GLOBE);
        let (onglet, recherche, _, op, terre) = cle.clone();
        let liste = move || -> Vec<shared::items::Id> {
            let all = shared::creatif::catalogue();
            // Sur la Terre, rien d'invente : ces objets-la sont dans l'Astral.
            let montre = |id: shared::items::Id| !terre || !shared::fictif::chose(id);
            if onglet == shared::creatif::SEARCH {
                all.cherche(&shared::creatif::mots(&recherche)).into_iter().filter(|o| (op || !o.operateur) && montre(o.id)).map(|o| o.id).collect()
            } else if onglet == shared::creatif::OPERATOR && !op {
                Vec::new()
            } else {
                all.iter().filter(|o| o.onglet == onglet && montre(o.id)).map(|o| o.id).collect()
            }
        };
        self.creative_cache.borrow_mut().demande(&cle, liste).0.clone()
    }

    pub fn layout(&self, w: f32, h: f32, s: f32) -> Layout {
        let cell = 18.0 * s;
        // En creatif, l'inventaire propose tous les objets a la place des recettes.
        let creative = self.window == WindowKind::Inventory && self.mode == shared::rules::CREATIVE;
        let recipes = if creative { Vec::new() } else { self.recipe_list() };
        // L'inventaire a une rangee de plus en haut : quatre cases d'equipement et le personnage.
        // Le tansu double : six rangees.
        let rows = match self.window {
            WindowKind::Inventory => 4.0,
            WindowKind::BigChest => 6.0,
            // Les offres du villageois : deux colonnes de cinq.
            WindowKind::Trade => 5.0,
            _ => 3.0,
        };
        let (pw, ph) = (9.0 * cell + 16.0 * s, (4.0 + rows) * cell + 38.0 * s);
        let rw = if !creative && !matches!(self.window, WindowKind::Table | WindowKind::Inventory | WindowKind::Furnace) { 0.0 } else { RCOLS as f32 * cell + 12.0 * s + 4.0 * s };
        let (px, py) = (((w - pw - rw) / 2.0).floor(), ((h - ph) / 2.0).floor());
        let x0 = px + 8.0 * s;
        let yt = py + 18.0 * s;
        let mut slots = Vec::new();
        match self.window {
            WindowKind::Inventory => {
                for i in [0u8, 1, 3, 4] {
                    let (cx, cy) = ((i % 3) as f32, (i / 3) as f32);
                    slots.push((SlotRef::Craft(i), x0 + (4.5 + cx) * cell, yt + (1.0 + cy) * cell));
                }
                slots.push((SlotRef::CraftOut, x0 + 7.5 * cell, yt + 1.5 * cell));
                // Equipement : une colonne, de la tete aux pieds, a gauche du personnage.
                for i in 0..4u8 {
                    slots.push((SlotRef::Armor(i), x0, yt + i as f32 * cell));
                }
                // La main gauche : a droite du personnage, en bas, comme dans Minecraft.
                slots.push((SlotRef::Offhand, x0 + 4.0 * cell, yt + 3.0 * cell));
            }
            WindowKind::Table => {
                for i in 0..9u8 {
                    slots.push((SlotRef::Craft(i), x0 + (1.5 + (i % 3) as f32) * cell, yt + (i / 3) as f32 * cell));
                }
                slots.push((SlotRef::CraftOut, x0 + 6.5 * cell, yt + cell));
            }
            WindowKind::Furnace => {
                slots.push((SlotRef::Cont(0), x0 + 2.5 * cell, yt));
                slots.push((SlotRef::Cont(1), x0 + 2.5 * cell, yt + 2.0 * cell));
                slots.push((SlotRef::Cont(2), x0 + 6.0 * cell, yt + cell));
            }
            WindowKind::Chest | WindowKind::BigChest => {
                let n = if self.window == WindowKind::BigChest { 54 } else { 27 };
                for i in 0..n {
                    slots.push((SlotRef::Cont(i), x0 + (i % 9) as f32 * cell, yt + (i / 9) as f32 * cell));
                }
            }
            // Distributeur et lanceur : un carre de trois sur trois au milieu.
            WindowKind::Dispenser => {
                for i in 0..9u8 {
                    slots.push((SlotRef::Cont(i), x0 + (3.0 + (i % 3) as f32) * cell, yt + (i / 3) as f32 * cell));
                }
            }
            // Artisan karakuri : la grille de l'etabli, et ce qu'elle donnerait.
            WindowKind::Crafter => {
                for i in 0..9u8 {
                    slots.push((SlotRef::Cont(i), x0 + (1.5 + (i % 3) as f32) * cell, yt + (i / 3) as f32 * cell));
                }
                slots.push((SlotRef::CraftOut, x0 + 6.5 * cell, yt + cell));
            }
            // Tremie : cinq cases en rang.
            WindowKind::Hopper => {
                for i in 0..5u8 {
                    slots.push((SlotRef::Cont(i), x0 + (2.0 + i as f32) * cell, yt + cell));
                }
            }
            WindowKind::Enchant => {
                // L'objet a enchanter, et sous lui le gunjo qui paie.
                slots.push((SlotRef::Craft(0), x0 + 0.5 * cell, yt + 0.3 * cell));
                slots.push((SlotRef::Craft(1), x0 + 0.5 * cell, yt + 1.6 * cell));
            }
            WindowKind::Anvil => {
                slots.push((SlotRef::Craft(0), x0 + cell, yt + 0.2 * cell));
                slots.push((SlotRef::Craft(1), x0 + 3.0 * cell, yt + 0.2 * cell));
            }
            WindowKind::Brewing => {
                // L'alambic : le cristal de braise a gauche, l'ingredient en haut, trois fioles en arc dessous.
                slots.push((SlotRef::Cont(4), x0 + 0.5 * cell, yt));
                slots.push((SlotRef::Cont(3), x0 + 3.5 * cell, yt));
                slots.push((SlotRef::Cont(0), x0 + 2.3 * cell, yt + 1.8 * cell));
                slots.push((SlotRef::Cont(1), x0 + 3.5 * cell, yt + 2.1 * cell));
                slots.push((SlotRef::Cont(2), x0 + 4.7 * cell, yt + 1.8 * cell));
            }
            // Le metier hataori : la banniere et la teinture cote a cote, le katagami dessous ; a droite, ce qui sera
            // tisse. Les motifs proposes tiennent entre les deux (voir `loom_box`).
            WindowKind::Loom => {
                slots.push((SlotRef::Craft(0), x0, yt + 0.3 * cell));
                slots.push((SlotRef::Craft(1), x0 + cell, yt + 0.3 * cell));
                slots.push((SlotRef::Craft(2), x0 + 0.5 * cell, yt + 1.6 * cell));
                slots.push((SlotRef::CraftOut, x0 + 8.0 * cell, yt + 1.9 * cell));
            }
            // L'ishikiri-dai : la pierre a gauche, les coupes proposees au milieu (voir `cut_box`), la piece taillee
            // a droite.
            WindowKind::Stonecutter => {
                slots.push((SlotRef::Craft(0), x0 + 0.4 * cell, yt + cell));
                slots.push((SlotRef::CraftOut, x0 + 7.8 * cell, yt + cell));
            }
            // Le phare tōrō : les pouvoirs a gauche (voir `toro_buttons`), le paiement en bas a droite.
            WindowKind::Beacon => slots.push((SlotRef::Craft(0), x0 + 5.5 * cell, yt + 2.0 * cell)),
            // L'ezu-dai : l'ezu dessine en haut, ce qu'on y ajoute en bas, l'ezu obtenu a droite.
            WindowKind::Cartography => {
                slots.push((SlotRef::Craft(0), x0 + 0.8 * cell, yt + 0.4 * cell));
                slots.push((SlotRef::Craft(1), x0 + 0.8 * cell, yt + 1.9 * cell));
                slots.push((SlotRef::CraftOut, x0 + 6.6 * cell, yt + 1.15 * cell));
            }
            // La kajiba : le gabarit, la piece et le metal en rang, puis la piece forgee.
            WindowKind::Smithing => {
                for k in 0..3u8 {
                    slots.push((SlotRef::Craft(k), x0 + (0.6 + k as f32) * cell, yt + 1.4 * cell));
                }
                slots.push((SlotRef::CraftOut, x0 + 6.2 * cell, yt + 1.4 * cell));
            }
            WindowKind::Grindstone => {
                // Deux cases l'une sur l'autre, la meule, puis le resultat.
                slots.push((SlotRef::Craft(0), x0 + 2.0 * cell, yt + 0.3 * cell));
                slots.push((SlotRef::Craft(1), x0 + 2.0 * cell, yt + 1.6 * cell));
                slots.push((SlotRef::CraftOut, x0 + 6.0 * cell, yt + cell));
            }
            // Le harnachement de l'uma : la selle, et le bajo dessous ; celui de la roba et du raba : la selle, et la
            // malle (cinq colonnes, trois rangees) quand elle est fixee ; celui de la kamoshika : sa parure (case 1)
            // et sa malle (une colonne de trois cases par point de force) ; celui du rakuda : la selle.
            WindowKind::Mount | WindowKind::Pack | WindowKind::Llama | WindowKind::Camel => {
                if self.window != WindowKind::Llama {
                    slots.push((SlotRef::Cont(0), x0, yt));
                }
                if self.window == WindowKind::Mount {
                    slots.push((SlotRef::Cont(1), x0, yt + cell));
                }
                if self.window == WindowKind::Llama && self.cont.len() > 1 {
                    slots.push((SlotRef::Cont(1), x0, yt + cell));
                }
                // Les sacoches de la selle aux deux etriers : neuf cases de plus, a la suite de la malle.
                if self.window != WindowKind::Camel && self.cont.len() > 2 {
                    let n = (self.cont.len() - 2).min(24);
                    let cols = if self.window == WindowKind::Llama || n > 15 { n.div_ceil(3).max(1) } else if self.window == WindowKind::Mount { 3 } else { 5 };
                    let debut = if cols > 5 { 1.0 } else { 4.0 };
                    for i in 0..n as u8 {
                        slots.push((SlotRef::Cont(2 + i), x0 + (debut + (i as usize % cols) as f32) * cell, yt + (i as usize / cols) as f32 * cell));
                    }
                }
            }
            WindowKind::Trade | WindowKind::None => {}
        }
        // Echanges : deux colonnes de cinq offres, a la place de la grille.
        let trades = if self.window == WindowKind::Trade {
            (0..self.trades.len().min(10)).map(|i| (i, x0 + (i / 5) as f32 * 4.5 * cell, yt + (i % 5) as f32 * cell)).collect()
        } else {
            Vec::new()
        };
        let yi = yt + rows * cell + 8.0 * s;
        for i in 9..36u8 {
            let k = i - 9;
            slots.push((SlotRef::Inv(i), x0 + (k % 9) as f32 * cell, yi + (k / 9) as f32 * cell));
        }
        for i in 0..9u8 {
            slots.push((SlotRef::Inv(i), x0 + i as f32 * cell, yi + 3.0 * cell + 4.0 * s));
        }
        let rx = px + pw + 4.0 * s;
        // G13 : le recueil a l'etabli et dans l'inventaire, meme vide (ses onglets et son filtre restent la).
        let book = !creative && matches!(self.window, WindowKind::Table | WindowKind::Inventory | WindowKind::Furnace);
        let oven = self.window == WindowKind::Furnace;
        let mut tabs = Vec::new();
        let mut toggle = None;
        let mut search = None;
        let mut top = py + 18.0 * s;
        if book {
            let n = if oven { shared::recueil::OVEN_TABS.len() } else { shared::recueil::TABS.len() };
            for t in 0..n as u8 {
                tabs.push((t, rx + 6.0 * s + t as f32 * cell, top));
            }
            toggle = Some((rx + 6.0 * s + (RCOLS - 1) as f32 * cell, top));
            top += cell + 4.0 * s;
        }
        if creative {
            let count = if self.op_tab() { shared::creatif::TABS.len() } else { shared::creatif::OPERATOR as usize };
            for t in 0..count as u8 {
                let k = t as usize;
                tabs.push((t, rx + 6.0 * s + (k % RCOLS) as f32 * cell, top + (k / RCOLS) as f32 * cell));
            }
            top += count.div_ceil(RCOLS) as f32 * cell + 3.0 * s;
            if self.creative_tab == shared::creatif::SEARCH {
                search = Some([rx + 6.0 * s, top, RCOLS as f32 * cell, 12.0 * s]);
                top += 15.0 * s;
            }
        }
        let rows = ((py + ph - 6.0 * s - top) / cell).floor().max(1.0) as usize;
        let recipes = recipes
            .iter()
            .skip(self.book_row * RCOLS)
            .take(rows * RCOLS)
            .enumerate()
            .map(|(k, (idx, _))| {
                (*idx, rx + 6.0 * s + (k % RCOLS) as f32 * cell, top + (k / RCOLS) as f32 * cell)
            })
            .collect();
        let palette = if creative {
            self.creative_items()
                .into_iter()
                .skip(self.palette_row * RCOLS)
                .take(rows * RCOLS)
                .enumerate()
                .map(|(k, id)| (id, rx + 6.0 * s + (k % RCOLS) as f32 * cell, top + (k / RCOLS) as f32 * cell))
                .collect()
        } else {
            Vec::new()
        };
        let smelts = if oven {
            self.smelt_list()
                .into_iter()
                .skip(self.book_row * RCOLS)
                .take(rows * RCOLS)
                .enumerate()
                .map(|(k, id)| (id, rx + 6.0 * s + (k % RCOLS) as f32 * cell, top + (k / RCOLS) as f32 * cell))
                .collect()
        } else {
            Vec::new()
        };
        Layout { palette, cell, panel: [px, py, pw, ph], slots, rpanel: [rx, py, rw - 4.0 * s, ph], recipes, top: (x0, yt), trades, tabs, toggle, search, smelts }
    }

    pub(crate) fn slot_stack(&self, r: SlotRef) -> Slot {
        match r {
            SlotRef::Inv(i) => self.inv.get(i as usize).copied().flatten(),
            SlotRef::Armor(i) => self.armor.get(i as usize).copied().flatten(),
            SlotRef::Craft(i) => self.craft.get(i as usize).copied().flatten(),
            // L'artisan montre ce que sa grille donnerait (ses verrous comptent pour du vide).
            SlotRef::CraftOut if self.window == WindowKind::Crafter => {
                let grid: Vec<Slot> = (0..9).map(|i| self.cont.get(i).copied().flatten().filter(|s| s.id != items::LOCKED_SLOT)).collect();
                craft::result_at(&grid, false, None)
            }
            SlotRef::CraftOut => self.craft_out,
            SlotRef::Cont(i) => self.cont.get(i as usize).copied().flatten(),
            SlotRef::Offhand => self.offhand,
        }
    }

    /// Place des offres de l'autel : x, y de la premiere, largeur et hauteur de chacune.
    fn offer_box(l: &Layout, s: f32) -> [f32; 4] {
        let [px, py, pw, _] = l.panel;
        [px + 8.0 * s + 2.0 * l.cell, py + 18.0 * s, pw - 16.0 * s - 2.0 * l.cell, l.cell - 2.0 * s]
    }

    /// Place du bouton de l'enclume.
    fn forge_box(l: &Layout, s: f32) -> [f32; 4] {
        let [px, py, _, _] = l.panel;
        [px + 8.0 * s + 5.0 * l.cell, py + 18.0 * s + 0.2 * l.cell, 3.5 * l.cell, l.cell]
    }

    /// Les motifs du metier : x, y du premier bouton, largeur et hauteur de chacun (huit par rangee).
    fn loom_box(l: &Layout, s: f32) -> [f32; 4] {
        let [px, py, _, _] = l.panel;
        [px + 8.0 * s + 2.35 * l.cell, py + 19.0 * s, 10.0 * s, 13.0 * s]
    }

    /// Les boutons du phare tōrō : (rang, [x, y, largeur, hauteur]). De 0 a 4 les effets premiers, un etage de la
    /// pyramide par rangee ; 5 la regeneration, 6 l'effet premier renforce (au quatrieme etage) ; 7 valider,
    /// 8 renoncer.
    fn toro_buttons(l: &Layout, s: f32) -> Vec<(u8, [f32; 4])> {
        let [px, py, _, _] = l.panel;
        let (x0, yt, c) = (px + 8.0 * s, py + 18.0 * s, l.cell);
        let b = c - 2.0 * s;
        let mut v = Vec::new();
        for (r, row) in [&[0u8, 1][..], &[2, 3], &[4]].iter().enumerate() {
            for (k, i) in row.iter().enumerate() {
                v.push((*i, [x0 + (0.9 + k as f32 * 1.05) * c, yt + r as f32 * c, b, b]));
            }
        }
        v.push((5, [x0 + 4.4 * c, yt, b, b]));
        v.push((6, [x0 + 5.45 * c, yt, b, b]));
        v.push((7, [x0 + 6.75 * c, yt + 2.0 * c, b, b]));
        v.push((8, [x0 + 7.8 * c, yt + 2.0 * c, b, b]));
        v
    }

    /// Le bouton du phare sous la souris.
    fn toro_hover(inp: &Input, l: &Layout, s: f32) -> Option<u8> {
        Self::toro_buttons(l, s).into_iter().find(|(_, [x, y, w, h])| inp.mouse.0 >= *x && inp.mouse.0 < x + w && inp.mouse.1 >= *y && inp.mouse.1 < y + h).map(|(i, _)| i)
    }

    /// Le choix peut-il etre paye ? Un paiement dans la case, un effet premier que permet la pyramide.
    fn toro_ready(&self) -> bool {
        self.craft.first().copied().flatten().is_some() && shared::toro::valid(self.toro.0, self.toro_pick.0, self.toro_pick.1)
    }

    /// Les coupes de la tailleuse : x, y de la premiere, largeur et hauteur de chacune (six par rangee).
    fn cut_box(l: &Layout, s: f32) -> [f32; 4] {
        let [px, py, _, _] = l.panel;
        [px + 8.0 * s + 1.7 * l.cell, py + 19.0 * s, 0.95 * l.cell, 0.95 * l.cell]
    }

    /// Les coupes que propose la tailleuse pour la pierre posee.
    fn cuts(&self) -> Vec<(items::Id, u8)> {
        self.craft.first().copied().flatten().map(|st| shared::ishikiri::cuts(st.id)).unwrap_or_default()
    }

    /// La coupe sous la souris (son rang).
    fn cut_hover(&self, inp: &Input, l: &Layout, s: f32) -> Option<u8> {
        let [x, y, bw, bh] = Self::cut_box(l, s);
        (0..self.cuts().len()).find(|k| {
            let (bx, by) = (x + (k % 6) as f32 * bw, y + (k / 6) as f32 * bh);
            inp.mouse.0 >= bx && inp.mouse.0 < bx + bw && inp.mouse.1 >= by && inp.mouse.1 < by + bh
        }).map(|k| k as u8)
    }

    /// Les motifs que le metier propose, tant qu'il a une banniere (qui n'en porte pas deja six) et une teinture.
    fn loom_patterns(&self) -> Vec<u8> {
        let slot = |k: usize| self.craft.get(k).copied().flatten();
        let ready = slot(0).is_some_and(|st| shared::nobori::banner(st.id).is_some() && shared::nobori::count(st.art) < shared::nobori::MAX_LAYERS)
            && slot(1).is_some_and(|st| shared::dyes::dye_color(st.id).is_some());
        if ready {
            shared::nobori::selectable(slot(2))
        } else {
            Vec::new()
        }
    }

    /// Le motif du metier sous la souris.
    fn loom_hover(&self, inp: &Input, l: &Layout, s: f32) -> Option<u8> {
        let [x, y, bw, bh] = Self::loom_box(l, s);
        self.loom_patterns().into_iter().enumerate().find(|(k, _)| {
            let (bx, by) = (x + (k % 8) as f32 * bw, y + (k / 8) as f32 * bh);
            inp.mouse.0 >= bx && inp.mouse.0 < bx + bw && inp.mouse.1 >= by && inp.mouse.1 < by + bh
        }).map(|(_, p)| p)
    }

    /// A-t-on le niveau demande ? (En creatif, tout est offert.)
    fn pays(&self, levels: u32) -> bool {
        self.mode == shared::rules::CREATIVE || self.xp_level >= levels
    }

    /// Peut-on accepter l'offre `i` de l'autel : le niveau affiche, et un gunjo par rang.
    fn can_enchant(&self, i: usize) -> bool {
        let gunjo = self.craft.get(1).copied().flatten().filter(|st| st.id == items::GUNJO).map_or(0, |st| st.n as usize);
        self.offers.get(i).is_some_and(|o| self.pays(o.cost as u32) && (self.mode == shared::rules::CREATIVE || gunjo > i))
    }

    /// Ce que donnerait l'enclume (l'objet et son prix en niveaux), comme le serveur le calcule.
    fn forge(&self) -> Option<shared::ench::Forged> {
        let left = self.craft.first().copied().flatten();
        // G7 : le nom du champ (voir `nafuda::rename`).
        let rename = left.and_then(|l| shared::nafuda::rename(&self.anvil_field, l.name, &crate::kinchaku::label(&l)));
        shared::ench::anvil_named(left, self.craft.get(1).copied().flatten(), self.mode == shared::rules::CREATIVE, rename)
    }

    /// Le champ du nom, en haut de l'enclume : x, y, largeur, hauteur.
    fn anvil_field_box(l: &Layout, s: f32) -> [f32; 4] {
        let [px, py, pw, _] = l.panel;
        let x = px + 8.0 * s + 2.6 * l.cell;
        [x, py + 3.0 * s, px + pw - 8.0 * s - x, 12.0 * s]
    }

    fn forge_cost(&self) -> Option<u32> {
        self.forge().map(|f| f.cost)
    }

    /// G16 : la souris est-elle hors de la fenetre (et du recueil ou de la palette a cote) ? Les fenetres qui dessinent
    /// des boutons en dehors de leurs cases ne jettent rien.
    pub(crate) fn outside(&self, l: &Layout, m: (f32, f32)) -> bool {
        let inbox = |b: [f32; 4]| b[2] > 0.0 && m.0 >= b[0] && m.0 < b[0] + b[2] && m.1 >= b[1] && m.1 < b[1] + b[3];
        let busy = matches!(self.window, WindowKind::None | WindowKind::Beacon | WindowKind::Loom | WindowKind::Stonecutter | WindowKind::Enchant | WindowKind::Anvil | WindowKind::Trade);
        !busy && !inbox(l.panel) && !inbox(l.rpanel)
    }

    /// La case sous la souris, dans la fenetre ouverte.
    pub(crate) fn hovered_slot(&self, inp: &Input, w: f32, h: f32, s: f32) -> Option<SlotRef> {
        let l = self.layout(w, h, s);
        l.slots.iter().find(|(_, x, y)| inside(inp.mouse, *x, *y, l.cell)).map(|(r, _, _)| *r)
    }

    /// Clic dans une fenetre ouverte : case d'inventaire ou recette. `button` : 0 gauche, 1 droit, 2 molette.
    pub fn ui_click(&mut self, inp: &Input, w: f32, h: f32, s: f32, button: u8) {
        let l = self.layout(w, h, s);
        let right = button == 1;
        if let Some(slot) = self.hovered_slot(inp, w, h, s) {
            // Vague 5 : une case qu'une extension verrouille (Objets verrouilles) ne se prend pas.
            if self.ext_locked(slot) {
                return;
            }
            let creative = self.mode == shared::rules::CREATIVE;
            // Clic molette : en creatif, une pile pleine sur le curseur vide, ou la pile qu'on glisse.
            if button == 2 {
                if creative && self.cursor.is_none() {
                    self.net.send(ClientMsg::CloneSlot { slot });
                } else if creative {
                    self.drag = Some((2, vec![slot]));
                }
                return;
            }
            // Double-clic du bouton gauche, le curseur plein : il rassemble ce qui lui ressemble.
            // Rassembler prendrait aussi dans les cases verrouillees : pas tant qu'une extension en tient.
            let double = button == 0 && !inp.shift() && self.cursor.is_some() && !self.ext_any_locked() && self.last_click.is_some_and(|(r, t)| r == slot && self.clock - t < 0.25);
            self.last_click = if double { None } else { Some((slot, self.clock)) };
            if double {
                self.drag = None;
                crate::audio::play("case", 0.5);
                self.net.send(ClientMsg::Collect { slot });
                return;
            }
            // Le curseur plein : on attend de voir si la pile glisse sur d'autres cases.
            if self.cursor.is_some() && !inp.shift() && slot != SlotRef::CraftOut {
                self.drag = Some((button, vec![slot]));
                return;
            }
            crate::audio::play("case", 0.5);
            self.net.send(ClientMsg::Click { slot, right, shift: inp.shift() });
        } else if self.cursor.is_some() && button != 2 && self.outside(&l, inp.mouse) {
            // G16 : un clic hors de la fenetre jette la pile du curseur : toute au clic gauche, une au clic droit.
            self.net.send(ClientMsg::ThrowCursor { all: button == 0 });
        } else if let Some((t, _, _)) = l.tabs.iter().find(|(_, x, y)| inside(inp.mouse, *x, *y, l.cell)) {
            crate::audio::play("case", 0.5);
            if self.window == WindowKind::Inventory && self.mode == shared::rules::CREATIVE {
                (self.creative_tab, self.palette_row) = (*t, 0);
                // G24 : les barres gardees se lisent une fois, puis restent en memoire.
                if *t == shared::creatif::BARS {
                    let _ = self.bars();
                }
            } else {
                (self.book_tab, self.book_row) = (*t, 0);
            }
        } else if l.toggle.is_some_and(|(x, y)| inside(inp.mouse, x, y, l.cell)) {
            crate::audio::play("case", 0.5);
            (self.book_craftable, self.book_row) = (!self.book_craftable, 0);
        } else if let Some((k, (id, _, _))) = l.palette.iter().enumerate().find(|(_, (_, x, y))| inside(inp.mouse, *x, *y, l.cell)) {
            // Curseur vide : on prend une pile de l'objet. Curseur plein : on le jette.
            crate::audio::play("case", 0.5);
            if self.creative_tab == shared::creatif::BARS {
                // G24 : la pile gardee telle quelle (nombre, nom, enchantements).
                let stack = self.saved_bars().iter().flatten().nth(self.palette_row * RCOLS + k).copied().flatten();
                self.net.send(ClientMsg::CreativeCursor { stack: if self.cursor.is_some() { None } else { stack } });
            } else {
                self.net.send(ClientMsg::Pick { id: if self.cursor.is_some() { 0 } else { *id } });
            }
        } else if let Some((id, _, _)) = l.smelts.iter().find(|(_, x, y)| inside(inp.mouse, *x, *y, l.cell)) {
            crate::audio::play("case", 0.5);
            self.net.send(ClientMsg::FillFurnace { input: *id, all: inp.shift() });
        } else if let Some((idx, _, _)) = l.recipes.iter().find(|(_, x, y)| inside(inp.mouse, *x, *y, l.cell)) {
            // G13 : la grille se remplit (Maj : autant que possible) ; s'il manque de quoi, la recette se dessine en
            // filigrane dans la grille vide.
            crate::audio::play("case", 0.5);
            let ok = craft::recipes().get(*idx).is_some_and(|r| craft::can_craft(r, &self.craft_pool()));
            self.ghost = (!ok).then_some(*idx);
            self.net.send(ClientMsg::FillGrid { recipe: *idx as shared::items::Id, all: inp.shift() });
        } else if let Some((idx, _, _)) = l.trades.iter().find(|(_, x, y)| inp.mouse.0 >= *x && inp.mouse.0 < x + 4.0 * l.cell && inp.mouse.1 >= *y && inp.mouse.1 < y + l.cell) {
            crate::audio::play("pieces", 0.7);
            self.net.send(ClientMsg::Trade { index: *idx as u8 });
        } else if self.window == WindowKind::Enchant {
            // Les trois offres de l'autel, a droite des cases.
            let [x, y, bw, bh] = Self::offer_box(&l, s);
            for i in 0..self.offers.len().min(3) {
                let oy = y + i as f32 * (bh + 2.0 * s);
                if inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= oy && inp.mouse.1 < oy + bh && self.can_enchant(i) {
                    self.net.send(ClientMsg::Enchant { index: i as u8 });
                }
            }
        } else if self.window == WindowKind::Anvil {
            let [x, y, bw, bh] = Self::forge_box(&l, s);
            if inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= y && inp.mouse.1 < y + bh && self.forge_cost().is_some_and(|c| self.pays(c)) {
                self.net.send(ClientMsg::Forge);
            }
        } else if self.window == WindowKind::Loom {
            // Un motif du metier : le serveur le retient, et montre ce qui sera tisse.
            if let Some(pattern) = self.loom_hover(inp, &l, s) {
                crate::audio::play("case", 0.5);
                self.net.send(ClientMsg::Loom { pattern });
            }
        } else if self.window == WindowKind::Beacon {
            // Les pouvoirs du phare : choisis ici, payes et envoyes par le bouton valider (BeaconScreen).
            use shared::toro;
            let levels = self.toro.0;
            let Some(i) = Self::toro_hover(inp, &l, s) else { return };
            match i {
                0..=4 if toro::PRIMARY_LEVEL[i as usize] <= levels => self.toro_pick.0 = Some(toro::PRIMARY[i as usize]),
                5 if levels >= toro::MAX => self.toro_pick.1 = toro::REGEN,
                6 if levels >= toro::MAX && self.toro_pick.0.is_some() => self.toro_pick.1 = toro::DOUBLE,
                7 if self.toro_ready() => self.net.send(ClientMsg::Toro { primary: self.toro_pick.0, secondary: self.toro_pick.1 }),
                8 => self.net.send(ClientMsg::CloseWindow),
                _ => return,
            }
            crate::audio::play("case", 0.5);
        } else if self.window == WindowKind::Stonecutter {
            // Une coupe de la tailleuse : le serveur la retient, et montre la piece taillee.
            if let Some(recipe) = self.cut_hover(inp, &l, s) {
                crate::audio::play("case", 0.5);
                self.net.send(ClientMsg::Cut { recipe });
            }
        }
    }

    /// La pile qu'on glisse : elle passe sur des cases tant que le bouton reste enfonce ; au lacher, une seule
    /// case vaut un clic, plusieurs se partagent la pile.
    pub fn ui_drag(&mut self, inp: &Input, w: f32, h: f32, s: f32) {
        let Some((mode, _)) = self.drag else { return };
        let held = match mode {
            0 => inp.lmb,
            1 => inp.rmb,
            _ => inp.mmb,
        };
        if held {
            if let Some(slot) = self.hovered_slot(inp, w, h, s).filter(|r| *r != SlotRef::CraftOut && !self.ext_locked(*r)) {
                if let Some((_, v)) = self.drag.as_mut().filter(|(_, v)| !v.contains(&slot)) {
                    v.push(slot);
                }
            }
            return;
        }
        let Some((mode, slots)) = self.drag.take() else { return };
        crate::audio::play("case", 0.5);
        match (slots.len(), mode) {
            (1, 2) => {}
            (1, _) => self.net.send(ClientMsg::Click { slot: slots[0], right: mode == 1, shift: false }),
            _ => self.net.send(ClientMsg::Spread { slots, mode }),
        }
    }

    /// Les touches dans une fenetre, sur la case survolee : 1 a 9 l'echangent avec la barre rapide, la
    /// touche des mains avec la main gauche, la touche pour jeter la jette (Ctrl : toute la pile).
    pub fn ui_keys(&mut self, inp: &Input, w: f32, h: f32, s: f32) {
        use crate::controls::Act;
        let Some(slot) = self.hovered_slot(inp, w, h, s) else { return };
        if self.ext_locked(slot) {
            return;
        }
        for k in &inp.pressed {
            let msg = if let Some(i) = self.keys.slot_of(*k).filter(|i| !self.ext_locked(SlotRef::Inv(*i as u8))) {
                ClientMsg::SlotKey { slot, key: i as u8 }
            } else if *k == self.keys.key(Act::SwapHands) {
                ClientMsg::SlotKey { slot, key: shared::proto::KEY_OFFHAND }
            } else if *k == self.keys.key(Act::Drop) && self.cursor.is_none() {
                ClientMsg::ThrowSlot { slot, all: inp.ctrl() }
            } else {
                continue;
            };
            crate::audio::play("case", 0.5);
            self.net.send(msg);
        }
    }

    /// Le personnage en volume dans l'inventaire : il porte sa tenue, respire, et suit la souris du regard.
    #[allow(clippy::too_many_arguments)]
    fn draw_doll(&self, ui: &mut Ui, inp: &Input, models: &[Model], x: f32, y: f32, w: f32, h: f32, s: f32) {
        ui.bevel(x, y, w, h, s, [0.04, 0.05, 0.11, 1.0], PANEL_DARK, PANEL_LIGHT);
        let Some(model) = models.get(crate::models::PLAYER) else { return };
        let (cx, feet) = (x + w / 2.0, y + h - 5.0 * s);
        let scale = (h - 10.0 * s) / 2.3;
        // Il se tourne vers le curseur, et leve ou baisse un peu la tete avec lui.
        let yaw = ((inp.mouse.0 - cx) / (w * 1.6)).clamp(-1.0, 1.0) * 0.95;
        let pitch = ((inp.mouse.1 - (feet - 1.7 * scale)) / (h * 1.6)).clamp(-1.0, 1.0) * 0.3;
        let view = Mat3::from_rotation_x(0.12 + pitch) * Mat3::from_rotation_y(yaw);
        // Au repos, les bras se balancent a peine : il respire.
        let walk = (self.clock * 1.7).sin() * 0.14;
        let gear = [0, 1, 2, 3].map(|i| self.armor.get(i).copied().flatten().map_or(0, |st| st.id));

        // Faces visibles de toutes les boites, a trier de la plus lointaine a la plus proche.
        let mut faces: Vec<(f32, [[f32; 2]; 4], [[f32; 2]; 4], [f32; 4])> = Vec::new();
        let white = Ui::white();
        let mut add = |center: Vec3, q: Quat, half: Vec3, uv: Option<&[[f32; 4]; 6]>, col: [f32; 3]| {
            for (f, (n, corners)) in crate::mesh::FACES.iter().enumerate() {
                let normal = view * (q * Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32));
                if normal.z <= 0.01 {
                    continue;
                }
                let shade = crate::mesh::SHADE[f] as f32 / 255.0;
                let (mut pts, mut uvs, mut depth) = ([[0.0; 2]; 4], [[0.0; 2]; 4], 0.0);
                for k in 0..4 {
                    let v = view * (center + q * ((Vec3::from(corners[k]) * 2.0 - Vec3::ONE) * half));
                    pts[k] = [cx + v.x * scale, feet - v.y * scale];
                    depth += v.z / 4.0;
                    let [a, b] = crate::mesh::UVS[k];
                    uvs[k] = uv.map_or(white, |r| [r[f][0] + a * (r[f][2] - r[f][0]), r[f][1] + b * (r[f][3] - r[f][1])]);
                }
                faces.push((depth, pts, uvs, [col[0] * shade, col[1] * shade, col[2] * shade, 1.0]));
            }
        };
        for p in model.parts.iter().filter(|p| p.plain()) {
            let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
            if p.leg != 0 {
                q = Quat::from_rotation_x(walk.sin() * 0.6 * p.leg as f32) * q;
            }
            add(p.pivot + q * (p.c - p.pivot), q, p.h, Some(&p.uv), [1.0; 3]);
        }
        let trims = [0, 1, 2, 3].map(|i| shared::makie::code(self.armor.get(i).copied().flatten()));
        let tints = [0, 1, 2, 3].map(|i| shared::somekawa::code(self.armor.get(i).copied().flatten()));
        crate::gear_boxes(walk, false, gear, trims, tints, &mut |center, q, half, col| {
            add(center, q, half, None, [col[0] as f32 / 255.0, col[1] as f32 / 255.0, col[2] as f32 / 255.0]);
        });
        faces.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, pts, uvs, col) in faces {
            ui.quad4(pts, uvs, [col; 4]);
        }
    }

    fn draw_window(&self, ui: &mut Ui, inp: &Input, models: &[Model], s: f32) {
        let (w, h) = (ui.w, ui.h);
        let l = self.layout(w, h, s);
        let cell = l.cell;
        ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.02, 0.55]);
        let [px, py, pw, ph] = l.panel;
        ui.bevel(px, py, pw, ph, s, PANEL, PANEL_LIGHT, PANEL_DARK);
        let nom_machine = items::name(self.oven as items::Id);
        let title = match self.window {
            WindowKind::Inventory => "Inventaire",
            WindowKind::Table => "Établi",
            WindowKind::Furnace if shared::apport::machine_de(self.oven) => nom_machine.as_str(),
            WindowKind::Furnace => "Four",
            WindowKind::Chest => "Coffre",
            WindowKind::BigChest => "Grand tansu",
            WindowKind::Dispenser => "Karakuri",
            WindowKind::Hopper => "Trémie",
            WindowKind::Crafter => "Artisan karakuri",
            WindowKind::Trade => &self.trade_title,
            WindowKind::Enchant => "Autel d'enchantement",
            WindowKind::Anvil => "Enclume",
            WindowKind::Grindstone => "Meule toishi",
            WindowKind::Loom => "Métier hataori",
            WindowKind::Stonecutter => "Ishikiri-dai",
            WindowKind::Smithing => "Kajiba",
            WindowKind::Cartography => "Ezu-dai",
            WindowKind::Beacon => "Phare tōrō",
            WindowKind::Brewing => "Alambic yakuen",
            WindowKind::Mount | WindowKind::Pack | WindowKind::Llama | WindowKind::Camel => "Harnachement",
            WindowKind::None => "",
        };
        ui.text(px + 8.0 * s, py + 6.0 * s, s, title, [1.0, 0.9, 0.6, 1.0]);

        *self.ext_slots.borrow_mut() = l.slots.iter().map(|(r, x, y)| (*r, *x, *y, cell)).collect();
        let mut tip: Vec<String> = Vec::new();
        // G46 : la couleur de la premiere ligne, celle du nom (sa rarete).
        let mut tip_col = WHITE;
        for (r, x, y) in &l.slots {
            let hover = inside(inp.mouse, *x, *y, cell);
            if hover {
                self.ext_hover.set(Some((*r, *x, *y, cell)));
            }
            slot(ui, x + s, y + s, cell - 2.0 * s, s, hover);
            if let Some(st) = self.slot_stack(*r) {
                ui.item(x + s, y + s, cell - 2.0 * s, &st);
                if !st.ench.is_empty() {
                    // Un objet enchante luit.
                    let glow = self.glint(x * 0.05);
                    ui.rect(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, [0.66, 0.36, 1.0, glow]);
                }
                if hover && self.cursor.is_none() {
                    let first = tip.len();
                    tip_col = rarity_color(items::rarity_of(&st));
                    match shared::potion::of(&st) {
                        // Une fiole : son remede, et chaque effet avec sa duree (un quart pour la brume, un
                        // huitieme pour une ya enduite).
                        Some(p) => {
                            tip.push(shared::potion::name(st.id, p));
                            let div = match st.id {
                                items::LINGERING_POTION => 4,
                                items::TIPPED_ARROW => 8,
                                _ => 1,
                            };
                            for e in shared::potion::divided(p, div) {
                                let d = &shared::effects::DEFS[e.kind as usize];
                                let lvl = if e.amp > 0 { format!(" {}", shared::ench::roman(e.amp + 1)) } else { String::new() };
                                if d.instant {
                                    tip.push(format!("  {}{lvl}", d.name));
                                } else {
                                    let secs = e.ticks / 20;
                                    tip.push(format!("  {}{lvl} ({}:{:02})", d.name, secs / 60, secs % 60));
                                }
                            }
                            if p == shared::potion::MUNDANE || p == shared::potion::THICK || p == shared::potion::AWKWARD || p == shared::potion::WATER {
                                tip.push("  Sans effet".to_string());
                            }
                        }
                        // Un seau de nettaigyo : sa robe.
                        None if st.id == items::NETTAIGYO_BUCKET && st.art > 0 => {
                            tip.push(items::label(&st));
                            tip.push(format!("  {}", shared::nettaigyo::describe((st.art - 1) as u16)));
                        }
                        // Un horagai : son air.
                        None if st.id == items::HORAGAI => {
                            tip.push(items::label(&st));
                            tip.push(format!("  {}", items::HORAGAI_TUNES[(st.art as usize).min(7)]));
                        }
                        // Un soshi : son titre, son auteur et sa generation.
                        None if st.id == items::WRITTEN_BOOK => {
                            let key = shared::soshi::content(st.art);
                            match self.book_titles.get(&key) {
                                Some((title, author)) => {
                                    tip.push(title.clone());
                                    tip.push(format!("  par {author}"));
                                }
                                None => tip.push(items::label(&st)),
                            }
                            tip.push(format!("  {}", shared::soshi::GENERATIONS[shared::soshi::generation(st.art) as usize]));
                        }
                        // Un ezu dessine : son echelle, s'il est fige (comme l'info-bulle d'une carte).
                        None if st.id == items::EZU => {
                            tip.push(items::label(&st));
                            if let Some((scale, locked, lieu)) = crate::ezu::info(st.art as u32) {
                                tip.push(format!("  Échelle 1:{} ({scale}/4)", 1 << scale));
                                if let Some([la, lo]) = lieu {
                                    tip.push(format!("  {}", shared::planete::globe::ecrit(la, lo)));
                                }
                                if locked {
                                    tip.push("  Figé".to_string());
                                }
                            }
                        }
                        None => tip.push(crate::kinchaku::label(&st)),
                    }
                    // G7 : le nom donne a l'enclume prend la place du nom de son genre ; une bourse dit ce qu'elle tient.
                    if let (Some(n), Some(line)) = (crate::kinchaku::given(&st), tip.get_mut(first)) {
                        *line = n;
                    }
                    tip.extend(crate::kinchaku::lines(&st, self.bag_sel.filter(|(b, _)| b == r).map(|(_, k)| k)));
                    tip.extend(crate::kinchaku::box_lines(&st));
                    tip.extend(crate::kinchaku::matiere_lines(&st));
                    // Les jumeaux (telegraphe, malle) disent de quelle paire ils sont ; le bento, ce qu'il y reste.
                    if matches!(st.id, shared::apport::TELEGRAPHE_PORTAILS | shared::apport::MALLE_JUMELLE) && st.art != 0 {
                        tip.push(crate::redire(shared::usa::dits::dit("  Paire n° {}", &[&st.art.to_string()])));
                    }
                    if st.id == shared::apport::BENTO_VOYAGEUR {
                        tip.push(crate::redire(shared::usa::dits::dit("  Repas restants : {}", &[&(3 - st.art.min(2)).to_string()])));
                    }
                    // G99 : les composants libres de l'objet, et ceux qu'il cache de son info-bulle (tooltip_display).
                    let rights = crate::kinchaku::rights(&st).unwrap_or_default();
                    if !rights.hides("enchantments") {
                        tip.extend(st.ench.list().into_iter().map(|(e, l)| format!("  {}", shared::ench::label(e, l))));
                    }
                    // Un gabarit maki-e, une piece garnie : a quoi il sert, son motif et sa matiere.
                    tip.extend(shared::makie::lines(&st).into_iter().map(|l| format!("  {l}")));
                    // Le cuir teint le dit (DyedItemColor : « Dyed »).
                    if shared::somekawa::color(&st).is_some() && !rights.hides("dyed_color") {
                        tip.push("  Teint".to_string());
                    }
                    // Une fusee ou une etoile de hanabi : sa duree de vol, ses etoiles.
                    tip.extend(shared::hanabi::lines(&st).into_iter().map(|l| format!("  {l}")));
                    // Un dokyu bande : son trait.
                    if let Some((bolt, n)) = items::dokyu_loaded(&st) {
                        tip.push(format!("  Bandé : {}{}", items::label(&bolt).to_lowercase(), if n > 1 { " ×3" } else { "" }));
                    }
                    // Une graine : ou elle aime pousser.
                    tip.extend(shared::usa::cultures::conseil(st.id).map(|c| format!("  {c}")));
                    // Une banniere, ou le bouclier qu'elle pare : ses motifs, du premier tisse au dernier.
                    if shared::nobori::banner(st.id).is_some() || st.id == items::SHIELD {
                        tip.extend(shared::nobori::lines(st.art).into_iter().map(|line| format!("  {line}")));
                    }
                    // G99 : le lore (violet), puis les modificateurs d'attributs par place : ceux de l'objet, ou les siens
                    // propres (ItemAttributeModifiers.addToTooltip).
                    if !rights.hides("lore") {
                        tip.extend(rights.lore.iter().map(|l| format!("§5{l}")));
                    }
                    if !rights.hides("attribute_modifiers") {
                        let list = if rights.attributes.is_empty() { shared::aventure::default_attrs(st.id) } else { rights.attributes.clone() };
                        tip.extend(shared::aventure::attr_lines(&list));
                    }
                    // G16 : F3 + H : l'usure et l'identifiant de l'objet (advancedItemTooltips).
                    if self.adv_tips {
                        let max = items::max_dur(st.id);
                        if max > 0 {
                            tip.push(format!("Durabilité : {} / {max}", st.dur));
                        }
                        let key = items::place_block(st.id).and_then(shared::props::key).map(str::to_string).unwrap_or_else(|| shared::commands::plain(&items::name(st.id)).replace(' ', "_"));
                        tip.push(format!("epicube:{key} (n° {})", st.id));
                    }
                    // Les lignes des extensions (`OnTooltip`).
                    tip.extend(self.ext_tooltip(*r));
                    // Une info-bulle cachee toute entiere ne se montre pas.
                    if rights.hide_tooltip {
                        tip.truncate(first);
                    }
                }
            } else if let SlotRef::Armor(i) = r {
                // Case d'equipement vide : la silhouette de la piece attendue.
                ui.icon(x + s, y + s, cell - 2.0 * s, items::armor_id(*i, 2), [0.0, 0.0, 0.0, 0.28]);
            } else if *r == SlotRef::Offhand {
                // La main gauche vide : la silhouette d'un bouclier.
                ui.icon(x + s, y + s, cell - 2.0 * s, items::SHIELD, [0.0, 0.0, 0.0, 0.28]);
            } else if let (WindowKind::Cartography, SlotRef::Craft(k)) = (self.window, r) {
                // Les cases vides de l'ezu-dai : un ezu dessine, un washi.
                let ghost = [items::EZU, items::WASHI];
                if let Some(id) = ghost.get(*k as usize) {
                    ui.icon(x + s, y + s, cell - 2.0 * s, *id, [0.0, 0.0, 0.0, 0.28]);
                }
            } else if let (WindowKind::Smithing, SlotRef::Craft(k)) = (self.window, r) {
                // Les cases vides de la kajiba : le gabarit, une piece de diamant, le lingot.
                let ghost = [items::TAMA_GABARIT, items::tool_id(items::SWORD, 3), items::TAMAHAGANE];
                if let Some(id) = ghost.get(*k as usize) {
                    ui.icon(x + s, y + s, cell - 2.0 * s, *id, [0.0, 0.0, 0.0, 0.28]);
                }
            } else if let (WindowKind::Loom, SlotRef::Craft(k)) = (self.window, r) {
                // Les cases vides du metier : la silhouette de ce qu'elles attendent.
                let ghost = [shared::dyes::banner(shared::dyes::WHITE), shared::dyes::dye(shared::dyes::WHITE), items::KATAGAMI];
                if let Some(id) = ghost.get(*k as usize) {
                    ui.icon(x + s, y + s, cell - 2.0 * s, *id, [0.0, 0.0, 0.0, 0.28]);
                }
            }
            // La pile qu'on glisse : les cases qu'elle va remplir s'eclairent.
            if self.drag.as_ref().is_some_and(|(_, v)| v.len() > 1 && v.contains(r)) {
                ui.rect(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, [1.0, 1.0, 1.0, 0.25]);
            }
        }

        // Offres du villageois : ce qu'il demande (un ou deux articles), une fleche, ce qu'il donne. Vert si l'on a
        // de quoi payer ; le prix d'origine barre s'il a change ; une croix rouge si l'offre est epuisee.
        for (idx, x, y) in &l.trades {
            let o = self.trades[*idx];
            let (cost, out) = (o.cost, o.out);
            let ok = !o.sold_out && items::count(&self.inv, cost.id) >= cost.n as u32 && o.cost2.is_none_or(|b| items::count(&self.inv, b.id) >= b.n as u32);
            let hover = inp.mouse.0 >= *x && inp.mouse.0 < x + 4.0 * cell && inp.mouse.1 >= *y && inp.mouse.1 < y + cell;
            let bg = match (ok, hover) {
                (true, true) => [0.30, 0.66, 0.38, 1.0],
                (true, false) => [0.20, 0.44, 0.26, 1.0],
                (false, true) => SLOT_HOT,
                (false, false) => SLOT,
            };
            ui.bevel(x + s, y + s, 4.0 * cell - 2.0 * s, cell - 2.0 * s, s, bg, PANEL_DARK, PANEL_LIGHT);
            ui.item(x + 2.0 * s, y + s, cell - 2.0 * s, &cost);
            if let Some(b) = o.cost2 {
                ui.item(x + 0.95 * cell, y + s, cell - 2.0 * s, &b);
            }
            if o.base != cost.n {
                // Le prix d'origine, barre de rouge, au coin de la case.
                let t = format!("{}", o.base);
                ui.text(x + 2.0 * s, y + 0.5 * s, s * 0.6, &t, [0.85, 0.85, 0.85, 1.0]);
                ui.rect(x + 1.5 * s, y + 2.6 * s, t.len() as f32 * 4.0 * s, 0.8 * s, [0.9, 0.2, 0.2, 1.0]);
            }
            ui.text(x + 1.95 * cell, y + 5.0 * s, s, "=>", WHITE);
            ui.item(x + 2.9 * cell, y + s, cell - 2.0 * s, &out);
            if o.sold_out {
                ui.text(x + 1.95 * cell, y + 5.0 * s, s, "X", [0.95, 0.2, 0.2, 1.0]);
            }
            if hover {
                tip.push(format!("{} x{}", items::name(out.id), out.n));
                tip.push(format!("  contre {} {} ({})", cost.n, items::name(cost.id), items::count(&self.inv, cost.id)));
                if let Some(b) = o.cost2 {
                    tip.push(format!("  et {} {} ({})", b.n, items::name(b.id), items::count(&self.inv, b.id)));
                }
                if o.sold_out {
                    tip.push(if self.trade_level > 0 { "  Épuisée : il se réassortit à son poste" } else { "  Épuisée" }.to_string());
                }
            }
        }
        // Le niveau du villageois : sa barre d'experience, sous ses offres.
        if self.window == WindowKind::Trade && self.trade_level > 0 {
            let (x0, yt) = l.top;
            let [xp, lo, hi] = self.trade_xp;
            let k = if hi > lo { ((xp.saturating_sub(lo)) as f32 / (hi - lo) as f32).clamp(0.0, 1.0) } else { 1.0 };
            let by = yt + 5.0 * cell + 2.0 * s;
            ui.rect(x0, by, 9.0 * cell - 2.0 * s, 3.0 * s, PANEL_DARK);
            ui.rect(x0, by, (9.0 * cell - 2.0 * s) * k, 3.0 * s, [0.45, 0.85, 0.35, 1.0]);
        }

        let (x0, yt) = l.top;
        match self.window {
            WindowKind::Inventory | WindowKind::Table => {
                let table = self.window == WindowKind::Table;
                let (ax, ay) = if table { (x0 + 5.0 * cell, yt + cell) } else { (x0 + 6.6 * cell, yt + 1.5 * cell) };
                ui.text(ax, ay + 5.0 * s, s, "=>", WHITE);
                if !table {
                    self.draw_doll(ui, inp, models, x0 + cell + 2.0 * s, yt + s, 3.0 * cell - 2.0 * s, 4.0 * cell - 2.0 * s, s);
                }
            }
            WindowKind::Enchant => {
                let [x, y, bw, bh] = Self::offer_box(&l, s);
                if self.offers.is_empty() {
                    let note = if self.craft.first().copied().flatten().is_some_and(|st| !st.ench.is_empty()) { "Déjà enchanté" } else { "Posez un objet" };
                    ui.text(x + 4.0 * s, y + 6.0 * s, s, note, [0.7, 0.72, 0.8, 1.0]);
                }
                for (i, o) in self.offers.iter().take(3).enumerate() {
                    let oy = y + i as f32 * (bh + 2.0 * s);
                    let ok = self.can_enchant(i);
                    let hover = ok && inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= oy && inp.mouse.1 < oy + bh;
                    let bg = match (ok, hover) {
                        (true, true) => [0.42, 0.3, 0.66, 1.0],
                        (true, false) => [0.3, 0.22, 0.48, 1.0],
                        _ => [0.16, 0.15, 0.2, 1.0],
                    };
                    ui.bevel(x, oy, bw, bh, s, bg, PANEL_LIGHT, PANEL_DARK);
                    let ink = if ok { WHITE } else { [0.55, 0.56, 0.62, 1.0] };
                    ui.text(x + 4.0 * s, oy + 4.0 * s, s, &format!("{} ...", shared::ench::label(o.shown.0, o.shown.1)), ink);
                    // Le niveau demande, puis ce que l'offre coute : son rang en niveaux et en gunjo.
                    let cost = format!("niv. {}  -{}", o.cost, i + 1);
                    ui.text(x + bw - Ui::text_width(&cost, s) - 4.0 * s, oy + 4.0 * s, s, &cost, if ok { [0.6, 1.0, 0.5, 1.0] } else { [1.0, 0.5, 0.5, 1.0] });
                }
                let shelves = format!("Bibliothèques : {} / 15", self.shelves);
                ui.text(px + pw - Ui::text_width(&shelves, s) - 8.0 * s, py + 6.0 * s, s, &shelves, [0.7, 0.72, 0.8, 1.0]);
            }
            WindowKind::Anvil => {
                ui.text(x0 + 2.2 * cell, yt + 0.2 * cell + 5.0 * s, s, "+", WHITE);
                // Le nom a donner : on l'ecrit des qu'un objet est pose a gauche (AnvilScreen.name).
                let [fx, fy, fw, fh] = Self::anvil_field_box(&l, s);
                let on = self.craft.first().copied().flatten().is_some();
                ui.bevel(fx, fy, fw, fh, s, if on { [0.05, 0.05, 0.08, 1.0] } else { [0.16, 0.15, 0.2, 1.0] }, PANEL_DARK, PANEL_LIGHT);
                if on {
                    let caret = if (self.clock * 2.0).fract() < 0.5 { "_" } else { "" };
                    let mut shown = format!("{}{caret}", self.anvil_field);
                    while Ui::text_width(&shown, s) > fw - 6.0 * s && !shown.is_empty() {
                        shown.remove(0);
                    }
                    ui.text(fx + 3.0 * s, fy + 2.0 * s, s, &shown, WHITE);
                }
                let [x, y, bw, bh] = Self::forge_box(&l, s);
                match self.forge_cost() {
                    Some(cost) => {
                        let ok = self.pays(cost);
                        let hover = ok && inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= y && inp.mouse.1 < y + bh;
                        let bg = match (ok, hover) {
                            (true, true) => [0.30, 0.66, 0.38, 1.0],
                            (true, false) => [0.22, 0.5, 0.3, 1.0],
                            _ => [0.16, 0.15, 0.2, 1.0],
                        };
                        ui.bevel(x, y, bw, bh, s, bg, PANEL_LIGHT, PANEL_DARK);
                        let text = format!("Forger : niv. {cost}");
                        ui.text(x + ((bw - Ui::text_width(&text, s)) / 2.0).floor(), y + 5.0 * s, s, &text, if ok { WHITE } else { [1.0, 0.5, 0.5, 1.0] });
                        // Ce que l'on obtiendra.
                        if let Some(f) = self.forge() {
                            let out = f.out;
                            let list: Vec<String> = out.ench.list().into_iter().map(|(e, l)| shared::ench::label(e, l)).collect();
                            // Sur deux colonnes, sous les cases.
                            for (k, line) in list.iter().take(6).enumerate() {
                                ui.text(x0 + cell + (k / 3) as f32 * 4.2 * cell, yt + 1.4 * cell + (k % 3) as f32 * 9.0 * s, s, line, [0.8, 0.66, 1.0, 1.0]);
                            }
                        }
                    }
                    None => {
                        // Rien a forger : soit il manque un objet, soit c'est trop cher (40 niveaux et plus).
                        let dear = shared::ench::anvil(self.craft.first().copied().flatten(), self.craft.get(1).copied().flatten(), true).is_some();
                        let text = if dear { "Trop cher !" } else { "Objet + matière, objet ou makimono" };
                        ui.text(x, y + 5.0 * s, s, text, if dear { [1.0, 0.5, 0.5, 1.0] } else { [0.7, 0.72, 0.8, 1.0] });
                    }
                }
            }
            WindowKind::Brewing => {
                // La chaleur qui reste (sous le cristal), et l'infusion qui descend (a droite de l'ingredient).
                let [fuel, brew] = self.cont_prog;
                let (fx, fy) = (x0 + 0.5 * cell + 2.0 * s, yt + cell + 2.0 * s);
                ui.rect(fx, fy, cell - 4.0 * s, 3.0 * s, PANEL_DARK);
                ui.rect(fx, fy, (cell - 4.0 * s) * fuel.clamp(0.0, 1.0), 3.0 * s, [0.95, 0.55, 0.15, 1.0]);
                let (bx, by) = (x0 + 4.7 * cell, yt + 2.0 * s);
                ui.rect(bx, by, 4.0 * s, 1.4 * cell, PANEL_DARK);
                ui.rect(bx, by, 4.0 * s, 1.4 * cell * brew.clamp(0.0, 1.0), [0.95, 0.95, 0.95, 1.0]);
                // Des bulles montent tant que ca infuse.
                if brew > 0.0 {
                    for k in 0..3 {
                        let t = (self.clock * 0.8 + k as f32 / 3.0).fract();
                        ui.rect(x0 + 2.6 * cell + k as f32 * 3.0 * s, yt + 1.5 * cell - t * cell, 2.0 * s, 2.0 * s, [0.8, 0.9, 1.0, 1.0 - t]);
                    }
                }
            }
            WindowKind::Loom => {
                // Les motifs proposes, chacun en blanc sur une etoffe grise ; celui que le serveur a retenu est
                // enfonce et dore.
                let [x, y, bw, bh] = Self::loom_box(&l, s);
                let list = self.loom_patterns();
                let hover = self.loom_hover(inp, &l, s);
                for (k, p) in list.iter().enumerate() {
                    let (bx, by) = (x + (k % 8) as f32 * bw, y + (k / 8) as f32 * bh);
                    let picked = self.loom_sel == Some(*p);
                    let bg = match (picked, hover == Some(*p)) {
                        (true, _) => [0.85, 0.65, 0.16, 1.0],
                        (false, true) => SLOT_HOT,
                        (false, false) => [0.2, 0.25, 0.42, 1.0],
                    };
                    if picked {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_DARK, PANEL_LIGHT);
                    } else {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_LIGHT, PANEL_DARK);
                    }
                    let art = shared::nobori::pack(&[(*p, shared::dyes::WHITE)]);
                    ui.cloth(bx + 2.5 * s, by + 1.5 * s, 5.0 * s, shared::dyes::GRAY, art);
                    if hover == Some(*p) {
                        tip.push(shared::nobori::NAMES[*p as usize].to_string());
                    }
                }
                if list.is_empty() {
                    let full = self.craft.first().copied().flatten().is_some_and(|st| shared::nobori::count(st.art) >= shared::nobori::MAX_LAYERS);
                    let (note, ink) = if full { ("Six motifs : complet", [1.0, 0.5, 0.5, 1.0]) } else { ("Nobori + teinture", [0.7, 0.72, 0.8, 1.0]) };
                    ui.text(x + 4.0 * s, y + 20.0 * s, s, note, ink);
                }
                // Ce qui sera tisse, en grand, au-dessus de la case ou le prendre.
                let (vx, vy) = (x0 + 6.95 * cell, yt + 0.1 * cell);
                ui.bevel(vx - s, vy - s, 18.0 * s, 34.0 * s, s, SLOT, PANEL_DARK, PANEL_LIGHT);
                if let Some(out) = self.craft_out {
                    if let Some(color) = shared::nobori::banner(out.id) {
                        ui.cloth(vx, vy, 16.0 * s, color, out.art);
                    }
                }
            }
            WindowKind::Beacon => {
                // Les pouvoirs : la couleur de chaque effet sur son bouton ; ceux que la pyramide ne permet pas sont
                // eteints, ceux qu'on a choisis enfonces et dores. L'etage de chaque rangee a gauche.
                use shared::{effects as fx, toro};
                let (levels, _) = self.toro;
                let (pick, second) = self.toro_pick;
                let hover = Self::toro_hover(inp, &l, s);
                for (i, [bx, by, bw, bh]) in Self::toro_buttons(&l, s) {
                    let (kind, open, picked) = match i {
                        0..=4 => (Some(toro::PRIMARY[i as usize]), toro::PRIMARY_LEVEL[i as usize] <= levels, pick == Some(toro::PRIMARY[i as usize])),
                        5 => (Some(fx::REGENERATION), levels >= toro::MAX, second == toro::REGEN),
                        6 => (pick, levels >= toro::MAX && pick.is_some(), second == toro::DOUBLE),
                        7 => (None, self.toro_ready(), false),
                        _ => (None, true, false),
                    };
                    let bg = match (open, picked, hover == Some(i)) {
                        (false, _, _) => [0.1, 0.11, 0.16, 1.0],
                        (true, true, _) => [0.85, 0.65, 0.16, 1.0],
                        (true, false, true) => SLOT_HOT,
                        (true, false, false) => [0.2, 0.25, 0.42, 1.0],
                    };
                    if picked {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_DARK, PANEL_LIGHT);
                    } else {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_LIGHT, PANEL_DARK);
                    }
                    let def = kind.and_then(fx::def_of);
                    if let Some(d) = def {
                        let a = if open { 1.0 } else { 0.3 };
                        let col = [((d.color >> 16) & 255) as f32 / 255.0, ((d.color >> 8) & 255) as f32 / 255.0, (d.color & 255) as f32 / 255.0, a];
                        ui.rect(bx + 4.0 * s, by + 4.0 * s, bw - 8.0 * s, bh - 8.0 * s, col);
                    }
                    let mark = match i {
                        6 => "II",
                        7 => "OK",
                        8 => "X",
                        _ => "",
                    };
                    if !mark.is_empty() {
                        let ink = if open { WHITE } else { [0.5, 0.5, 0.55, 1.0] };
                        ui.text(bx + (bw - Ui::text_width(mark, s)) / 2.0, by + bh / 2.0 - 3.5 * s, s, mark, ink);
                    }
                    if hover == Some(i) {
                        tip.push(match (i, def) {
                            (6, Some(d)) => format!("{} II", d.name),
                            (_, Some(d)) => d.name.to_string(),
                            (7, _) => "Valider".into(),
                            _ => "Renoncer".into(),
                        });
                    }
                }
                let [px, py, _, _] = l.panel;
                let (bx, by) = (px + 8.0 * s, py + 18.0 * s);
                for (r, tier) in ["I", "II", "III"].iter().enumerate() {
                    ui.text(bx + 2.0 * s, by + r as f32 * cell + 5.0 * s, s, tier, [0.75, 0.78, 0.9, 1.0]);
                }
                ui.text(bx + 3.75 * cell, by + 5.0 * s, s, "IV", [0.75, 0.78, 0.9, 1.0]);
                let note = if levels == 0 { "Sans pyramide".to_string() } else { format!("Pyramide : {levels}/4") };
                ui.text(bx + 4.4 * cell, by + 1.25 * cell, s, &note, [0.95, 0.85, 0.55, 1.0]);
            }
            WindowKind::Cartography => {
                // Ce que fera l'ezu-dai, au-dessus d'une fleche (barree si rien ne se fait).
                let (ax, ay) = (x0 + 5.5 * cell, yt + 1.15 * cell + 5.0 * s);
                ui.text(ax, ay, s, "=>", WHITE);
                let (first, second) = (self.craft.first().copied().flatten(), self.craft.get(1).copied().flatten());
                let what = match (first, second, self.craft_out) {
                    (_, Some(b), Some(_)) if b.id == items::WASHI => "Agrandir",
                    (_, Some(b), Some(_)) if b.id == items::EZU_SHIRO => "Copier",
                    (_, Some(_), Some(_)) => "Figer",
                    (Some(_), Some(_), None) => {
                        ui.text(ax, ay, s, "X", [1.0, 0.4, 0.4, 1.0]);
                        "X"
                    }
                    _ => "",
                };
                // G37 : l'apercu de l'ezu obtenu (CartographyTableScreen.renderResultingMap) : agrandi, il tient dans
                // un cadre plus petit ; copie, deux feuilles l'une sur l'autre ; fige, un cadenas ; sinon l'ezu tel quel.
                let (px, py, size) = (x0 + 2.2 * cell, yt + 0.1 * cell, 2.9 * cell);
                let map = first.filter(|st| st.id == items::EZU).and_then(|st| crate::ezu::rect(st.art as u32));
                match map {
                    Some(uv) => {
                        let paper = [0.86, 0.8, 0.66, 1.0];
                        let sheet = |ui: &mut Ui, x: f32, y: f32, k: f32| {
                            ui.rect(x - s, y - s, k + 2.0 * s, k + 2.0 * s, [0.45, 0.36, 0.24, 1.0]);
                            ui.rect(x, y, k, k, paper);
                            ui.image(x + 2.0 * s, y + 2.0 * s, k - 4.0 * s, k - 4.0 * s, uv, [1.0; 4]);
                        };
                        match what {
                            "Agrandir" => {
                                ui.rect(px - s, py - s, size + 2.0 * s, size + 2.0 * s, [0.45, 0.36, 0.24, 1.0]);
                                ui.rect(px, py, size, size, paper);
                                let k = size * 0.62;
                                ui.image(px + (size - k) / 2.0, py + (size - k) / 2.0, k, k, uv, [1.0; 4]);
                            }
                            "Copier" => {
                                let k = size * 0.8;
                                sheet(ui, px + size - k, py + size - k, k);
                                sheet(ui, px, py, k);
                            }
                            "Figer" => {
                                sheet(ui, px, py, size);
                                // Le cadenas, en bas a droite.
                                let (lx, ly) = (px + size - 9.0 * s, py + size - 10.0 * s);
                                let iron = [0.25, 0.25, 0.3, 1.0];
                                ui.rect(lx + 1.0 * s, ly, 5.0 * s, 1.0 * s, iron);
                                ui.rect(lx + 1.0 * s, ly, 1.0 * s, 4.0 * s, iron);
                                ui.rect(lx + 5.0 * s, ly, 1.0 * s, 4.0 * s, iron);
                                ui.rect(lx, ly + 4.0 * s, 7.0 * s, 5.0 * s, [0.95, 0.78, 0.3, 1.0]);
                                ui.rect(lx + 3.0 * s, ly + 5.5 * s, 1.0 * s, 2.0 * s, iron);
                            }
                            _ => sheet(ui, px, py, size),
                        }
                    }
                    None if !what.is_empty() && what != "X" => ui.text(px, ay - 1.0 * cell, s, what, [0.95, 0.85, 0.55, 1.0]),
                    None => {}
                }
            }
            WindowKind::Smithing => {
                // Une fleche entre les trois cases et la piece forgee, barree si rien ne se forge.
                let (ax, ay) = (x0 + 4.2 * cell, yt + 1.4 * cell + 5.0 * s);
                ui.text(ax, ay, s, "=>", WHITE);
                if self.craft.iter().take(3).any(|c| c.is_some()) && self.craft_out.is_none() {
                    ui.text(ax, ay, s, "X", [1.0, 0.4, 0.4, 1.0]);
                }
            }
            WindowKind::Stonecutter => {
                // Les coupes proposees, chacune avec sa piece et son nombre ; celle que le serveur a retenue est
                // enfoncee et doree.
                let [x, y, bw, bh] = Self::cut_box(&l, s);
                let hover = self.cut_hover(inp, &l, s);
                for (k, (id, n)) in self.cuts().into_iter().enumerate() {
                    let (bx, by) = (x + (k % 6) as f32 * bw, y + (k / 6) as f32 * bh);
                    let picked = self.cut_sel == Some(k as u8);
                    let bg = match (picked, hover == Some(k as u8)) {
                        (true, _) => [0.85, 0.65, 0.16, 1.0],
                        (false, true) => SLOT_HOT,
                        (false, false) => [0.2, 0.25, 0.42, 1.0],
                    };
                    if picked {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_DARK, PANEL_LIGHT);
                    } else {
                        ui.bevel(bx, by, bw, bh, s, bg, PANEL_LIGHT, PANEL_DARK);
                    }
                    ui.item(bx + s, by + s, bw - 2.0 * s, &items::Stack::new(id, n));
                    if hover == Some(k as u8) {
                        tip.push(items::name(id));
                        tip_col = rarity_color(items::rarity(id));
                    }
                }
                if self.cuts().is_empty() {
                    ui.text(x + 4.0 * s, y + 20.0 * s, s, "Une pierre à tailler", [0.7, 0.72, 0.8, 1.0]);
                }
            }
            WindowKind::Grindstone => {
                ui.text(x0 + 4.4 * cell, yt + cell + 5.0 * s, s, "=>", WHITE);
                // L'experience que rendra la meule, a peu pres.
                let points: u32 = [self.craft.first(), self.craft.get(1)]
                    .into_iter()
                    .flatten()
                    .flatten()
                    .flat_map(|st| st.ench.list())
                    .filter(|(e, _)| !shared::ench::DEFS[*e as usize].curse)
                    .map(|(e, l)| shared::ench::min_cost(e, l))
                    .sum();
                if points > 0 && self.craft_out.is_some() {
                    let j = points.div_ceil(2);
                    let text = format!("Expérience : {} à {}", j, 2 * j - 1);
                    ui.text(x0 + 3.2 * cell, yt + 2.4 * cell, s, &text, [0.6, 1.0, 0.5, 1.0]);
                }
            }
            WindowKind::Furnace => {
                // Flamme restante, puis avancement de la cuisson.
                let [flame, cook] = self.cont_prog;
                let (fx, fy) = (x0 + 2.5 * cell + 4.0 * s, yt + cell + 3.0 * s);
                ui.rect(fx, fy, 10.0 * s, 12.0 * s, PANEL_DARK);
                let (hot, ember) = ([1.0, 0.85, 0.2, 1.0], [0.95, 0.3, 0.05, 1.0]);
                ui.gradient(fx, fy + 12.0 * s * (1.0 - flame), 10.0 * s, 12.0 * s * flame, [hot, hot, ember, ember]);
                let (bx, by) = (x0 + 4.0 * cell, yt + cell + 7.0 * s);
                ui.rect(bx, by, 1.6 * cell, 4.0 * s, PANEL_DARK);
                ui.rect(bx, by, 1.6 * cell * cook.clamp(0.0, 1.0), 4.0 * s, [0.92, 0.92, 0.92, 1.0]);
            }
            _ => {}
        }

        let creative_open = self.window == WindowKind::Inventory && self.mode == shared::rules::CREATIVE;
        if creative_open {
            let [rx, ry, rw, rh] = l.rpanel;
            ui.bevel(rx, ry, rw, rh, s, PANEL, PANEL_LIGHT, PANEL_DARK);
            ui.text(rx + 6.0 * s, ry + 6.0 * s, s, shared::creatif::TABS[self.creative_tab as usize % shared::creatif::TABS.len()], [1.0, 0.9, 0.6, 1.0]);
            for (t, x, y) in &l.tabs {
                let hover = inside(inp.mouse, *x, *y, cell);
                let on = *t == self.creative_tab;
                ui.bevel(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, s, if on { [0.55, 0.42, 0.2, 1.0] } else if hover { SLOT_HOT } else { SLOT }, PANEL_DARK, PANEL_LIGHT);
                ui.icon(x + 2.0 * s, y + 2.0 * s, cell - 4.0 * s, shared::creatif::icon(*t), WHITE);
                if hover {
                    tip.push(shared::creatif::TABS[*t as usize].to_string());
                }
            }
            if let Some([bx, by, bw, bh]) = l.search {
                ui.bevel(bx, by, bw, bh, s, [0.02, 0.02, 0.05, 1.0], PANEL_DARK, PANEL_LIGHT);
                let caret = if (self.clock * 2.0) as i64 % 2 == 0 { "_" } else { "" };
                let text = if self.creative_search.is_empty() { "Chercher…".to_string() } else { format!("{}{caret}", self.creative_search) };
                let col = if self.creative_search.is_empty() { [0.55, 0.55, 0.6, 1.0] } else { WHITE };
                ui.text(bx + 3.0 * s, by + 2.0 * s, s, &text, col);
            }
        }
        if !l.palette.is_empty() {
            let bars = self.creative_tab == shared::creatif::BARS;
            for (k, (id, x, y)) in l.palette.iter().enumerate() {
                let hover = inside(inp.mouse, *x, *y, cell);
                slot(ui, x + s, y + s, cell - 2.0 * s, s, hover);
                if *id != 0 {
                    ui.icon(x + s, y + s, cell - 2.0 * s, *id, WHITE);
                }
                if hover && bars {
                    // G24 : la barre gardee et la place dans la barre.
                    let n = self.palette_row * RCOLS + k;
                    tip.push(format!("Barre {} — case {}{}", n / 9 + 1, n % 9 + 1, if *id != 0 { format!(" : {}", items::name(*id)) } else { String::new() }));
                } else if hover && *id != 0 {
                    tip.push(items::name(*id));
                    tip_col = rarity_color(items::rarity(*id));
                }
            }
        }
        let oven = self.window == WindowKind::Furnace;
        if !creative_open && matches!(self.window, WindowKind::Table | WindowKind::Inventory | WindowKind::Furnace) {
            let [rx, ry, rw, rh] = l.rpanel;
            ui.bevel(rx, ry, rw, rh, s, PANEL, PANEL_LIGHT, PANEL_DARK);
            ui.text(rx + 6.0 * s, ry + 6.0 * s, s, if oven { "Recueil des cuissons" } else { "Recueil de recettes" }, [1.0, 0.9, 0.6, 1.0]);
            for (t, x, y) in &l.tabs {
                let hover = inside(inp.mouse, *x, *y, cell);
                let on = *t == self.book_tab;
                ui.bevel(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, s, if on { [0.55, 0.42, 0.2, 1.0] } else if hover { SLOT_HOT } else { SLOT }, PANEL_DARK, PANEL_LIGHT);
                ui.icon(x + 2.0 * s, y + 2.0 * s, cell - 4.0 * s, if oven { shared::recueil::oven_icon(*t) } else { shared::recueil::tab_icon(*t) }, WHITE);
                if hover {
                    tip.push(if oven { shared::recueil::OVEN_TABS[*t as usize % 4] } else { shared::recueil::TABS[*t as usize % 5] }.to_string());
                }
            }
            for (id, x, y) in &l.smelts {
                let ok = items::find_slot(&self.inv, *id).is_some();
                let hover = inside(inp.mouse, *x, *y, cell);
                let bg = match (ok, hover) {
                    (true, true) => [0.30, 0.66, 0.38, 1.0],
                    (true, false) => [0.20, 0.44, 0.26, 1.0],
                    (false, true) => SLOT_HOT,
                    (false, false) => SLOT,
                };
                ui.bevel(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, s, bg, PANEL_DARK, PANEL_LIGHT);
                let out = shared::ro::donne(self.oven, *id).map_or_else(|| craft::smelt(*id).unwrap_or(*id), |r| r.0);
                let a = if ok { 1.0 } else { 0.4 };
                ui.icon(x + s, y + s, cell - 2.0 * s, out, [a, a, a, 1.0]);
                if hover {
                    tip.push(items::name(out));
                    tip_col = rarity_color(items::rarity(out));
                    tip.push(format!("  {} ({})", items::name(*id), craft::have(&self.inv, *id)));
                    tip.push("  Clic : en mettre un au four ; Maj : la pile".to_string());
                }
            }
            if let Some((x, y)) = l.toggle {
                let hover = inside(inp.mouse, x, y, cell);
                let bg = if self.book_craftable { [0.30, 0.66, 0.38, 1.0] } else if hover { SLOT_HOT } else { SLOT };
                ui.bevel(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, s, bg, PANEL_DARK, PANEL_LIGHT);
                ui.icon(x + 2.0 * s, y + 2.0 * s, cell - 4.0 * s, CRAFT_ICON, WHITE);
                if hover {
                    tip.push(if self.book_craftable { "Fabricables seulement".to_string() } else { "Toutes les recettes".to_string() });
                }
            }
            if l.recipes.is_empty() && l.smelts.is_empty() {
                let msg = if self.recipes_known.is_empty() { "Ramassez des objets pour" } else { "Aucune recette ici" };
                ui.text(rx + 6.0 * s, ry + 18.0 * s + 2.0 * cell, s, msg, [0.7, 0.7, 0.75, 1.0]);
                if self.recipes_known.is_empty() {
                    ui.text(rx + 6.0 * s, ry + 28.0 * s + 2.0 * cell, s, "apprendre des recettes", [0.7, 0.7, 0.75, 1.0]);
                }
            }
        }
        // G13 : la recette fantome, en filigrane dans la grille vide.
        if let Some(r) = self.ghost.and_then(|i| craft::recipes().get(i)).filter(|_| self.craft.iter().all(|c| c.is_none())) {
            let table = self.window == WindowKind::Table;
            if let Some(spots) = shared::recueil::layout(r, table) {
                for (cell_k, need) in spots {
                    if let Some((_, x, y)) = l.slots.iter().find(|(sr, _, _)| *sr == SlotRef::Craft(cell_k as u8)) {
                        let members = craft::members(need);
                        let id = members[(self.clock as usize) % members.len().max(1)];
                        ui.rect(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, [0.6, 0.15, 0.15, 0.45]);
                        ui.icon(x + s, y + s, cell - 2.0 * s, id, [1.0, 1.0, 1.0, 0.45]);
                    }
                }
                if let Some((_, x, y)) = l.slots.iter().find(|(sr, _, _)| *sr == SlotRef::CraftOut) {
                    ui.icon(x + s, y + s, cell - 2.0 * s, r.out, [1.0, 1.0, 1.0, 0.45]);
                }
            }
        }
        if !l.recipes.is_empty() {
            let all = craft::recipes();
            let pool = self.craft_pool();
            for (idx, x, y) in &l.recipes {
                let r = &all[*idx];
                let ok = craft::can_craft(r, &pool);
                let hover = inside(inp.mouse, *x, *y, cell);
                let bg = match (ok, hover) {
                    (true, true) => [0.30, 0.66, 0.38, 1.0],
                    (true, false) => [0.20, 0.44, 0.26, 1.0],
                    (false, true) => SLOT_HOT,
                    (false, false) => SLOT,
                };
                ui.bevel(x + s, y + s, cell - 2.0 * s, cell - 2.0 * s, s, bg, PANEL_DARK, PANEL_LIGHT);
                let a = if ok { 1.0 } else { 0.4 };
                ui.icon(x + s, y + s, cell - 2.0 * s, r.out, [a, a, a, 1.0]);
                if hover {
                    let n = if r.n > 1 { format!(" x{}", r.n) } else { String::new() };
                    tip.push(format!("{}{n}", items::name(r.out)));
                    for (id, need) in craft::ingredients(r) {
                        tip.push(format!("  {need} {} ({})", craft::need_name(id), craft::have(&pool, id)));
                    }
                    tip.push("  Clic : poser dans la grille ; Maj : autant que possible".to_string());
                    if r.w > 2 || r.h > 2 {
                        tip.push("  (établi)".to_string());
                    }
                }
            }
        }

        // Ce que les extensions dessinent sur l'ecran (l'usure, les objets nouveaux), sous l'objet tenu et l'info-bulle.
        self.draw_window_overlays(ui, s);
        // Une fenetre d'extension couvre l'ecran : pas d'info-bulle de l'ecran du dessous.
        if self.ext_screen_open() {
            tip.clear();
        }
        if let Some(st) = self.cursor {
            ui.item(inp.mouse.0 - 8.0 * s, inp.mouse.1 - 8.0 * s, 16.0 * s, &st);
        }
        if !tip.is_empty() {
            let tw = tip.iter().map(|t| Ui::text_width(t, s)).fold(0.0, f32::max) + 8.0 * s;
            let th = tip.len() as f32 * 10.0 * s + 6.0 * s;
            let tx = (inp.mouse.0 + 12.0 * s).min(w - tw);
            let ty = (inp.mouse.1 - 4.0 * s).min(h - th).max(0.0);
            ui.bevel(tx, ty, tw, th, s, [0.06, 0.03, 0.12, 0.96], [0.36, 0.2, 0.62, 1.0], [0.16, 0.08, 0.3, 1.0]);
            for (i, line) in tip.iter().enumerate() {
                let col = if i == 0 { tip_col } else { [0.75, 0.75, 0.8, 1.0] };
                ui.text(tx + 4.0 * s, ty + 4.0 * s + i as f32 * 10.0 * s, s, line, col);
            }
        }
    }

    /// Ecran d'informations (F3), a la maniere de celui de Minecraft : a gauche le jeu et le lieu,
    /// a droite le reseau et ce que l'on vise, en bas la duree des dernieres images.
    fn draw_debug(&self, ui: &mut Ui, backend: &str, meshes: usize, s: f32, all: bool) {
        use shared::gen;
        let (w, h) = (ui.w, ui.h);
        let p = self.abs(self.pos);
        let (bx, by, bz) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
        let hours = (self.time * 24.0 + 6.0) % 24.0;
        // Images : moyenne lissee, duree de la derniere, pire des deux dernieres secondes.
        let last = self.frames.last().copied().unwrap_or(0.0);
        let worst = self.frames.iter().cloned().fold(0.0, f32::max);
        // Regard : meme convention que Minecraft, +Z au sud et +X a l'est.
        let (sx, sz) = (self.yaw.sin(), self.yaw.cos());
        let facing = if sz.abs() >= sx.abs() {
            if sz > 0.0 { "sud (+Z)" } else { "nord (-Z)" }
        } else if sx > 0.0 {
            "est (+X)"
        } else {
            "ouest (-X)"
        };
        let light = self.light_at(self.pos + glam::Vec3::Y * 0.5);
        let world = match self.dim {
            d if shared::terre::nation(d).is_some() => shared::terre::nom(d),
            d => shared::terre::nom_long(d),
        };
        let mut left = vec![
            format!("Epicube Craft 0.12 - {:.0} images/s ({:.1} ms, pire {:.1} ms)", self.fps, last, worst),
            format!("Rendu : {backend} - {:.0} x {:.0}", w, h),
            format!("Chunks : {meshes} affichés, {} chargés - vue {}", self.world.chunks.len(), self.view),
            // n° 109 : la memoire, par partie du jeu.
            {
                let mo = |b: usize| b as f64 / 1e6;
                let world: usize = self.world.chunks.values().map(|c| c.heap_bytes()).sum();
                let light: usize = self.light.values().map(|l| l.bytes()).sum();
                format!(
                    "Mémoire : monde {:.0} Mo, lumière {:.0} Mo, terrain (carte) {:.0} Mo, lointain {:.0} Mo",
                    mo(world),
                    mo(light),
                    mo(self.gpu_mem[0] as usize),
                    mo(self.gpu_mem[1] as usize)
                )
            },
            format!(
                "Partie : {}, difficulté {}{}",
                shared::rules::mode_name(self.mode).to_lowercase(),
                shared::rules::difficulty_name(self.rules.difficulty).to_lowercase(),
                if self.rules.hardcore { " (extrême)" } else { "" }
            ),
            format!("Entités : {} créatures, {} objets, {} projectiles, {} particules", self.mobs.len(), self.drops.len(), self.projs.len(), self.particles.len()),
            String::new(),
            world.to_string(),
            format!("XYZ : {:.3} / {:.3} / {:.3}", p[0], p[1], p[2]),
            format!("Bloc : {bx} {by} {bz}  (dans le chunk : {} {})", bx.rem_euclid(16), bz.rem_euclid(16)),
            format!("Chunk : {} {}  (région {} {})", bx >> 4, bz >> 4, bx.div_euclid(shared::structures::REGION), bz.div_euclid(shared::structures::REGION)),
            format!("Regard : {facing} - lacet {:.1}, tangage {:.1}", self.yaw.to_degrees().rem_euclid(360.0), self.pitch.to_degrees()),
            format!("Lumière : ciel {}, blocs {}", light[0] / 17, light[1] / 17),
        ];
        // La Terre (lot S3 du plan) : ou l'on est vraiment, l'altitude au-dessus de la mer, le cap depuis le vrai nord.
        if shared::terre::globe(self.dim) {
            use shared::planete::globe;
            let (lat, lon) = globe::latlon_de(p[0], p[2]);
            let cap = (self.yaw as f64 - globe::nord(p[0], p[2])).to_degrees().rem_euclid(360.0);
            // Le lacet tourne vers la gauche : le cap, vers l'est.
            let cap = (360.0 - cap).rem_euclid(360.0);
            let vents = ["nord", "nord-est", "est", "sud-est", "sud", "sud-ouest", "ouest", "nord-ouest"];
            let ciel = self.ciel_terre();
            let h = self.heure_ici() * 24.0 + 6.0;
            let (an, mois, jour, tu) = shared::planete::astres::date(ciel.jd);
            let t = self.temps_ici();
            let (gardees, dessinees, attendues) = self.compte_horizon;
            use shared::planete::profondeur;
            let ici = glam::DVec3::from(p);
            let w = globe::monde(ici);
            let (lat, lon) = if globe::au_coeur(p[2]) && w.length() > 1.0 { globe::latlon(w.normalize()) } else { (lat, lon) };
            let y = profondeur::altitude(ici);
            left.push(format!("GPS : {} - altitude {y:.0} m", globe::ecrit(lat, lon)));
            // Le pays, jusqu'a douze milles des cotes ; il arrive a l'image d'apres la premiere fois.
            if let Some(p) = crate::frontieres::pays() {
                let mer = y > -500.0 && gen::pays_at(self.graine(), bx, bz).fiche().is_some_and(|c| c.mer);
                left.push(match p.nations.pays(lat, lon) {
                    Some(n) if mer => format!("Pays : {n} - en mer"),
                    Some(n) => format!("Pays : {n}"),
                    None => "Pays : aucun, haute mer".to_string(),
                });
            }
            if let Some(e) = shared::planete::ecoregions::fiche(shared::planete::ecoregions::en(lat, lon)) {
                left.push(format!("Écorégion : {} - {}", e.nom, shared::planete::ecoregions::BIOMES[e.biome.min(14) as usize].to_lowercase()));
            }
            if let Some(v) = self.vise_vrai {
                let (nom, quoi) = v.dire();
                left.push(format!("Regardé : {nom} ({quoi})"));
            }
            // Le gisement connu le plus proche, et vers ou marcher pour y etre.
            if let Some((d, g)) = shared::planete::gisements::proche(lat, lon) {
                let (a, b) = (globe::direction_latlon(lat, lon), globe::direction_latlon(g.lat, g.lon));
                let est = glam::DVec3::Z.cross(a).normalize_or(glam::DVec3::X);
                let v = (b - a).dot(est).atan2((b - a).dot(a.cross(est))).to_degrees().rem_euclid(360.0);
                left.push(if d < 30.0 { format!("Gisement : {}, ici", g.ecrit()) } else { format!("Gisement : {}, à {} au {}", g.ecrit(), crate::carte::loin(d), vents[(v / 45.0).round() as usize % 8]).replace(" au est", " à l'est").replace(" au ouest", " à l'ouest") });
            }
            if y < -500.0 {
                left.push(format!("Profondeurs : {} - {:.0} °C, gravité à {:.0} % de la surface", profondeur::nom(y, 0.0).unwrap_or(""), profondeur::degres(-y), profondeur::gravite_en(ici) * 100.0));
            }
            left.push(format!("Cap : {:.0}° ({}) - heure du soleil {:02}h{:02}", cap, vents[(cap / 45.0).round() as usize % 8], h as u32 % 24, (h.fract() * 60.0) as u32));
            let legale = shared::planete::fuseaux::fuseau(lat, lon).heure(ciel.jd);
            left.push(format!("Heure légale : {} - le {:02}/{:02}/{}", crate::carte_ciel::l_heure([lat, lon], ciel.jd), legale.jour, legale.mois, legale.an));
            left.push(format!("Date : {jour:02}/{mois:02}/{an}, {:02}h{:02} à Greenwich", tu as u32, (tu.fract() * 60.0) as u32));
            // L'air d'ici (fiche 12) : sous terre, il n'y en a pas.
            if let Some(a) = self.tempete.air {
                left.push(format!("Température : {:.0} °C, ressenti {:.0} °C - ciel couvert à {:.0} %", a.temps.degres, a.ressenti, t.nuages * 100.0));
                left.push(format!("Air : {}, rafales à {:.0} km/h", crate::carte_ciel::le_vent(&a), a.rafale * 3.6));
                left.push(format!("Pression : {:.0} hPa, humidité {:.0} %, oxygène à {:.0} % de la plaine", a.pression, a.humide, a.oxygene() * 100.0));
                if let Some(c) = a.cyclone {
                    left.push(format!("Cyclone : {}, son oeil à {}", shared::planete::air::titre(&c.oeil), crate::carte::loin(c.loin)));
                }
                if let Some(c) = crate::carte_ciel::le_courant([lat, lon], ciel.jd).filter(|_| (-200.0..200.0).contains(&y)) {
                    left.push(format!("Mer : {c}"));
                }
            }
            left.push(format!("Horizon : {dessinees} tuiles dessinées, {gardees} gardées, {attendues} en route"));
        }
        match self.dim {
            d if d != shared::terre::YOMI && !shared::terre::vide(d) => {
                let (ground, _) = gen::column_pays(self.graine(), bx, bz);
                let pays = gen::pays_at(self.graine(), bx, bz);
                left.push(format!("Biome : {} - sol à {ground}", pays.name()));
                if by < ground - 4 {
                    left.push(format!("Sous-sol : {}", gen::cavern_at(self.graine(), bx, by, bz, ground).name()));
                }
                // La structure la plus proche, comme le ferait une commande de localisation.
                let voisin = shared::terre::sol(d).and_then(|s| (s.village)(self.graine(), bx, bz, 400));
                if let Some(p) = voisin {
                    let d = ((p[0] - bx) as f64).hypot((p[2] - bz) as f64);
                    left.push(format!("Structure proche : Village à {d:.0} blocs ({} {})", p[0], p[2]));
                } else {
                left.push(match shared::structures::nearest(self.graine(), bx, bz, 256).filter(|_| shared::terre::sol(d).is_none()) {
                    Some(site) => {
                        let d = ((site.x - bx) as f64).hypot((site.z - bz) as f64);
                        format!("Structure proche : {} à {:.0} blocs ({} {})", site.kind.name(), d, site.x, site.z)
                    }
                    None => "Structure proche : aucune".to_string(),
                });
                }
            }
            shared::terre::YOMI => left.push(format!("Contrée : {}", gen::yomi_biome(self.graine(), bx, bz).name())),
            _ => {}
        }
        let c = (self.echelle * 100.0).round() as i32;
        left.push(format!("Temps : {}, un jour dure {}", shared::temps::ecrire(c), shared::temps::jour_dure(c)));
        // Sur la Terre, l'horloge du monde est celle de Greenwich : la ligne « Date » la dit deja.
        if !shared::terre::globe(self.dim) {
            left.push(format!("Heure : {:02}:{:02}", hours as u32, (hours.fract() * 60.0) as u32));
        }
        left.push(format!("Graine : {}", self.seed_label.as_deref().unwrap_or("?")));
        left.push(format!("Origine d'affichage : {} {}", self.origin[0], self.origin[1]));
        // La regle `informations_reduites` : ni lieu, ni contree, ni graine (DebugScreenOverlay, reducedDebugInfo).
        if self.reduced() {
            left.retain(|l| !["XYZ", "GPS", "Pays", "Cap", "Bloc", "Chunk", "Regard", "Lumière", "Biome", "Sous-sol", "Structure", "Contrée", "Graine", "Origine", "Heure légale", "Mer", "Cyclone"].iter().any(|k| l.starts_with(k)));
        }

        let names: Vec<&str> = self.others.values().map(|r| r.name.as_str()).collect();
        let held = self.inv.get(self.sel).copied().flatten();
        let mut right = vec![
            format!("Ping : {:.1} ms", self.ping_ms),
            format!("Serveur : {:.1} ticks/s - {:.2} ms par tick", self.server_tps, self.server_mspt),
            format!("Réseau : {:.0} kbit/s reçus", self.debit()),
            format!("Autres joueurs : {} {}", names.len(), names.join(", ")),
            String::new(),
            format!("Vie {:.0} / 20 - faim {:.0} / 20", self.hp, self.hunger),
        ];
        if !self.effects.is_empty() {
            let e: Vec<String> = self
                .effects
                .iter()
                .filter_map(|(k, a, _)| shared::effects::def_of(*k).map(|d| format!("{} {}", d.name.to_lowercase(), shared::effects::roman(*a))))
                .collect();
            right.push(format!("Effets : {}", e.join(", ")));
        }
        if let Some(st) = held {
            let max = items::max_dur(st.id);
            right.push(if max > 0 { format!("Tenu : {} ({} / {max})", items::label(&st), st.dur) } else { format!("Tenu : {} x{}", items::label(&st), st.n) });
        }
        if let Some((t, _)) = self.target.filter(|_| !self.reduced()) {
            let (b, m) = self.world.block(t.x, t.y, t.z);
            right.push(String::new());
            right.push(format!("Bloc visé : {} ({b}:{m})", items::name(b as shared::items::Id)));
            right.push(format!("en {} {} {}", t.x + self.origin[0], t.y, t.z + self.origin[1]));
        }
        right.push(String::new());
        right.push("F3 infos - F3 + Q aide des combinaisons - F4 mode - F6 bordures de chunks".to_string());
        if self.fly {
            right.push("Vol activé".to_string());
        }

        // G21 : F3 + F6 : chaque ligne se montre avec F3 (0), toujours (1) ou jamais (2).
        let rule = |l: &String| DEBUG_ENTRIES.iter().position(|(_, p)| l.starts_with(p)).map_or(0, |k| self.debug_rules.get(k).copied().unwrap_or(0));
        let keep = |l: &String| if all { l.is_empty() || rule(l) != 2 } else { !l.is_empty() && rule(l) == 1 };
        left.retain(keep);
        right.retain(keep);
        // Chaque ligne sur son bandeau sombre, pour rester lisible sur tous les fonds.
        let back = [0.07, 0.06, 0.13, 0.62];
        for (i, l) in left.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            let y = (3.0 + i as f32 * 10.0) * s;
            ui.rect(2.0 * s, y, Ui::text_width(l, s) + 4.0 * s, 10.0 * s, back);
            ui.text(4.0 * s, y + s, s, l, WHITE);
        }
        for (i, l) in right.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            let (y, tw) = ((3.0 + i as f32 * 10.0) * s, Ui::text_width(l, s));
            ui.rect(w - tw - 6.0 * s, y, tw + 4.0 * s, 10.0 * s, back);
            ui.text(w - tw - 4.0 * s, y + s, s, l, WHITE);
        }

        if !all {
            return;
        }
        // G31 : les graphiques ne viennent qu'a la demande (F3 + 1, 2, 3), comme dans Minecraft.
        // Une barre par mesure, verte sous `good`, jaune sous `bad`, rouge au-dela ; la ligne de `good`.
        let chart = |ui: &mut Ui, gx: f32, title: &str, vals: &[f32], good: f32, bad: f32, unit: &str| {
            let gh = 30.0 * s;
            let gy = h - 6.0 * s - gh;
            ui.rect(gx - 2.0 * s, gy - 12.0 * s, 124.0 * s, gh + 14.0 * s, back);
            ui.text(gx, gy - 10.0 * s, s, title, WHITE);
            for (i, v) in vals.iter().enumerate() {
                let bar = ((v / bad).min(1.0) * gh / s).ceil() * s;
                let col = if *v <= good { [0.35, 0.85, 0.4, 1.0] } else if *v <= bad { [0.95, 0.8, 0.25, 1.0] } else { [0.9, 0.25, 0.2, 1.0] };
                ui.rect(gx + i as f32 * s, gy + gh - bar, s, bar, col);
            }
            let line = gy + gh - (good / bad * gh).round();
            ui.rect(gx, line, 120.0 * s, 1.0, [1.0, 1.0, 1.0, 0.5]);
            ui.text(gx + 2.0 * s, line - 9.0 * s, s, unit, [1.0, 1.0, 1.0, 0.8]);
        };
        if self.graphs[1] {
            chart(ui, 4.0 * s, "Images", &self.frames, 16.8, 33.4, "16,7 ms");
            chart(ui, w - 124.0 * s, "Ticks du serveur", &self.tick_hist, 50.0, 100.0, "50 ms");
        }
        if self.graphs[2] {
            let x = if self.graphs[1] { 134.0 * s } else { 4.0 * s };
            chart(ui, x, "Ping", &self.ping_hist, 75.0, 300.0, "75 ms");
        }
        // Le profil : la part de chaque etape de l'image, en barres de couleurs, la plus grosse d'abord.
        if self.graphs[0] {
            let mut shares = self.prof_shares.clone();
            shares.sort_by(|a, b| b.1.total_cmp(&a.1));
            let (pw, x) = (150.0 * s, w - 156.0 * s);
            let y0 = h * 0.42;
            ui.rect(x - 2.0 * s, y0 - 12.0 * s, pw + 4.0 * s, (shares.len().max(1) as f32 * 10.0 + 14.0) * s, back);
            ui.text(x, y0 - 10.0 * s, s, "Profil (une seconde)", WHITE);
            const COLS: [[f32; 4]; 6] = [[0.9, 0.35, 0.3, 1.0], [0.95, 0.75, 0.3, 1.0], [0.45, 0.85, 0.4, 1.0], [0.35, 0.65, 0.95, 1.0], [0.75, 0.45, 0.9, 1.0], [0.7, 0.7, 0.7, 1.0]];
            if shares.is_empty() {
                ui.text(x, y0 + s, s, "mesure en cours...", [0.8, 0.8, 0.8, 1.0]);
            }
            for (i, (name, part)) in shares.iter().enumerate() {
                let y = y0 + i as f32 * 10.0 * s;
                let col = COLS[i.min(5)];
                ui.rect(x, y + 2.0 * s, (pw * 0.4 * part).max(s), 6.0 * s, col);
                ui.text(x + pw * 0.42, y + s, s, &format!("{name} {:.1} %", part * 100.0), col);
            }
        }
    }

    /// G20 : la barre de reperage (LocatorBarRenderer) : un fond sombre, et chaque point de passage a l'angle de sa
    /// direction avec le regard (±60°), de sa couleur, plus petit au loin ; une fleche s'il est au-dessus ou au-dessous
    /// de l'ecran.
    fn locator_bar(&self, ui: &mut Ui, x: f32, y: f32, w: f32, s: f32) {
        use shared::repere as rp;
        ui.rect(x, y, w, 5.0 * s, [0.06, 0.05, 0.08, 0.75]);
        ui.rect(x, y + 2.0 * s, w, s, [0.32, 0.26, 0.36, 0.8]);
        let eye = self.pos + Vec3::Y * self.eye_h();
        let fwd = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
        let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
        let mid = x + w / 2.0;
        let mut list: Vec<&rp::Waypoint> = self.waypoints.iter().collect();
        // Les plus lointains d'abord : les proches passent par-dessus.
        list.sort_by(|a, b| Vec3::from(b.pos).distance(eye).total_cmp(&Vec3::from(a.pos).distance(eye)));
        for wp in list {
            let to = Vec3::from(wp.pos) - eye;
            let angle = to.dot(right).atan2(to.dot(fwd)).to_degrees();
            let Some(dx) = rp::bar_x(angle) else { continue };
            let dist = to.length();
            let c = wp.color;
            let rgba = [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0];
            let cx = mid + dx * w / rp::BAR_W;
            let cy = y + 2.5 * s;
            if wp.style == 0 {
                // Le rond : 9, 7, 5 puis 3 pixels selon la distance.
                let d = (rp::DOT - 2.0 * rp::sprite(0, dist) as f32) * s;
                ui.rect(cx - d / 2.0, cy - d / 2.0, d, d, [0.0, 0.0, 0.0, 0.7]);
                ui.rect(cx - d / 2.0 + s, cy - d / 2.0 + s, d - 2.0 * s, d - 2.0 * s, rgba);
            } else {
                // Le noeud (un ruban de fete) : deux ailes et un coeur.
                for k in 0..4 {
                    let h = (7.0 - 2.0 * k as f32) * s;
                    for side in [-1.0, 1.0] {
                        ui.rect(cx + side * (k as f32 + 1.0) * s - s / 2.0, cy - h / 2.0, s, h, rgba);
                    }
                }
                ui.rect(cx - s, cy - s, 2.0 * s, 2.0 * s, [1.0, 1.0, 1.0, 1.0]);
            }
            // Au-dessus ou au-dessous du champ de vision : une petite fleche.
            let pitch = to.y.atan2((to.x * to.x + to.z * to.z).sqrt());
            let fov = 0.6;
            if pitch - self.pitch > fov {
                ui.rect(cx - s, y - 3.0 * s, 2.0 * s, 2.0 * s, rgba);
            } else if self.pitch - pitch > fov {
                ui.rect(cx - s, y + 6.0 * s, 2.0 * s, 2.0 * s, rgba);
            }
        }
    }

    /// Voiles plein ecran : vignette, eau, coup recu.
    /// G21 : la barre du spectateur (SpectatorGui) : neuf cases a la place de la barre rapide ; d'abord son menu
    /// (1 : se teleporter a un joueur, 9 : fermer), puis les joueurs.
    fn draw_spec_bar(&self, ui: &mut Ui, s: f32) {
        let Some(page) = self.spec_menu else { return };
        let (w, h) = (ui.w, ui.h);
        let cell = 20.0 * s;
        let (bx, by) = (((w - 9.0 * cell) / 2.0).floor(), h - cell - 3.0 * s);
        ui.bevel(bx - 2.0 * s, by - 2.0 * s, 9.0 * cell + 4.0 * s, cell + 4.0 * s, s, [0.1, 0.1, 0.13, 0.75], PANEL_LIGHT, PANEL_DARK);
        let teams = self.spec_teams();
        let mut cells: Vec<String> = vec![String::new(); 9];
        // G34 : une page de noms : leurs deux premieres lettres dans les cases, et la liste au-dessus.
        let mut names = |list: Vec<String>, none: &str| -> String {
            for (k, name) in list.iter().enumerate() {
                cells[k] = name.chars().take(2).collect();
            }
            if list.is_empty() {
                format!("{none} - 9 : fermer")
            } else {
                let v: Vec<String> = list.iter().enumerate().map(|(k, n)| format!("{} {n}", k + 1)).collect();
                format!("{} - 9 : fermer", v.join("  "))
            }
        };
        let help = match page {
            0 => {
                let help = if teams.is_empty() {
                    "1 : se téléporter à un joueur - 9 : fermer"
                } else {
                    "1 : se téléporter à un joueur - 2 : à un membre d'une équipe - 9 : fermer"
                };
                cells[0] = "»".into();
                cells[1] = if teams.is_empty() { String::new() } else { "Éq".into() };
                help.to_string()
            }
            1 => names(self.spec_players().into_iter().map(|p| p.1).collect(), "Personne à rejoindre"),
            2 => names(teams.iter().map(|t| t.1.clone()).collect(), "Aucune équipe"),
            k => names(teams.get(k as usize - 3).map(|t| t.2.iter().map(|p| p.1.clone()).collect()).unwrap_or_default(), "Personne dans cette équipe"),
        };
        cells[8] = "x".into();
        for (i, label) in cells.iter().enumerate() {
            let x = bx + i as f32 * cell;
            slot(ui, x + s, by + s, cell - 2.0 * s, s, i == self.spec_sel);
            if !label.is_empty() {
                ui.text((x + (cell - Ui::text_width(label, s)) / 2.0).floor(), by + 6.0 * s, s, label, WHITE);
            }
        }
        let tw = Ui::text_width(&help, s);
        ui.text(((w - tw) / 2.0).floor(), by - 14.0 * s, s, &help, [1.0, 1.0, 1.0, 1.0]);
    }

    /// G30 : le selecteur de mode (GameModeSwitcherScreen) : quatre cases, creatif (herbe), survie (sabre de fer),
    /// aventure (ezu), spectateur (oeil du Ryujin) ; le mode choisi en haut, « F4 : suivant » en bas.
    fn draw_mode_pick(&self, ui: &mut Ui, s: f32) {
        use shared::rules as r;
        let Some(pick) = self.mode_pick else { return };
        let icons: [(u8, shared::items::Id); 4] = [
            (r::CREATIVE, shared::blocks::GRASS as shared::items::Id),
            (r::SURVIVAL, items::TOOL_BASE + 4 * items::SWORD as shared::items::Id + 2),
            (r::ADVENTURE, items::EZU),
            (r::SPECTATOR, shared::jingu::RYUJIN_ME),
        ];
        let (w, h) = (ui.w, ui.h);
        let (cell, gap) = (26.0 * s, 5.0 * s);
        let total = 4.0 * cell + 3.0 * gap;
        let (bx, by) = (((w - total) / 2.0).floor(), (h * 0.5 - 31.0 * s).floor());
        ui.bevel(bx - 10.0 * s, by - 22.0 * s, total + 20.0 * s, cell + 46.0 * s, s, [0.1, 0.1, 0.13, 0.8], PANEL_LIGHT, PANEL_DARK);
        let name = r::mode_name(pick);
        ui.text(((w - Ui::text_width(name, s)) / 2.0).floor(), by - 14.0 * s, s, name, WHITE);
        for (k, (mode, icon)) in icons.iter().enumerate() {
            let x = bx + k as f32 * (cell + gap);
            slot(ui, x, by, cell, s, *mode == pick);
            ui.icon(x + 5.0 * s, by + 5.0 * s, cell - 10.0 * s, *icon, [1.0; 4]);
        }
        let help = "[ F4 ] Suivant";
        ui.text(((w - Ui::text_width(help, s)) / 2.0).floor(), by + cell + 8.0 * s, s, help, [0.75, 0.75, 0.8, 1.0]);
    }

    /// L'arrivee dans un autre pays : l'ecran, dans la couleur du pays, s'ouvre quand les abords sont la ; son nom en
    /// grand reste un moment.
    fn draw_arrivee(&self, ui: &mut Ui, s: f32) {
        let Some(a) = &self.arrivee else { return };
        let (w, h) = (ui.w, ui.h);
        let rgb = |c: u32, k: f32| [(c >> 16 & 255) as f32 / 255.0 * k, (c >> 8 & 255) as f32 / 255.0 * k, (c & 255) as f32 / 255.0 * k];
        let c = shared::portail::couleurs(a.terre).map_or(0x181420, |c| c[0]);
        let [r, g, b] = rgb(c, 0.22);
        ui.rect(0.0, 0.0, w, h, [r, g, b, a.voile()]);
        let k = a.nom();
        if k <= 0.0 {
            return;
        }
        let nom = shared::terre::nom(a.terre);
        let gros = (s * 6.0).min(w * 0.8 / Ui::text_width(&nom, 1.0).max(1.0));
        let (x, y) = (((w - Ui::text_width(&nom, gros)) / 2.0).floor(), (h * 0.36).floor());
        ui.text(x + gros * 0.5, y + gros * 0.5, gros, &nom, [0.0, 0.0, 0.0, 0.6 * k]);
        ui.text(x, y, gros, &nom, [1.0, 1.0, 1.0, k]);
        if let Some(couleurs) = shared::portail::couleurs(a.terre) {
            // Un filet aux couleurs du pays, qui se deplie sous son nom.
            let l = Ui::text_width(&nom, gros) * 0.6 * (a.t / 0.8).min(1.0);
            let [r, g, b] = rgb(couleurs[1], 1.0);
            ui.rect((w - l) / 2.0, y + gros * 9.5, l, (s * 1.5).max(1.0), [r, g, b, k]);
        }
    }

    fn draw_overlays(&self, ui: &mut Ui) {
        let (w, h) = (ui.w, ui.h);
        // G21 : le voile du torii (Gui.renderPortalOverlay) : son etoffe sur tout l'ecran, d'autant plus opaque que l'on
        // y reste.
        if self.portal_k > 0.0 {
            let mut a = self.portal_k;
            if a < 1.0 {
                a = a * a * a * a * 0.8 + 0.2;
            }
            // G31 : l'etoffe tournoie (comme la texture animee du portail) : un voile qui tourne lentement, et un second,
            // plus pale, en sens contraire.
            let d = (w * w + h * h).sqrt() * 1.1;
            for (speed, k) in [(0.35f32, 1.0f32), (-0.23, 0.45)] {
                let mark = ui.v.len();
                ui.sprite((w - d) / 2.0, (h - d) / 2.0, d, d, self.portal_tile, [1.0, 1.0, 1.0, a * k]);
                ui.transform_since(mark, w / 2.0, h / 2.0, self.clock * speed, 1.0 + 0.05 * (self.clock * 1.3 + k).sin());
            }
        }
        if self.underwater {
            ui.rect(0.0, 0.0, w, h, [0.05, 0.2, 0.55, 0.28]);
        }
        if self.underlava {
            ui.rect(0.0, 0.0, w, h, [0.75, 0.2, 0.02, 0.55]);
        }
        // La vignette assombrit d'autant plus les bords que l'on est dans le noir (Gui.renderVignette) : la lumiere du
        // ciel, selon l'heure, ou celle des blocs.
        let l = self.light_at(self.pos + Vec3::Y * 1.6);
        let day = (((self.time - 12.0) / 24.0 * std::f32::consts::TAU).cos() * 1.5 + 0.5).clamp(0.2, 1.0);
        let bright = (l[0] as f32 / 255.0 * if shared::terre::jour(self.dim) { day } else { 1.0 }).max(l[1] as f32 / 255.0);
        let (e, c) = ([0.0, 0.0, 0.0, 0.16 + 0.3 * (1.0 - bright)], [0.0, 0.0, 0.0, 0.0]);
        let (bx, by) = (w * 0.2, h * 0.24);
        ui.gradient(0.0, 0.0, bx, h, [e, c, c, e]);
        ui.gradient(w - bx, 0.0, bx, h, [c, e, e, c]);
        ui.gradient(0.0, 0.0, w, by, [e, e, c, c]);
        ui.gradient(0.0, h - by, w, by, [c, c, e, e]);
        // La kabocha sculptee sur la tete : on voit par ses yeux, le reste est d'une ecorce orangee.
        let masked = self.armor.first().copied().flatten().is_some_and(|st| st.id == shared::blocks::CARVED_KABOCHA as shared::items::Id);
        if masked && self.cam == 0 {
            let (rind, soft) = ([0.78, 0.4, 0.06, 0.94], [0.78, 0.4, 0.06, 0.0]);
            let (bx, by) = (w * 0.16, h * 0.26);
            ui.rect(0.0, 0.0, w, by, rind);
            ui.rect(0.0, h - by, w, by, rind);
            ui.rect(0.0, by, bx, h - 2.0 * by, rind);
            ui.rect(w - bx, by, bx, h - 2.0 * by, rind);
            // Le nez, entre les deux yeux.
            ui.rect(w * 0.47, by, w * 0.06, h * 0.24, rind);
            ui.gradient(bx, by, w * 0.08, h - 2.0 * by, [rind, soft, soft, rind]);
            ui.gradient(w - bx - w * 0.08, by, w * 0.08, h - 2.0 * by, [soft, rind, rind, soft]);
        }
        // Le froid de la neige poudreuse : le givre gagne les bords de l'ecran a mesure qu'on gele (la tete dedans, un
        // voile blanc en plus).
        if self.frozen > 0 {
            let a = (self.frozen as f32 / shared::kori::FREEZE_TICKS as f32).min(1.0) * 0.75;
            let (e, c) = ([0.86, 0.94, 1.0, a], [0.86, 0.94, 1.0, 0.0]);
            let (bx, by) = (w * 0.22, h * 0.26);
            ui.gradient(0.0, 0.0, bx, h, [e, c, c, e]);
            ui.gradient(w - bx, 0.0, bx, h, [c, e, e, c]);
            ui.gradient(0.0, 0.0, w, by, [e, e, c, c]);
            ui.gradient(0.0, h - by, w, by, [c, c, e, e]);
        }
        if self.underpowder {
            ui.rect(0.0, 0.0, w, h, [0.9, 0.95, 1.0, 0.35]);
        }
        // L'alerte du kyokai : le bord de l'ecran rougit a l'approche du mur (ou du mur qui se resserre).
        if !self.border.untouched() {
            let me = self.abs(self.pos);
            let warn = self.border.warning(me[0], me[2]);
            if warn > 0.0 {
                let (e, c) = ([0.85, 0.05, 0.05, warn * 0.5], [0.85, 0.05, 0.05, 0.0]);
                let (bx, by) = (w * 0.24, h * 0.28);
                ui.gradient(0.0, 0.0, bx, h, [e, c, c, e]);
                ui.gradient(w - bx, 0.0, bx, h, [c, e, e, c]);
                ui.gradient(0.0, 0.0, w, by, [e, e, c, c]);
                ui.gradient(0.0, h - by, w, by, [c, c, e, e]);
            }
        }

        // En feu : les flammes animees du feu montent des deux coins du bas de l'ecran (decalees d'une demi-boucle).
        if self.burning && !self.underlava {
            use crate::pixels::fx;
            let frame = (self.clock * fx::FRAMES as f32) as shared::items::Id;
            let (fw, fh) = (w * 0.56, h * 0.5);
            for (k, x) in [(0, -w * 0.06), (fx::FRAMES / 2, w * 0.5)] {
                ui.sprite(x, h - fh * 0.92, fw, fh, fx::FIRE0 + (frame + k) % fx::FRAMES, [1.0, 1.0, 1.0, 0.9]);
            }
        }
        // Cecite et tenebres : le bord de l'ecran se ferme.
        let dark = if self.fx(shared::effects::BLINDNESS).is_some() {
            0.85
        } else if self.fx(shared::effects::DARKNESS).is_some() {
            0.45 + 0.25 * (self.clock * 1.6).sin().abs()
        } else {
            0.0
        };
        if dark > 0.0 {
            let (e, c) = ([0.0, 0.0, 0.0, dark], [0.0, 0.0, 0.0, 0.0]);
            let (bx, by) = (w * 0.35, h * 0.35);
            ui.gradient(0.0, 0.0, bx, h, [e, c, c, e]);
            ui.gradient(w - bx, 0.0, bx, h, [c, e, e, c]);
            ui.gradient(0.0, 0.0, w, by, [e, e, c, c]);
            ui.gradient(0.0, h - by, w, by, [c, c, e, e]);
        }
    }

    /// Les effets en cours, en haut a droite : une pastille de leur couleur, leur nom, leur niveau et le
    /// temps qui reste (il clignote dans les dix dernieres secondes, comme dans Minecraft).
    /// Les effets en cours, en haut a droite : un ofuda par effet (une rangee pour les bienfaits, une autre pour les
    /// maux), son mon de la couleur de l'effet, son niveau ; il palit quand il lui reste moins de dix secondes. Avec
    /// l'inventaire ouvert, la liste ecrite (nom, niveau, temps).
    /// Les points d'armure et la robustesse du joueur. G99 : les pieces aux modificateurs propres comptent par les
    /// attributs du joueur.
    pub(crate) fn armor_points(&self) -> (f32, f32) {
        let plain: Vec<items::Slot> = self.armor.iter().map(|s| s.filter(|st| crate::kinchaku::rights(st).is_none_or(|r| r.attributes.is_empty()))).collect();
        let (points, toughness, _) = items::defense(&plain);
        let points = points + self.attr(false, self.me, shared::zokusei::ARMOR, 0.0);
        let toughness = toughness + self.attr(false, self.me, shared::zokusei::ARMOR_TOUGHNESS, 0.0);
        (points as f32, toughness as f32)
    }

    fn draw_effects(&self, ui: &mut Ui, s: f32) {
        if self.window == WindowKind::None {
            // La mini-carte (extension) occupe le coin : les ofuda se rangent a sa gauche.
            let right = ui.w - 2.0 * s - self.ext_right(s);
            let (mut good_x, mut bad_x) = (right, right);
            for &(kind, amp, ticks) in &self.effects {
                let Some(d) = shared::effects::def_of(kind) else { continue };
                let good = d.category != shared::effects::Category::Bad;
                let (x, y) = if good {
                    good_x -= 16.0 * s;
                    (good_x, 30.0 * s)
                } else {
                    bad_x -= 16.0 * s;
                    (bad_x, 54.0 * s)
                };
                // Les dix dernieres secondes, l'ofuda palit et revient (EffectRenderingInventoryScreen).
                let a = if ticks >= 0.0 && ticks < 200.0 { 0.35 + 0.65 * ((ticks / 20.0 * std::f32::consts::PI).cos().abs()) } else { 1.0 };
                let col = [((d.color >> 16) & 255) as f32 / 255.0, ((d.color >> 8) & 255) as f32 / 255.0, (d.color & 255) as f32 / 255.0, a];
                // Le papier, son liseré vermillon en haut et en bas, le mon au milieu, le niveau dessous.
                ui.rect(x, y, 14.0 * s, 21.0 * s, [0.15, 0.1, 0.08, 0.7 * a]);
                ui.rect(x + s, y + s, 12.0 * s, 19.0 * s, [0.97, 0.93, 0.82, a]);
                ui.rect(x + s, y + s, 12.0 * s, 2.0 * s, [0.8, 0.12, 0.1, a]);
                ui.rect(x + s, y + 18.0 * s, 12.0 * s, 2.0 * s, [0.8, 0.12, 0.1, a]);
                ui.rect(x + 4.0 * s, y + 5.0 * s, 6.0 * s, 6.0 * s, col);
                ui.rect(x + 3.0 * s, y + 6.0 * s, 8.0 * s, 4.0 * s, col);
                ui.rect(x + 5.0 * s, y + 4.0 * s, 4.0 * s, 8.0 * s, col);
                let lvl = shared::effects::roman(amp);
                ui.text(x + ((14.0 * s - Ui::text_width(&lvl, s * 0.75)) / 2.0).floor(), y + 12.5 * s, s * 0.75, &lvl, [0.2, 0.12, 0.08, a]);
            }
            return;
        }
        let mut y = 34.0 * s;
        for &(kind, amp, ticks) in &self.effects {
            let Some(d) = shared::effects::def_of(kind) else { continue };
            let secs = (ticks / 20.0).max(0.0) as u32;
            let time = if ticks < 0.0 { "**:**".to_string() } else { format!("{}:{:02}", secs / 60, secs % 60) };
            let text = format!("{} {}  {time}", d.name, shared::effects::roman(amp));
            let tw = Ui::text_width(&text, s);
            let x = ui.w - tw - 18.0 * s;
            let fading = ticks >= 0.0 && secs < 10 && (self.clock * 4.0).fract() < 0.5;
            let col = [((d.color >> 16) & 255) as f32 / 255.0, ((d.color >> 8) & 255) as f32 / 255.0, (d.color & 255) as f32 / 255.0, if fading { 0.4 } else { 1.0 }];
            ui.rect(x - 14.0 * s, y - 2.0 * s, tw + 28.0 * s, 11.0 * s, [0.0, 0.0, 0.0, 0.45]);
            ui.rect(x - 11.0 * s, y, 7.0 * s, 7.0 * s, col);
            let good = d.category != shared::effects::Category::Bad;
            ui.text(x, y, s, &text, if good { WHITE } else { [1.0, 0.75, 0.7, 1.0] });
            y += 13.0 * s;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_ui(&self, ui: &mut Ui, inp: &Input, grabbed: bool, backend: &str, meshes: usize, models: &[Model], s: f32) {
        let (w, h) = (ui.w, ui.h);
        self.draw_overlays(ui);
        self.draw_arrivee(ui, s);
        // F1 : en jeu, plus rien par-dessus le monde (ni barre, ni viseur, ni pseudos, ni chat).
        let bare = self.hide_hud && (grabbed || self.relecture.is_some());
        if !bare && !self.ext_hides(crate::extensions::hide::EFFECTS) {
            self.draw_effects(ui, s);
        }

        // Pseudos des autres joueurs, precedes du logo de leur plateforme.
        for (x, y, name, platform) in self.labels.iter().filter(|_| !bare) {
            // Le nom d'une creature (G7) : sans logo.
            if *platform == u8::MAX {
                let tw = Ui::text_width(name, s);
                let left = (x - tw / 2.0).floor();
                ui.rect(left - 2.0 * s, y - 5.0 * s, tw + 4.0 * s, 10.0 * s, [0.0, 0.0, 0.0, 0.25]);
                ui.text(left, y - 4.0 * s, s, name, WHITE);
                continue;
            }
            let tw = Ui::text_width(name, s) + 11.0 * s;
            let left = (x - tw / 2.0).floor();
            ui.rect(left - 2.0 * s, y - 5.0 * s, tw + 4.0 * s, 10.0 * s, [0.0, 0.0, 0.0, 0.4]);
            platform_logo(ui, left, y - 4.0 * s, s, *platform);
            ui.text(left + 11.0 * s, y - 4.0 * s, s, name, WHITE);
        }

        // L'oeil a la tōmegane : tout est noir autour du cercle de la lentille, sans viseur.
        if self.scope > 0.0 {
            let (cx, cy, r) = (w / 2.0, h / 2.0, (w.min(h) * 0.46).floor());
            let step = (2.0 * s).max(1.0);
            let black = [0.0, 0.0, 0.0, 1.0];
            ui.rect(0.0, 0.0, w, (cy - r).max(0.0), black);
            ui.rect(0.0, cy + r, w, (h - cy - r).max(0.0), black);
            let mut y = cy - r;
            while y < cy + r {
                let dy = y + step / 2.0 - cy;
                let half = ((r * r - dy * dy).max(0.0).sqrt() / step).round() * step;
                ui.rect(0.0, y, (cx - half).max(0.0), step, black);
                ui.rect(cx + half, y, (w - cx - half).max(0.0), step, black);
                y += step;
            }
            ui.rect(cx - 0.5 * s, cy - 0.5 * s, s, s, [1.0, 1.0, 1.0, 0.35]);
        }
        // La longue-vue en main, sur la Terre : le vrai nom de ce que l'on regarde.
        let tient = self.inv.get(self.sel).copied().flatten().is_some_and(|st| st.id == shared::items::TOMEGANE);
        if let Some(v) = self.vise_vrai.filter(|_| tient && !bare && grabbed) {
            let (nom, quoi) = v.dire();
            let y = h / 2.0 + 16.0 * s;
            let l = Ui::text_width(&nom, s).max(Ui::text_width(&quoi, s)) + 8.0 * s;
            ui.rect(((w - l) / 2.0).floor(), y, l, 23.0 * s, [0.0, 0.0, 0.0, 0.55]);
            for (k, (t, c)) in [(nom, [1.0, 0.86, 0.36, 1.0]), (quoi, WHITE)].into_iter().enumerate() {
                ui.text(((w - Ui::text_width(&t, s)) / 2.0).floor(), y + (3.0 + 10.0 * k as f32) * s, s, &t, c);
            }
        }
        // Les extensions : boussole, mini-carte, images par seconde, equipement, et celles du joueur.
        self.draw_extensions(ui, s, !bare);
        if bare {
            return;
        }
        use crate::extensions::hide;
        if grabbed && self.scope == 0.0 {
            // Viseur : croix blanche cernee de noir, lisible sur tous les fonds (sauf si une extension le redessine).
            let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
            let cross: &[(f32, [f32; 4])] = if self.ext_hides(hide::CROSSHAIR) { &[] } else { &[(s, [0.0, 0.0, 0.0, 0.5]), (0.0, [1.0, 1.0, 1.0, 0.9])] };
            for &(o, col) in cross {
                ui.rect(cx - 5.0 * s + o, cy - 0.5 * s + o, 10.0 * s, s, col);
                ui.rect(cx - 0.5 * s + o, cy - 5.0 * s + o, s, 10.0 * s, col);
            }
            // Jauge sous le viseur : tension de l'arc, ou retour en garde de l'arme. Doree quand le coup portera a fond.
            let held = self.inv.get(self.sel).copied().flatten().map(|st| st.id);
            let mut weapon = shared::items::weapon(held);
            weapon.speed = self.attack_speed(weapon.speed);
            let gauge = if self.draw_t > 0.0 {
                Some(shared::items::draw_power(self.draw_t as f64) as f32)
            } else if self.shield_off > 0.0 && held == Some(shared::items::SHIELD) {
                // Bouclier abattu par une hache : le temps qu'il reste avant de pouvoir le relever.
                Some(1.0 - self.shield_off / 5.0)
            } else {
                let k = self.since_hit * weapon.speed as f32;
                (weapon.speed < 3.9 && k < 1.0).then_some(k)
            };
            // L'indicateur d'attaque : sous le viseur (reglage 0) ; a cote de la barre rapide (1) ; aucun (2).
            let gauge = gauge.filter(|_| self.attack_indicator == 0 && !self.ext_hides(hide::INDICATOR));
            if let Some(k) = gauge {
                let (gx, gy) = (cx - 8.0 * s, cy + 8.0 * s);
                ui.rect(gx - s, gy - s, 18.0 * s, 4.0 * s, [0.07, 0.06, 0.13, 0.8]);
                let full = k >= 0.92;
                ui.rect(gx, gy, (16.0 * k.clamp(0.0, 1.0)).floor() * s, 2.0 * s, if full { [0.91, 0.73, 0.23, 1.0] } else { [0.9, 0.9, 0.95, 1.0] });
            }
        }

        // G12 : la boite de `/dialogue` : voile sombre, titre, lignes, boutons (« Fermer » s'il n'y en a pas).
        let shown = self.dialog.clone().or_else(|| self.boite_view());
        if let Some((title, lines, buttons)) = &shown {
            ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.55]);
            let big = s * 1.5;
            let mut y = (h / 2.0 - 40.0 * s - lines.len() as f32 * 10.0 * s).max(10.0 * s).floor();
            ui.text(((w - Ui::text_width(title, big)) / 2.0).floor(), y, big, title, WHITE);
            y += 20.0 * s;
            for l in lines.iter().flat_map(|l| crate::chatbox::wrap(l, s, w * 0.7)) {
                ui.text(((w - Ui::text_width(&l, s)) / 2.0).floor(), y, s, &l, WHITE);
                y += 10.0 * s;
            }
            let labels: Vec<String> = if buttons.is_empty() { vec!["Fermer".into()] } else { buttons.clone() };
            for ((x, by, bw, bh), label) in dialog_buttons(w, h, s, labels.len()).into_iter().zip(labels) {
                let hot = inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= by && inp.mouse.1 < by + bh;
                ui.bevel(x, by, bw, bh, s, if hot { [0.45, 0.42, 0.62, 1.0] } else { [0.3, 0.3, 0.36, 1.0] }, PANEL_LIGHT, PANEL_DARK);
                ui.text((x + (bw - Ui::text_width(&label, s)) / 2.0).floor(), by + 6.0 * s, s, &label, WHITE);
            }
        }
        // Un spectateur n'a ni barre rapide, ni vie, ni faim.
        if self.mode == shared::rules::SPECTATOR {
            self.draw_spec_bar(ui, s);
            self.draw_mode_pick(ui, s);
            self.draw_messages(ui, s);
            return self.draw_end(ui, inp, grabbed, backend, meshes, models, s);
        }
        // Barre rapide.
        let cell = 20.0 * s;
        let (bx, by) = (((w - 9.0 * cell) / 2.0).floor(), h - cell - 3.0 * s);
        let bar = [0.1, 0.1, 0.13, 0.75];
        ui.bevel(bx - 2.0 * s, by - 2.0 * s, 9.0 * cell + 4.0 * s, cell + 4.0 * s, s, bar, PANEL_LIGHT, PANEL_DARK);
        for i in 0..9 {
            let x = bx + i as f32 * cell;
            slot(ui, x + s, by + s, cell - 2.0 * s, s, false);
            if let Some(st) = self.inv.get(i).copied().flatten() {
                ui.item(x + 2.0 * s, by + 2.0 * s, 16.0 * s, &st);
            }
        }
        // L'indicateur d'attaque a cote de la barre rapide : une petite epee qui se remplit.
        if self.attack_indicator == 1 && !self.ext_hides(hide::INDICATOR) {
            let held = self.inv.get(self.sel).copied().flatten().map(|st| st.id);
            let mut weapon = shared::items::weapon(held);
            weapon.speed = self.attack_speed(weapon.speed);
            let k = self.since_hit * weapon.speed as f32;
            if weapon.speed < 3.9 && k < 1.0 {
                let (ix, iy) = (bx + 9.0 * cell + 8.0 * s, by + 2.0 * s);
                ui.rect(ix, iy, 16.0 * s, 16.0 * s, [0.07, 0.06, 0.13, 0.8]);
                let fill = (16.0 * k.clamp(0.0, 1.0)).floor() * s;
                ui.rect(ix + 7.0 * s, iy + 16.0 * s - fill, 2.0 * s, fill, [0.9, 0.9, 0.95, 1.0]);
                ui.rect(ix + 4.0 * s, iy + 11.0 * s, 8.0 * s, 1.0 * s, [0.91, 0.73, 0.23, 1.0]);
            }
        }
        // La main gauche, quand elle tient quelque chose : une case a gauche de la barre.
        if let Some(st) = self.offhand {
            let ox = bx - cell - 8.0 * s;
            ui.bevel(ox - 2.0 * s, by - 2.0 * s, cell + 4.0 * s, cell + 4.0 * s, s, bar, PANEL_LIGHT, PANEL_DARK);
            slot(ui, ox + s, by + s, cell - 2.0 * s, s, false);
            ui.item(ox + 2.0 * s, by + 2.0 * s, 16.0 * s, &st);
            if !st.ench.is_empty() {
                let glow = self.glint(11.0);
                ui.rect(ox + 2.0 * s, by + 2.0 * s, 16.0 * s, 16.0 * s, [0.66, 0.36, 1.0, glow]);
            }
        }
        for i in 0..9 {
            if self.inv.get(i).copied().flatten().is_some_and(|st| !st.ench.is_empty()) {
                let glow = self.glint(i as f32);
                ui.rect(bx + i as f32 * cell + 2.0 * s, by + 2.0 * s, 16.0 * s, 16.0 * s, [0.66, 0.36, 1.0, glow]);
            }
        }
        // En selle sur une monture qui saute, la barre de saut remplace l'experience : elle se remplit tant que la
        // touche est tenue.
        // Une extension qui dessine la monture rend sa place a l'experience et a la faim (Better Mount HUD).
        let own_steed = self.ext_hides(hide::MOUNT);
        if self.steed_jumper && !own_steed {
            let (xw, xy) = (9.0 * cell, by - 5.0 * s);
            let charge = self.ride_charge.map_or(0.0, |t| shared::proto::ride_jump((t * shared::TPS as f32).ceil() as u32));
            ui.rect(bx, xy, xw, 2.0 * s, [0.08, 0.05, 0.04, 0.8]);
            ui.rect(bx, xy, (xw * charge.clamp(0.0, 1.0)).floor(), 2.0 * s, [1.0, 0.62, 0.2, 1.0]);
        } else if !self.waypoints.is_empty() && self.clock - self.xp_seen > shared::repere::XP_TICKS as f32 / shared::TPS as f32 {
            // G20 : la barre de reperage prend la place de l'experience (son niveau reste ecrit au-dessus).
            self.locator_bar(ui, bx, by - 5.0 * s, 9.0 * cell, s);
            if self.xp_level > 0 && !shared::rules::invulnerable(self.mode) {
                let text = self.xp_level.to_string();
                let tx = (bx + (9.0 * cell - Ui::text_width(&text, s)) / 2.0).floor();
                let xy = by - 5.0 * s;
                ui.text(tx + s, xy - 8.0 * s + s, s, &text, [0.0, 0.0, 0.0, 0.8]);
                ui.text(tx, xy - 8.0 * s, s, &text, [0.5, 1.0, 0.3, 1.0]);
            }
        } else if !shared::rules::invulnerable(self.mode) && (self.xp_level > 0 || self.xp_progress > 0.0) && !self.ext_hides(hide::XP) {
            let (xw, xy) = (9.0 * cell, by - 5.0 * s);
            ui.rect(bx, xy, xw, 2.0 * s, [0.05, 0.08, 0.05, 0.8]);
            ui.rect(bx, xy, (xw * self.xp_progress.clamp(0.0, 1.0)).floor(), 2.0 * s, [0.5, 1.0, 0.3, 1.0]);
            if self.xp_level > 0 {
                let text = self.xp_level.to_string();
                let tx = (bx + (xw - Ui::text_width(&text, s)) / 2.0).floor();
                ui.text(tx + s, xy - 8.0 * s + s, s, &text, [0.0, 0.0, 0.0, 0.8]);
                ui.text(tx, xy - 8.0 * s, s, &text, [0.5, 1.0, 0.3, 1.0]);
            }
        }
        // Case choisie : cadre clair par-dessus.
        let sx = bx + self.sel as f32 * cell;
        for (x, y, rw, rh) in [
            (sx - s, by - s, cell + 2.0 * s, 2.0 * s),
            (sx - s, by + cell - s, cell + 2.0 * s, 2.0 * s),
            (sx - s, by - s, 2.0 * s, cell + 2.0 * s),
            (sx + cell - s, by - s, 2.0 * s, cell + 2.0 * s),
        ] {
            ui.rect(x, y, rw, rh, [1.0, 0.95, 0.7, 1.0]);
        }

        // Vie a gauche, faim a droite : dix icones de deux points chacune.
        let iy = by - 12.0 * s;
        let mortal = !shared::rules::invulnerable(self.mode);
        // Armure au-dessus de la vie, seulement quand on en porte.
        // G99 : les pieces aux modificateurs propres comptent par les attributs du joueur.
        let points = self.armor_points().0;
        // La vie renforcee ajoute des coeurs, par rangees de dix empilees (plus serrees quand il y en a beaucoup).
        let boost = self.fx(shared::effects::HEALTH_BOOST).map_or(0.0, |a| 4.0 * (a as f32 + 1.0));
        // G20 : la vie maximale de ses attributs.
        let top = self.attr(false, self.me, shared::zokusei::MAX_HEALTH, 20.0) as f32;
        let hearts = ((top + boost) / 2.0).ceil().max(1.0) as usize;
        let rows = hearts.div_ceil(10);
        let spacing = (10.0 - (rows as f32 - 2.0).max(0.0)).max(3.0) * s;
        let lift = (rows - 1) as f32 * spacing;
        // Les coeurs dores de l'absorption, au-dessus de la vie (l'armure monte d'une rangee).
        let gold = if self.absorb > 0.0 && mortal { 10.0 * s + lift } else { lift };
        let (no_health, no_armor) = (self.ext_hides(hide::HEALTH), self.ext_hides(hide::ARMOR));
        if self.absorb > 0.0 && mortal && !no_health {
            for i in 0..((self.absorb / 2.0).ceil() as usize).min(10) {
                let x = bx + i as f32 * 8.0 * s;
                let fill = ((self.absorb - i as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
                ui.hud(x, iy - gold, s, t::HEART_EMPTY, 0, 9, WHITE);
                ui.hud(x, iy - gold, s, t::HEART_GOLD, 0, if fill < 1.0 { 5 } else { 9 }, WHITE);
            }
        }
        if points > 0.0 && mortal && !no_armor {
            for i in 0..10 {
                let x = bx + i as f32 * 8.0 * s;
                ui.hud(x, iy - 10.0 * s - gold, s, t::ARMOR_EMPTY, 0, 9, WHITE);
                let fill = ((points - i as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
                if fill > 0.0 {
                    ui.hud(x, iy - 10.0 * s - gold, s, t::ARMOR, 0, if fill < 1.0 { 5 } else { 9 }, WHITE);
                }
            }
        }
        // G16 : sous regeneration, une vague souleve les coeurs l'un apres l'autre (tickCount % ceil(vie max + 5)) ;
        // blesse ou soigne, ils clignotent tous les trois ticks, la vie perdue encore dessinee en pale.
        let ticks = (self.clock * 20.0) as i64;
        let regen_at = self.fx(shared::effects::REGENERATION).map(|_| (ticks % (20.0 + boost + 5.0).ceil() as i64) as usize);
        let blink = self.hp_blink > 0.0 && ((self.hp_blink * 20.0) as i32 / 3) % 2 == 1;
        for k in (0..hearts).filter(|_| mortal && !no_health) {
            let (i, row) = (k % 10, k / 10);
            let y = iy - row as f32 * spacing - if regen_at == Some(k) { 2.0 * s } else { 0.0 };
            // Les coeurs tremblent quand la vie est basse : 4 points au plus (Gui.renderHearts).
            let shake = if self.hp <= 4.0 { ((self.clock * 14.0 + k as f32 * 1.7).sin() * s).round() } else { 0.0 };
            let x = bx + i as f32 * 8.0 * s;
            ui.hud(x, y + shake, s, t::HEART_EMPTY, 0, 9, if blink { [1.0, 1.0, 1.0, 0.6] } else { WHITE });
            let fill = ((self.hp - k as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
            let lost = ((self.hp_lost - k as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
            if blink && lost > fill {
                ui.hud(x, y + shake, s, t::HEART, 0, if lost < 1.0 { 5 } else { 9 }, [1.0, 0.85, 0.85, 0.55]);
            }
            if fill > 0.0 {
                // Empoisonne : les coeurs virent au vert.
                // Mode extreme : des coeurs sombres, pour se rappeler qu'il n'y en aura pas d'autres.
                // Malediction tatari : des coeurs noirs ; poison : des coeurs verts.
                let heart = if self.fx(shared::effects::WITHER).is_some() {
                    t::HEART_WITHER
                } else if self.fx(shared::effects::POISON).is_some() {
                    t::HEART_POISON
                } else {
                    t::HEART
                };
                // Gele tout a fait (la neige poudreuse) : des coeurs de givre.
                let tint = if shared::kori::frozen(self.frozen) && heart == t::HEART {
                    [0.55, 0.82, 1.0, 1.0]
                } else if self.rules.hardcore && heart == t::HEART {
                    [0.72, 0.42, 0.62, 1.0]
                } else {
                    WHITE
                };
                ui.hud(x, y + shake, s, heart, 0, if fill < 1.0 { 5 } else { 9 }, tint);
            }
        }
        // En selle sur une monture vivante, ses coeurs remplacent la faim, par rangees de dix vers le haut.
        if let Some([hp, max]) = self.steed_hp.filter(|_| !own_steed) {
            for k in 0..((max / 2.0).ceil() as usize).min(30) {
                let fx = bx + 9.0 * cell - 8.0 * s - (k % 10) as f32 * 8.0 * s;
                let fy = iy - (k / 10) as f32 * 10.0 * s;
                ui.hud(fx, fy, s, t::HEART_EMPTY, 0, 9, WHITE);
                let fill = ((hp - k as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
                if fill > 0.0 {
                    ui.hud(fx, fy, s, t::HEART, 0, if fill < 1.0 { 5 } else { 9 }, [1.0, 0.78, 0.6, 1.0]);
                }
            }
        }
        // G16 : sans saturation, les onigiris tremblent d'un point, d'autant plus souvent que la faim est basse
        // (tickCount % (faim * 3 + 1) == 0, Gui.renderFood).
        let jitter = self.sat_empty && ticks % (self.hunger.max(0.0) as i64 * 3 + 1) == 0;
        for i in (0..10).filter(|_| mortal && (self.steed_hp.is_none() || own_steed) && !self.ext_hides(hide::FOOD)) {
            let fx = bx + 9.0 * cell - 8.0 * s - i as f32 * 8.0 * s;
            let iy = if jitter { iy + ((shared::util::hash(ticks as i32, i as i32, 77, 16) % 3) as f32 - 1.0) * s } else { iy };
            ui.hud(fx, iy, s, t::FOOD_EMPTY, 0, 9, WHITE);
            let fill = ((self.hunger - i as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
            if fill > 0.0 {
                // Effet de faim : les onigiris verdissent.
                let tint = if self.fx(shared::effects::HUNGER).is_some() { [0.7, 0.85, 0.4, 1.0] } else { WHITE };
                if fill < 1.0 {
                    ui.hud(fx, iy, s, t::FOOD, 4, 5, tint);
                } else {
                    ui.hud(fx, iy, s, t::FOOD, 0, 9, tint);
                }
            }
        }
        // La soif d'un vrai corps : dix gouttes au-dessus de la faim.
        let soif = self.eau_du_corps >= 0.0 && mortal && self.steed_hp.is_none() && !self.ext_hides(hide::FOOD);
        for i in (0..10).filter(|_| soif) {
            let x = bx + 9.0 * cell - 8.0 * s - i as f32 * 8.0 * s;
            let y = iy - 10.0 * s;
            ui.hud(x, y, s, t::GOUTTE, 0, 9, [0.22, 0.2, 0.32, 1.0]);
            let plein = ((self.eau_du_corps - i as f32 * 2.0) / 2.0).clamp(0.0, 1.0);
            if plein >= 0.75 {
                ui.hud(x, y, s, t::GOUTTE, 0, 9, WHITE);
            } else if plein > 0.0 {
                ui.hud(x, y, s, t::GOUTTE, 4, 5, WHITE);
            }
        }
        // Bulles d'air sous l'eau.
        if self.air < 10.0 && mortal && !self.ext_hides(hide::AIR) {
            for i in 0..self.air.ceil().max(0.0) as usize {
                let x = bx + 9.0 * cell - 8.0 * s - i as f32 * 8.0 * s;
                ui.hud(x, iy - if soif { 20.0 } else { 10.0 } * s, s, t::BUBBLE, 0, 9, WHITE);
            }
        }
        if self.name_t > 0.0 && !self.ext_hides(hide::ITEM_NAME) {
            if let Some(st) = self.inv.get(self.sel).copied().flatten() {
                let name = crate::kinchaku::label(&st);
                let a = (self.name_t / 0.5).min(1.0);
                ui.text((w - Ui::text_width(&name, s)) / 2.0, iy - 14.0 * s, s, &name, [1.0, 1.0, 1.0, a]);
                // G11 : ce que l'objet permet de casser et ce sur quoi il se pose en aventure (can_break, can_place_on).
                if let Some(r) = crate::kinchaku::rights(&st) {
                    let list = |v: &[shared::items::Id]| v.iter().map(|b| items::name(*b)).collect::<Vec<_>>().join(", ");
                    let mut lines = Vec::new();
                    if !r.can_break.is_empty() {
                        lines.push(format!("Peut casser : {}", list(&r.can_break)));
                    }
                    if !r.can_place_on.is_empty() {
                        lines.push(format!("Se pose sur : {}", list(&r.can_place_on)));
                    }
                    for (k, line) in lines.iter().enumerate() {
                        ui.text((w - Ui::text_width(line, s)) / 2.0, iy - (26.0 + 11.0 * k as f32) * s, s, line, [0.7, 0.7, 0.75, a]);
                    }
                }
            }
        }
        self.draw_messages(ui, s);
        // Barre de vie du boss.
        if let Some((hp, kind)) = self.boss {
            let (bw, bh) = ((w * 0.4).floor(), 5.0 * s);
            let (x, y) = (((w - bw) / 2.0).floor(), 16.0 * s + self.ext_top(s));
            // Le Ryujin en mauve, Orochi en rouge sang.
            let (title, ink, bar) = if kind == shared::usa::betes::BALEINE_BLANCHE { ("La Baleine blanche", [0.86, 0.95, 1.0, 1.0], [0.78, 0.88, 0.94, 1.0]) } else if kind == shared::usa::betes::MARTEAU_VAPEUR { ("Le Marteau à vapeur", [1.0, 0.78, 0.5, 1.0], [0.9, 0.46, 0.16, 1.0]) } else if kind == shared::mobs::OROCHI { ("Orochi, le serpent aux trois têtes", [1.0, 0.55, 0.5, 1.0], [0.75, 0.12, 0.2, 1.0]) } else { ("Ryûjin, dragon de Takamagahara", [0.9, 0.6, 1.0, 1.0], [0.72, 0.25, 0.9, 1.0]) };
            ui.text((w - Ui::text_width(title, s)) / 2.0, y - 11.0 * s, s, title, ink);
            ui.bevel(x - s, y - s, bw + 2.0 * s, bh + 2.0 * s, s, [0.0, 0.0, 0.0, 0.7], PANEL_DARK, PANEL_LIGHT);
            ui.rect(x, y, bw * hp.clamp(0.0, 1.0), bh, bar);
        }
        // La barre du raid : rouge, sous celle du boss s'il y en a un.
        if let Some((progress, title)) = &self.raid {
            let (bw, bh) = ((w * 0.4).floor(), 5.0 * s);
            let y = if self.boss.is_some() { 36.0 * s } else { 16.0 * s } + self.ext_top(s);
            let x = ((w - bw) / 2.0).floor();
            ui.text((w - Ui::text_width(title, s)) / 2.0, y - 11.0 * s, s, title, [1.0, 0.55, 0.5, 1.0]);
            ui.bevel(x - s, y - s, bw + 2.0 * s, bh + 2.0 * s, s, [0.0, 0.0, 0.0, 0.7], PANEL_DARK, PANEL_LIGHT);
            ui.rect(x, y, bw * progress.clamp(0.0, 1.0), bh, [0.85, 0.18, 0.2, 1.0]);
        }
        // G12 : les barres de /barre, sous celles du boss et du raid.
        let mut by = 16.0 * s + self.ext_top(s) + if self.boss.is_some() { 20.0 * s } else { 0.0 } + if self.raid.is_some() { 20.0 * s } else { 0.0 };
        for (title, progress, color, style) in &self.bars {
            let (bw, bh) = ((w * 0.4).floor(), 5.0 * s);
            let x = ((w - bw) / 2.0).floor();
            let ink: [f32; 4] = match color {
                0 => [0.93, 0.45, 0.75, 1.0],
                1 => [0.25, 0.6, 0.95, 1.0],
                2 => [0.85, 0.18, 0.2, 1.0],
                3 => [0.3, 0.85, 0.3, 1.0],
                4 => [0.95, 0.85, 0.25, 1.0],
                5 => [0.65, 0.3, 0.9, 1.0],
                _ => [0.95, 0.95, 0.95, 1.0],
            };
            ui.text((w - Ui::text_width(title, s)) / 2.0, by - 11.0 * s, s, title, WHITE);
            ui.bevel(x - s, by - s, bw + 2.0 * s, bh + 2.0 * s, s, [0.0, 0.0, 0.0, 0.7], PANEL_DARK, PANEL_LIGHT);
            ui.rect(x, by, bw * progress.clamp(0.0, 1.0), bh, ink);
            // Les crans du style : 6, 10, 12 ou 20 parts.
            let notches = [0, 6, 10, 12, 20].get(*style as usize).copied().unwrap_or(0);
            for k in 1..notches {
                ui.rect((x + bw * k as f32 / notches as f32).floor(), by, s, bh, [0.0, 0.0, 0.0, 0.55]);
            }
            by += 20.0 * s;
        }
        // G31 : l'avancement du minage ne se voit plus qu'aux fissures du bloc, comme dans Minecraft.

        self.draw_end(ui, inp, grabbed, backend, meshes, models, s);
    }

    /// Message d'information au milieu de l'ecran (mode de jeu, entree dans un monde...).
    fn draw_messages(&self, ui: &mut Ui, s: f32) {
        let (w, h) = (ui.w, ui.h);
        if let Some((text, left)) = &self.info {
            let a = left.min(1.0);
            let tw = Ui::text_width(text, s);
            ui.rect((w - tw) / 2.0 - 4.0 * s, h * 0.25 - 3.0 * s, tw + 8.0 * s, 14.0 * s, [0.0, 0.0, 0.0, 0.4 * a]);
            ui.text((w - tw) / 2.0, h * 0.25, s, text, [1.0, 0.95, 0.6, a]);
        }
    }

    /// Ce qui se dessine par-dessus tout, quel que soit le mode : informations, fenetre ouverte, messages de fin.
    #[allow(clippy::too_many_arguments)]
    fn draw_end(&self, ui: &mut Ui, inp: &Input, grabbed: bool, backend: &str, meshes: usize, models: &[Model], s: f32) {
        let (w, h) = (ui.w, ui.h);
        let _ = grabbed;
        self.draw_extensions_late(ui);
        self.draw_chat(ui, inp.mouse, s);
        // L'ecran d'ecriture d'un panneau, par-dessus le jeu.
        if let Some(ed) = &self.sign_edit {
            ed.draw(ui, s, self.clock, inp.mouse);
        }
        // Le livre ouvert.
        if let Some(b) = &self.book {
            b.draw(ui, s, self.clock, inp.mouse);
        }
        // L'ecran d'un hinagata.
        if let Some(sc) = &self.hinagata {
            sc.draw(ui, s, self.clock, inp.mouse);
        }
        if let Some(sc) = &self.meirei {
            sc.draw(ui, s, self.clock, inp.mouse);
        }
        if let Some(sc) = &self.kumiki {
            sc.draw(ui, s, self.clock, inp.mouse);
        }
        if self.bureau.ouvert {
            if let Some(u) = self.bureau.dessin.borrow_mut().take() {
                ui.poser(u);
            }
        } else if self.mains.is_some() {
            let l = crate::redire(shared::usa::dits::dit("Tape sur ton clavier. Tab : Esc de l'ordinateur. Échap : lâcher.", &[]));
            let (lw, y) = (crate::ui::Ui::text_width(&l, s), (h - 48.0 * s).floor());
            ui.rect((w - lw) / 2.0 - 4.0 * s, y - 3.0 * s, lw + 8.0 * s, 14.0 * s, [0.05, 0.05, 0.07, 0.75]);
            ui.text(((w - lw) / 2.0).floor(), y, s, &l, [1.0, 0.78, 0.4, 1.0]);
        } else if let Some(l) = self.compteur().filter(|_| self.mesure.is_none() && self.oscillo.is_none()) {
            let (lw, y) = (crate::ui::Ui::text_width(&l, s), (h - 62.0 * s).floor());
            ui.rect((w - lw) / 2.0 - 4.0 * s, y - 3.0 * s, lw + 8.0 * s, 14.0 * s, [0.05, 0.05, 0.07, 0.6]);
            ui.text(((w - lw) / 2.0).floor(), y, s, &l, [0.92, 0.95, 1.0, 1.0]);
        } else if let Some(m) = &self.mesure {
            crate::atelier::multimetre(ui, s, m);
        } else if let Some(m) = &self.oscillo {
            crate::atelier::oscilloscope(ui, s, m);
        }
        if let Some(sc) = &self.kensa {
            sc.draw(ui, s, self.clock, inp.mouse);
        }
        if let Some(sc) = &self.shiken {
            sc.draw(ui, s, self.clock, inp.mouse);
        }
        // Chat vocal : qui parle en ce moment (soi-meme compris).
        let mut talkers: Vec<String> = self.others.values().filter(|r| r.talk > 0.0).map(|r| r.name.clone()).collect();
        talkers.sort_unstable();
        if self.mic_live {
            talkers.insert(0, "Vous".to_string());
        }
        for (k, name) in talkers.iter().enumerate() {
            let line = format!("(( {name} ))");
            let (tx, ty) = (w - Ui::text_width(&line, s) - 8.0 * s, 30.0 * s + k as f32 * 12.0 * s);
            ui.rect(tx - 3.0 * s, ty - 2.0 * s, Ui::text_width(&line, s) + 6.0 * s, 11.0 * s, [0.0, 0.0, 0.02, 0.5]);
            ui.text(tx, ty, s, &line, if name == "Vous" { [0.6, 1.0, 0.6, 1.0] } else { [1.0, 0.9, 0.5, 1.0] });
        }
        if self.debug && self.ext_hides(crate::extensions::hide::DEBUG) {
            // Une extension remplace l'ecran d'informations.
        } else if self.debug {
            self.draw_debug(ui, backend, meshes, s, true);
        } else if self.debug_rules.contains(&1) && !self.hide_hud {
            // G21 : les lignes « toujours » se montrent sans F3.
            self.draw_debug(ui, backend, meshes, s, false);
        }

        self.ext_hover.set(None);
        self.ext_slots.borrow_mut().clear();
        if self.window != WindowKind::None {
            self.draw_window(ui, inp, models, s);
        }
        // Les extensions dessinent par-dessus l'ecran du jeu ouvert, et leurs propres fenetres.
        self.draw_extensions_over(ui, s);
        // G21 : le generique de fin, par-dessus tout : il monte du bas de l'ecran, Echap le passe.
        if let Some(t) = self.credits {
            ui.rect(0.0, 0.0, w, h, [0.02, 0.01, 0.05, 1.0]);
            let mut y = h - t * 14.0 * s;
            for line in CREDITS {
                if y > -12.0 * s && y < h {
                    ui.text(((w - Ui::text_width(line, s)) / 2.0).floor(), y.floor(), s, line, WHITE);
                }
                y += 12.0 * s;
            }
        }

        // Le titre (/titre) et son sous-titre : ils apparaissent, restent et partent selon leurs trois durees (10, 70 et
        // 20 ticks par defaut) ; le titre en quatre fois plus grand, au-dessus du milieu ; le sous-titre en deux fois.
        if let Some((text, t)) = &self.title {
            let [fin, stay, fout] = self.title_times;
            let a = if *t < fin { t / fin.max(1e-3) } else if *t < fin + stay { 1.0 } else { ((fin + stay + fout - t) / fout.max(1e-3)).clamp(0.0, 1.0) };
            let big = s * 4.0;
            let x = ((w - Ui::text_width(text, big)) / 2.0).floor();
            let y = (h / 2.0 - 12.0 * big).floor();
            ui.text(x + big * 0.5, y + big * 0.5, big, text, [0.0, 0.0, 0.0, 0.6 * a]);
            ui.text(x, y, big, text, [1.0, 1.0, 1.0, a]);
            if let Some(sub) = &self.subtitle {
                let mid = s * 2.0;
                let x = ((w - Ui::text_width(sub, mid)) / 2.0).floor();
                let y = (h / 2.0 + 2.0 * mid).floor();
                ui.text(x + mid * 0.5, y + mid * 0.5, mid, sub, [0.0, 0.0, 0.0, 0.6 * a]);
                ui.text(x, y, mid, sub, [1.0, 1.0, 1.0, a]);
            }
        }
        // Le message au-dessus de la barre rapide (/titre ... barre) : trois secondes, la derniere en s'effacant.
        if let Some((text, t)) = &self.actionbar {
            let a = (3.0 - t).clamp(0.0, 1.0);
            let x = ((w - Ui::text_width(text, s)) / 2.0).floor();
            ui.text(x + s * 0.5, h - 68.0 * s + s * 0.5, s, text, [0.0, 0.0, 0.0, 0.6 * a]);
            ui.text(x, h - 68.0 * s, s, text, [1.0, 1.0, 1.0, a]);
        }
        // Les sous-titres des sons, en bas a droite (Minecraft les y met aussi) : le plus recent en bas, une fleche
        // du cote d'ou vient le son, le texte qui palit en trois secondes.
        let subs = crate::audio::subtitles();
        if !subs.is_empty() && self.joined {
            let lh = 10.0 * s;
            let tw = subs.iter().map(|(t, _, _)| Ui::text_width(t, s)).fold(0.0f32, f32::max);
            let aw = Ui::text_width("<", s);
            let bw = (tw + 2.0 * aw + 14.0 * s).floor();
            // L'equipement (extension) tient le coin : les sous-titres montent au-dessus.
            let x = w - bw - 2.0 * s;
            let y0 = h - 36.0 * s - lh * subs.len() as f32 - (self.ext_gear_size(s).0 - 30.0 * s).max(0.0);
            for (k, (text, side, age)) in subs.iter().enumerate() {
                let y = (y0 + k as f32 * lh).floor();
                let c = 0.55 + 0.45 * (1.0 - age / crate::audio::SUB_TIME).clamp(0.0, 1.0);
                ui.rect(x, y, bw, lh, [0.0, 0.0, 0.0, 0.8 * self.text_bg.max(0.25)]);
                let col = [c, c, c, 1.0];
                ui.text((x + (bw - Ui::text_width(text, s)) / 2.0).floor(), y + 1.5 * s, s, text, col);
                match side {
                    -1 => ui.text(x + 3.0 * s, y + 1.5 * s, s, "<", col),
                    1 => ui.text(x + bw - aw - 3.0 * s, y + 1.5 * s, s, ">", col),
                    _ => {}
                }
            }
        }
        // L'annonce du morceau qui commence, en haut a gauche, cinq secondes (en glissant a l'entree et a la sortie).
        if self.music_toast == 2 && self.joined && !self.debug {
            if let Some((title, age)) = crate::audio::now_playing().filter(|n| n.1 < 5.0) {
                let line = format!("♪ {title}");
                let tw = Ui::text_width(&line, s) + 12.0 * s;
                let slide = (age / 0.4).min(1.0).min((5.0 - age) / 0.4).clamp(0.0, 1.0);
                let x = (4.0 * s - (1.0 - slide) * (tw + 8.0 * s)).floor();
                // Sous ce que les extensions ont mis en haut a gauche (le compteur d'images).
                let y = if self.ext_top_left(s) > 0.0 { (self.ext_top_left(s) + 2.0 * s).floor() } else { 4.0 * s };
                ui.rect(x, y, tw, 14.0 * s, [0.08, 0.06, 0.12, 0.85]);
                ui.rect(x, y, 2.0 * s, 14.0 * s, [0.85, 0.2, 0.2, 1.0]);
                ui.text(x + 7.0 * s, y + 3.5 * s, s, &line, [1.0, 0.92, 0.7, 1.0]);
            }
        }
        // Les exploits tombes : un rouleau glisse en haut a droite, cinq secondes chacun, l'un apres l'autre.
        self.draw_exploit_toasts(ui, s);
        // G16 : l'indicateur de sauvegarde, en bas a droite : un petit eventail qui tourne, puis s'efface
        // (showAutosaveIndicator).
        if self.saving_t > 0.0 && self.joined && !self.bureau.ouvert {
            let a = self.saving_t.min(0.5) / 0.5;
            let (cx, cy) = (w - 14.0 * s - self.ext_gear_size(s).1, h - 14.0 * s);
            let turn = self.clock * 6.0;
            for k in 0..5 {
                let ang = turn + k as f32 * 0.5;
                let (dx, dy) = (ang.cos() * 5.0 * s, ang.sin() * 5.0 * s);
                ui.rect((cx + dx - s).floor(), (cy + dy - s).floor(), 2.0 * s, 2.0 * s, [0.95, 0.35 + 0.1 * k as f32, 0.3, a]);
            }
            ui.rect(cx - s, cy - s, 2.0 * s, 2.0 * s, [0.3, 0.2, 0.15, a]);
            let label = "Sauvegarde";
            ui.text((cx - 9.0 * s - Ui::text_width(label, s)).floor(), cy - 4.0 * s, s, label, [1.0, 1.0, 1.0, a]);
        }
        // La liste des joueurs, tant qu'on tient Tab (le registre du temple) : vingt noms par colonne, le logo de la
        // plateforme, la latence en cinq barres ; les spectateurs en gris.
        if (inp.down(winit::keyboard::KeyCode::Tab) || self.show_tab) && !self.typing() && self.joined && !self.tab.is_empty() && !self.ext_hides(crate::extensions::hide::PLAYERS) {
            self.draw_tab(ui, s);
        }
        // Le tableau des scores, sur la droite : le titre, puis les joueurs du plus haut score au plus bas.
        if let Some((title, lines)) = &self.sidebar {
            let lh = 10.0 * s;
            let width = std::iter::once(Ui::text_width(title, s)).chain(lines.iter().map(|(n, v)| Ui::text_width(&format!("{n}  {v}"), s))).fold(0.0f32, f32::max) + 12.0 * s;
            let (x, y) = (w - width - 4.0 * s, (h * 0.35).floor());
            ui.rect(x, y, width, lh * (lines.len() as f32 + 1.0) + 6.0 * s, [0.0, 0.0, 0.0, 0.4]);
            ui.text(x + ((width - Ui::text_width(title, s)) / 2.0).floor(), y + 2.0 * s, s, title, [1.0, 0.9, 0.6, 1.0]);
            for (k, (name, v)) in lines.iter().enumerate() {
                let ly = y + lh * (k as f32 + 1.0) + 3.0 * s;
                ui.text(x + 4.0 * s, ly, s, name, WHITE);
                let sv = v.to_string();
                ui.text(x + width - Ui::text_width(&sv, s) - 4.0 * s, ly, s, &sv, [1.0, 0.4, 0.4, 1.0]);
            }
        }
        // Couche dans le futon : l'ecran s'assombrit en cinq secondes, et l'on sait comment se lever.
        if self.sleep_at.is_some() {
            let a = (self.sleep_t / 5.0).min(1.0) * 0.85;
            ui.rect(0.0, 0.0, w, h, [0.02, 0.02, 0.07, a]);
            let hint = "Maj ou Échap : se lever";
            ui.text(((w - Ui::text_width(hint, s)) / 2.0).floor(), h - 60.0 * s, s, hint, [0.85, 0.85, 0.95, 1.0]);
        }
        let dead = self.dead();
        let msg: Option<(String, &str)> = if let Some(l) = &self.lost {
            Some((l.clone(), "Échap pour ouvrir le menu"))
        } else if !self.joined {
            Some(("Connexion au serveur...".to_string(), ""))
        } else if dead {
            self.draw_death(ui, inp, s);
            None
        } else {
            None
        };
        if let Some((title, sub)) = msg {
            let s2 = s * 2.0;
            let bg = if dead { [0.45, 0.0, 0.0, 0.55] } else { [0.0, 0.0, 0.0, 0.5] };
            // Un message court s'ecrit en grand ; un long (motif d'un refus) passe en petit, sur plusieurs lignes.
            let (ts, lines) = if Ui::text_width(&title, s2) <= w - 16.0 * s {
                (s2, vec![title])
            } else {
                (s, crate::chatbox::wrap(&title, s, w - 40.0 * s))
            };
            let step = if ts > s { 22.0 * s } else { 11.0 * s };
            let top = h / 2.0 - 30.0 * s;
            ui.rect(0.0, top, w, 28.0 * s + step * lines.len() as f32, bg);
            for (k, line) in lines.iter().enumerate() {
                ui.text((w - Ui::text_width(line, ts)) / 2.0, top + 8.0 * s + step * k as f32, ts, line, WHITE);
            }
            ui.text((w - Ui::text_width(sub, s)) / 2.0, top + 12.0 * s + step * lines.len() as f32, s, sub, [0.9, 0.9, 0.9, 1.0]);
        }
    }
}

/// Les deux boutons de l'ecran de mort : (x, y, largeur, hauteur) de « Reapparaitre » et de « Ecran titre ».
/// G12 : les boutons de la boite de `/dialogue`, empiles sous le texte.
pub fn dialog_buttons(w: f32, h: f32, s: f32, n: usize) -> Vec<(f32, f32, f32, f32)> {
    let (bw, bh) = (200.0 * s, 20.0 * s);
    let x = ((w - bw) / 2.0).floor();
    let top = (h / 2.0 + 10.0 * s).floor();
    (0..n).map(|k| (x, top + k as f32 * 24.0 * s, bw, bh)).collect()
}

pub fn death_buttons(w: f32, h: f32, s: f32) -> [(f32, f32, f32, f32); 2] {
    let (bw, bh) = (200.0 * s, 20.0 * s);
    let x = ((w - bw) / 2.0).floor();
    let y = (h / 4.0 + 72.0 * s).floor();
    [(x, y, bw, bh), (x, y + 24.0 * s, bw, bh)]
}

impl App {
    /// L'ecran de mort (DeathScreen) : le voile rouge qui monte, « Vous etes mort ! » en grand (« Partie terminee ! » en
    /// extreme), la cause, le score, et les deux boutons, actifs au bout d'une seconde.
    fn draw_death(&self, ui: &mut Ui, inp: &Input, s: f32) {
        let (w, h) = (ui.w, ui.h);
        let k = (self.death_t / 1.0).min(1.0);
        ui.gradient(0.0, 0.0, w, h, [[0.31, 0.0, 0.0, 0.38 * k], [0.31, 0.0, 0.0, 0.38 * k], [0.63, 0.12, 0.12, 0.63 * k], [0.63, 0.12, 0.12, 0.63 * k]]);
        let big = s * 2.0;
        let head = if self.rules.hardcore { "Partie terminée !" } else { "Vous êtes mort !" };
        let y = (h / 4.0 - 10.0 * s).floor();
        ui.text(((w - Ui::text_width(head, big)) / 2.0).floor(), y, big, head, WHITE);
        if let Some((cause, score)) = &self.died {
            let lines = crate::chatbox::wrap(cause, s, w - 40.0 * s);
            for (i, l) in lines.iter().enumerate() {
                ui.text(((w - Ui::text_width(l, s)) / 2.0).floor(), y + 26.0 * s + i as f32 * 10.0 * s, s, l, WHITE);
            }
            let sc = format!("Score : {score}");
            ui.text(((w - Ui::text_width(&sc, s)) / 2.0).floor(), y + 52.0 * s, s, &sc, [1.0, 1.0, 0.33, 1.0]);
        }
        let ready = self.death_t >= 1.0;
        let again = if self.rules.hardcore { "Mode spectateur" } else { "Réapparaître" };
        let out = if self.death_confirm { "Confirmer : écran titre ?" } else { "Écran titre" };
        for ((x, y, bw, bh), label) in death_buttons(w, h, s).into_iter().zip([again, out]) {
            let hot = ready && inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= y && inp.mouse.1 < y + bh;
            let fill = if !ready { [0.2, 0.2, 0.22, 0.8] } else if hot { [0.45, 0.42, 0.62, 1.0] } else { [0.3, 0.3, 0.36, 1.0] };
            ui.bevel(x, y, bw, bh, s, fill, PANEL_LIGHT, PANEL_DARK);
            let col = if ready { WHITE } else { [0.72, 0.74, 0.8, 1.0] };
            ui.text(((x + (bw - Ui::text_width(label, s)) / 2.0)).floor(), y + 6.0 * s, s, label, col);
        }
    }

    /// Le registre des presences (PlayerTabOverlay).
    /// Les rouleaux des exploits tombes (ToastComponent) : 160 de large, l'objet a gauche, la sorte et le titre.
    fn draw_exploit_toasts(&self, ui: &mut Ui, s: f32) {
        use shared::emaki::Frame;
        let now = self.now();
        let mut free_at = 0.0f32;
        let (tw, th) = (160.0 * s, 32.0 * s);
        let top = self.ext_toasts_top(s);
        // G16 : la duree des notifications se regle (notificationDisplayTime).
        let life = 5.0 * self.toast_time;
        for (e, t) in &self.exploit_toasts {
            let start = t.max(free_at);
            free_at = start + life;
            let age = now - start;
            if !(0.0..life).contains(&age) {
                continue;
            }
            let slide = (age / 0.3).min(1.0).min((life - age) / 0.3).clamp(0.0, 1.0);
            let x = (ui.w - 4.0 * s - tw * slide).floor();
            // Sous la languette des amis, ou sous la mini-carte.
            let y = top;
            let (head, col) = match e.frame {
                Frame::Task => ("Exploit accompli !", [1.0, 0.86, 0.36, 1.0]),
                Frame::Goal => ("But atteint !", [1.0, 0.86, 0.36, 1.0]),
                Frame::Challenge => ("Épreuve relevée !", [0.85, 0.55, 1.0, 1.0]),
            };
            ui.bevel(x, y, tw, th, s, [0.1, 0.07, 0.12, 0.95], [0.55, 0.42, 0.2, 1.0], [0.25, 0.16, 0.08, 1.0]);
            // Les deux baguettes du rouleau, a ses bords.
            ui.rect(x, y - s, 3.0 * s, th + 2.0 * s, [0.6, 0.2, 0.15, 1.0]);
            ui.rect(x + tw - 3.0 * s, y - s, 3.0 * s, th + 2.0 * s, [0.6, 0.2, 0.15, 1.0]);
            ui.icon(x + 8.0 * s, y + 8.0 * s, 16.0 * s, e.icon, WHITE);
            ui.text(x + 30.0 * s, y + 6.0 * s, s, head, col);
            ui.text(x + 30.0 * s, y + 18.0 * s, s, e.title, WHITE);
        }
        // G32 : le conseil du tutoriel (TutorialToast), tant que l'etape n'est pas faite, sous les autres notifications.
        if self.tutorial < 5 && self.joined && self.mode == shared::rules::SURVIVAL && !self.dead() {
            use crate::controls::Act;
            let k = |a: Act| self.keys.shown_for(a);
            let log = shared::woods::log(shared::woods::SUGI) as shared::items::Id;
            let (icon, head, line) = match self.tutorial {
                0 => (items::TOOL_BASE + 4 * items::SWORD as shared::items::Id, "Se déplacer".to_string(), format!("{} {} {} {} et la souris", k(Act::Forward), k(Act::Left), k(Act::Back), k(Act::Right))),
                1 => (log, "Trouver un arbre".to_string(), "Ses troncs donnent du bois".to_string()),
                2 => (log, "Abattre l'arbre".to_string(), "Tenez le clic gauche".to_string()),
                3 => (shared::blocks::CHEST as shared::items::Id, "Ouvrir l'inventaire".to_string(), format!("Appuyez sur {}", k(Act::Inventory))),
                _ => (shared::woods::planks(shared::woods::SUGI) as shared::items::Id, "Fabriquer des planches".to_string(), "Avec un tronc, dans l'inventaire".to_string()),
            };
            // Assez large pour sa ligne (les touches et les conseils ne tiennent pas toujours dans les 160).
            let tw = tw.max(Ui::text_width(&line, s).max(Ui::text_width(&head, s)) + 36.0 * s).floor();
            let x = (ui.w - 4.0 * s - tw).floor();
            let y = top + if free_at > now { th + 4.0 * s } else { 0.0 } + if self.recipe_toast.as_ref().is_some_and(|(_, t)| (0.0..life).contains(&(now - t))) { th + 4.0 * s } else { 0.0 };
            ui.bevel(x, y, tw, th, s, [0.95, 0.93, 0.86, 0.96], [1.0, 1.0, 1.0, 1.0], [0.6, 0.55, 0.45, 1.0]);
            ui.icon(x + 8.0 * s, y + 8.0 * s, 16.0 * s, icon, WHITE);
            ui.text(x + 30.0 * s, y + 6.0 * s, s, &head, [0.35, 0.12, 0.45, 1.0]);
            ui.text(x + 30.0 * s, y + 18.0 * s, s, &line, [0.15, 0.12, 0.1, 1.0]);
            if self.tutorial == 0 {
                let done = (self.tut_move.min(2.0) + self.tut_look.min(2.0)) / 4.0;
                ui.rect(x + 3.0 * s, y + th - 3.0 * s, (tw - 6.0 * s) * done, s, [0.35, 0.12, 0.45, 1.0]);
            }
        }
        // G13 : la banniere des recettes apprises (RecipeToast), sous celle des exploits, ses icones a tour de role.
        if let Some((icons, t)) = &self.recipe_toast {
            let age = now - t;
            if (0.0..life).contains(&age) && !icons.is_empty() {
                let slide = (age / 0.3).min(1.0).min((life - age) / 0.3).clamp(0.0, 1.0);
                let x = (ui.w - 4.0 * s - tw * slide).floor();
                let y = top + if free_at > now { th + 4.0 * s } else { 0.0 };
                ui.bevel(x, y, tw, th, s, [0.07, 0.09, 0.14, 0.95], [0.3, 0.45, 0.6, 1.0], [0.12, 0.18, 0.26, 1.0]);
                let icon = icons[((age / life) * icons.len() as f32) as usize % icons.len()];
                ui.icon(x + 8.0 * s, y + 8.0 * s, 16.0 * s, icon, WHITE);
                ui.text(x + 30.0 * s, y + 6.0 * s, s, "Nouvelles recettes !", [0.6, 0.85, 1.0, 1.0]);
                ui.text(x + 30.0 * s, y + 18.0 * s, s, "Voyez votre recueil", WHITE);
            }
        }
    }

    fn draw_tab(&self, ui: &mut Ui, s: f32) {
        let w = ui.w;
        let n = self.tab.len();
        let cols = n.div_ceil(20).max(1);
        let rows = n.div_ceil(cols);
        let shown = |n: &String| self.decor.get(n).map(|d| d.0.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| n.clone());
        // Ou est chacun, des que quelqu'un est dans un autre monde que les autres.
        let ailleurs = self.tab.iter().any(|p| p.4 != self.tab[0].4);
        let lieu = |p: &crate::TabLigne| if ailleurs { shared::terre::nom(p.4) } else { String::new() };
        let name_w = self.tab.iter().map(|p| Ui::text_width(&shown(&p.0), s) + if ailleurs { Ui::text_width(&lieu(p), s) + 8.0 * s } else { 0.0 }).fold(0.0f32, f32::max);
        let cw = (name_w + 32.0 * s).max(80.0 * s);
        let (tw, lh) = (cw * cols as f32 + (cols as f32 - 1.0) * 5.0 * s, 9.0 * s);
        let x0 = ((w - tw) / 2.0).floor();
        let y0 = 12.0 * s;
        let head = "Registre des présences";
        ui.rect(x0 - 2.0 * s, y0 - 12.0 * s, tw + 4.0 * s, rows as f32 * lh + 14.0 * s, [0.0, 0.0, 0.0, 0.5]);
        ui.text(((w - Ui::text_width(head, s)) / 2.0).floor(), y0 - 10.0 * s, s, head, [1.0, 0.86, 0.5, 1.0]);
        for (i, ligne) in self.tab.iter().enumerate() {
            let (name, platform, ping, mode, _) = ligne;
            let (c, r) = (i / rows, i % rows);
            let (x, y) = (x0 + c as f32 * (cw + 5.0 * s), y0 + r as f32 * lh);
            ui.rect(x, y, cw, lh - s, [1.0, 1.0, 1.0, 0.12]);
            platform_logo(ui, x + s, y, s, *platform);
            let spectator = *mode == shared::rules::SPECTATOR;
            ui.text(x + 11.0 * s, y + 0.5 * s, s, &shown(name), if spectator { [0.6, 0.6, 0.62, 1.0] } else { WHITE });
            let ou = lieu(ligne);
            ui.text(x + cw - 14.0 * s - Ui::text_width(&ou, s), y + 0.5 * s, s, &ou, [1.0, 0.86, 0.5, 1.0]);
            // La latence : cinq barres sous 150 ms, quatre sous 300, trois sous 600, deux sous 1000, une au-dela ;
            // une croix rouge si on ne la connait pas.
            let bars = match *ping {
                p if p < 0 => 0,
                p if p < 150 => 5,
                p if p < 300 => 4,
                p if p < 600 => 3,
                p if p < 1000 => 2,
                _ => 1,
            };
            let bx = x + cw - 11.0 * s;
            if bars == 0 {
                ui.rect(bx + 2.0 * s, y + 3.5 * s, 6.0 * s, s, [0.85, 0.2, 0.2, 1.0]);
            }
            for k in 0..5 {
                let bh = (k + 1) as f32 * 1.4 * s;
                let col = if k < bars { [0.35, 0.95, 0.35, 1.0] } else { [0.25, 0.25, 0.28, 1.0] };
                ui.rect(bx + k as f32 * 2.0 * s, y + 7.5 * s - bh, s, bh, col);
            }
        }
    }
}

/// Le logo d'une plateforme, en pixel art, dans un carre de 8 x 8 points : un ecran d'ordinateur, un
/// telephone, un globe, une television, ou un cube pour Roblox.
pub fn platform_logo(ui: &mut Ui, x: f32, y: f32, s: f32, platform: u8) {
    use shared::proto::platform as p;
    let ink = [1.0, 1.0, 1.0, 0.95];
    let px = |ui: &mut Ui, ax: f32, ay: f32, w: f32, h: f32| ui.rect(x + ax * s, y + ay * s, w * s, h * s, ink);
    match platform {
        p::MOBILE => {
            // Un telephone debout, et son bouton.
            px(ui, 2.0, 0.0, 4.0, 1.0);
            px(ui, 2.0, 7.0, 4.0, 1.0);
            px(ui, 2.0, 0.0, 1.0, 8.0);
            px(ui, 5.0, 0.0, 1.0, 8.0);
            px(ui, 3.5, 5.5, 1.0, 1.0);
        }
        p::WEB => {
            // Un globe : son tour, son equateur, son meridien.
            px(ui, 2.0, 0.0, 4.0, 1.0);
            px(ui, 2.0, 7.0, 4.0, 1.0);
            px(ui, 0.0, 2.0, 1.0, 4.0);
            px(ui, 7.0, 2.0, 1.0, 4.0);
            px(ui, 1.0, 1.0, 1.0, 1.0);
            px(ui, 6.0, 1.0, 1.0, 1.0);
            px(ui, 1.0, 6.0, 1.0, 1.0);
            px(ui, 6.0, 6.0, 1.0, 1.0);
            px(ui, 1.0, 3.5, 6.0, 1.0);
            px(ui, 3.5, 1.0, 1.0, 6.0);
        }
        p::TV => {
            // Un grand ecran pose sur deux pieds.
            px(ui, 0.0, 0.0, 8.0, 1.0);
            px(ui, 0.0, 5.0, 8.0, 1.0);
            px(ui, 0.0, 0.0, 1.0, 6.0);
            px(ui, 7.0, 0.0, 1.0, 6.0);
            px(ui, 1.0, 7.0, 2.0, 1.0);
            px(ui, 5.0, 7.0, 2.0, 1.0);
        }
        p::ROBLOX => {
            // Un cube plein, perce en son milieu.
            px(ui, 1.0, 1.0, 6.0, 2.0);
            px(ui, 1.0, 5.0, 6.0, 2.0);
            px(ui, 1.0, 3.0, 2.0, 2.0);
            px(ui, 5.0, 3.0, 2.0, 2.0);
        }
        _ => {
            // Un ecran d'ordinateur sur son pied.
            px(ui, 0.0, 0.0, 8.0, 1.0);
            px(ui, 0.0, 4.0, 8.0, 1.0);
            px(ui, 0.0, 0.0, 1.0, 5.0);
            px(ui, 7.0, 0.0, 1.0, 5.0);
            px(ui, 3.0, 5.0, 2.0, 2.0);
            px(ui, 2.0, 7.0, 4.0, 1.0);
        }
    }
}

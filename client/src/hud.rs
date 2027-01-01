//! Interface en jeu : barre rapide, vie, faim, fenetres d'inventaire et liste des recettes.
use crate::ui::Ui;
use glam::Vec3;
use crate::{App, Input};
use shared::items::{self, Slot};
use shared::proto::{ClientMsg, SlotRef, WindowKind};

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const PANEL_LIGHT: [f32; 4] = crate::theme::FILET;
const PANEL_DARK: [f32; 4] = crate::theme::CREUX;
const SLOT: [f32; 4] = crate::theme::voile(crate::theme::BOUTON, 0.62);
const SLOT_HOT: [f32; 4] = crate::theme::SURVOL;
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
    ui.rond(x, y, size, size, 3.0 * s, if hot { SLOT_HOT } else { SLOT });
}

/// Une jauge du corps : son icone et sa barre, pleine a `part` ; `dessous`, ce que l'on vient de perdre. `droite` : elle se vide vers la
/// droite, son icone au bout.
#[allow(clippy::too_many_arguments)]
fn jauge(ui: &mut Ui, x: f32, y: f32, l: f32, s: f32, i: crate::lettres::Icone, c: [f32; 4], part: f32, dessous: f32, droite: bool) {
    use crate::theme::*;
    let (d, h) = (8.0 * s, 4.0 * s);
    let (bx, bl) = (if droite { x } else { x + d + 3.0 * s }, l - d - 3.0 * s);
    let ix = if droite { x + l - d } else { x };
    ui.icone(ix + 0.5 * s, y + 0.5 * s, d, i, [0.0, 0.0, 0.0, 0.45]);
    ui.icone(ix, y, d, i, c);
    let by = y + 2.0 * s;
    ui.rond(bx - s, by - s, bl + 2.0 * s, h + 2.0 * s, 3.0 * s, voile(NUIT, 0.72));
    let mut barre = |part: f32, c: [f32; 4]| {
        let w = (bl * part.clamp(0.0, 1.0)).round();
        if w >= 1.0 {
            ui.rond(if droite { bx + bl - w } else { bx }, by, w, h, 2.0 * s, c);
        }
    };
    barre(dessous, [1.0, 1.0, 1.0, 0.75]);
    barre(part, c);
}

/// La liste du creatif : l'onglet, la recherche, le contenu de la partie, les objets d'operateur.
pub(crate) type CreativeCache = std::cell::RefCell<crate::fond::Fond<(u8, String, u32, bool, bool), Vec<shared::items::Id>>>;
/// Ce que l'on peut faire de son sac : les finitions, et les objets dont on a toutes les matieres.
pub(crate) type FabriqueCache = std::cell::RefCell<crate::fond::Fond<Vec<Slot>, (Vec<shared::finitions::Finition>, Vec<shared::items::Id>)>>;

impl App {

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

    /// Ce que l'on peut faire de son sac : les finitions, puis les objets dont on a toutes les matieres (le plus lourd a faire d'abord).
    pub(crate) fn a_fabriquer(&self) -> (Vec<shared::finitions::Finition>, Vec<shared::items::Id>) {
        let sac = self.inv.clone();
        self.fabrique_cache.borrow_mut().demande(&self.inv, move || (shared::finitions::possibles(&sac), crate::objets::faisables(&sac))).0.clone()
    }
    /// Ferme l'inventaire et ouvre l'atelier, a mains nues ; ou la bibliotheque, sur le schema d'un objet s'il y en a un.
    pub(crate) fn vers_l_atelier(&mut self, bibliotheque: Option<Option<shared::items::Id>>) {
        self.close_window();
        let pos = [self.pos.x, self.pos.y, self.pos.z].map(|x| x.floor() as i32);
        self.net.send(ClientMsg::Ouvrage { pos: self.abs_cell(pos), ordre: shared::ateliers::Ordre::Ouvrir });
        match bibliotheque {
            Some(Some(id)) => self.bureau.commun.objet = Some(id),
            Some(None) => self.bureau.commun.lancer = Some(crate::bureau::Genre::Bibli),
            None => {}
        }
    }

    pub(crate) fn slot_stack(&self, r: SlotRef) -> Slot {
        match r {
            SlotRef::Inv(i) => self.inv.get(i as usize).copied().flatten(),
            SlotRef::Armor(i) => self.armor.get(i as usize).copied().flatten(),
            SlotRef::Craft(i) => self.craft.get(i as usize).copied().flatten(),
            // L'artisan montre ce qu'il refait : l'objet pose au milieu de sa grille.
            SlotRef::CraftOut if self.window == WindowKind::Crafter => {
                let modele = self.cont.get(4).copied().flatten().filter(|s| s.id != items::LOCKED_SLOT)?;
                shared::modeles::de(modele.id).map(|m| items::Stack::new(m.id, m.n))
            }
            SlotRef::CraftOut => self.craft_out,
            SlotRef::Cont(i) => self.cont.get(i as usize).copied().flatten(),
            SlotRef::Offhand => self.offhand,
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
        ui.bevel(bx - 2.0 * s, by - 2.0 * s, 9.0 * cell + 4.0 * s, cell + 4.0 * s, s, crate::theme::voile(crate::theme::NUIT, 0.72), PANEL_LIGHT, PANEL_DARK);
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
        ui.bevel(bx - 10.0 * s, by - 22.0 * s, total + 20.0 * s, cell + 46.0 * s, s, crate::theme::voile(crate::theme::NUIT, 0.86), PANEL_LIGHT, PANEL_DARK);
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
            // La mini-carte occupe le coin : les effets se rangent a sa gauche.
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
                // Une pastille de sa couleur, son niveau dessous.
                ui.rond(x, y, 14.0 * s, 21.0 * s, 4.0 * s, crate::theme::voile(crate::theme::NUIT, 0.72 * a));
                ui.rond(x + 3.0 * s, y + 3.0 * s, 8.0 * s, 8.0 * s, 4.0 * s, col);
                let lvl = shared::effects::roman(amp);
                ui.gras(x + ((14.0 * s - Ui::large(&lvl, s * 0.8, 1)) / 2.0).floor(), y + 12.5 * s, s * 0.8, &lvl, crate::theme::voile(WHITE, a));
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
    pub fn draw_ui(&self, ui: &mut Ui, inp: &Input, grabbed: bool, backend: &str, meshes: usize, s: f32) {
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
                ui.rond(left - 4.0 * s, y - 6.0 * s, tw + 8.0 * s, 12.0 * s, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.45));
                ui.text(left, y - 4.0 * s, s, name, WHITE);
                continue;
            }
            let tw = Ui::text_width(name, s) + 11.0 * s;
            let left = (x - tw / 2.0).floor();
            ui.rond(left - 4.0 * s, y - 6.0 * s, tw + 8.0 * s, 12.0 * s, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.6));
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
            ui.rond(((w - l) / 2.0).floor() - 4.0 * s, y, l + 8.0 * s, 24.0 * s, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.72));
            for (k, (t, c)) in [(nom, crate::theme::TEXTE), (quoi, WHITE)].into_iter().enumerate() {
                ui.text(((w - Ui::text_width(&t, s)) / 2.0).floor(), y + (3.0 + 10.0 * k as f32) * s, s, &t, c);
            }
        }
        // La mini-carte, puis les extensions, qui se rangent autour d'elle.
        self.mini_place.set(self.draw_minicarte(ui, s, !bare && !self.bureau.ouvert && self.window == WindowKind::None));
        if !bare && self.window == WindowKind::None {
            self.draw_reperes(ui, s);
        }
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
                ui.rond(gx - s, gy - s, 18.0 * s, 4.0 * s, 2.0 * s, crate::theme::voile(crate::theme::NUIT, 0.8));
                let full = k >= 0.92;
                ui.rect(gx, gy, (16.0 * k.clamp(0.0, 1.0)).floor() * s, 2.0 * s, if full { crate::theme::JAUNE } else { crate::theme::DOUX });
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
                ui.rond(x, by, bw, bh, 5.0 * s, if hot { SLOT_HOT } else { crate::theme::BOUTON });
                ui.gras((x + (bw - Ui::large(&label, s, 1)) / 2.0).floor(), by + 6.0 * s, s, &label, WHITE);
            }
        }
        // Un spectateur n'a ni barre rapide, ni vie, ni faim.
        if self.mode == shared::rules::SPECTATOR {
            self.draw_spec_bar(ui, s);
            self.draw_mode_pick(ui, s);
            self.draw_messages(ui, s);
            return self.draw_end(ui, inp, grabbed, backend, meshes, s);
        }
        // Barre rapide.
        let cell = 20.0 * s;
        let (bx, by) = (((w - 9.0 * cell) / 2.0).floor(), h - cell - 3.0 * s);
        let bar = crate::theme::voile(crate::theme::NUIT, 0.62);
        ui.rond(bx - 2.0 * s, by - 2.0 * s, 9.0 * cell + 4.0 * s, cell + 4.0 * s, 5.0 * s, bar);
        for i in 0..9 {
            let x = bx + i as f32 * cell;
            slot(ui, x + s, by + s, cell - 2.0 * s, s, i == self.sel);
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
                ui.rect(ix + 7.0 * s, iy + 16.0 * s - fill, 2.0 * s, fill, crate::theme::DOUX);
                ui.rect(ix + 4.0 * s, iy + 11.0 * s, 8.0 * s, 1.0 * s, [0.91, 0.73, 0.23, 1.0]);
            }
        }
        // La main gauche, quand elle tient quelque chose : une case a gauche de la barre.
        if let Some(st) = self.offhand {
            let ox = bx - cell - 8.0 * s;
            ui.rond(ox - 2.0 * s, by - 2.0 * s, cell + 4.0 * s, cell + 4.0 * s, 5.0 * s, bar);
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
            ui.rond(bx, xy, xw, 2.0 * s, s, crate::theme::voile(crate::theme::NUIT, 0.72));
            ui.rond(bx, xy, (xw * charge.clamp(0.0, 1.0)).floor(), 2.0 * s, s, crate::theme::ORANGE);
        } else if !self.waypoints.is_empty() && self.clock - self.xp_seen > shared::repere::XP_TICKS as f32 / shared::TPS as f32 {
            // G20 : la barre de reperage prend la place de l'experience (son niveau reste ecrit au-dessus).
            self.locator_bar(ui, bx, by - 5.0 * s, 9.0 * cell, s);
            if self.xp_level > 0 && !shared::rules::invulnerable(self.mode) {
                let text = self.xp_level.to_string();
                let tx = (bx + (9.0 * cell - Ui::text_width(&text, s)) / 2.0).floor();
                let xy = by - 5.0 * s;
                ui.text(tx + s, xy - 9.0 * s + s, s, &text, [0.0, 0.0, 0.0, 0.6]);
                ui.gras(tx, xy - 9.0 * s, s, &text, crate::theme::VERT);
            }
        } else if !shared::rules::invulnerable(self.mode) && (self.xp_level > 0 || self.xp_progress > 0.0) && !self.ext_hides(hide::XP) {
            let (xw, xy) = (9.0 * cell, by - 5.0 * s);
            ui.rond(bx, xy, xw, 2.0 * s, s, crate::theme::voile(crate::theme::NUIT, 0.72));
            ui.rond(bx, xy, (xw * self.xp_progress.clamp(0.0, 1.0)).floor(), 2.0 * s, s, crate::theme::VERT);
            if self.xp_level > 0 {
                let text = self.xp_level.to_string();
                let tx = (bx + (xw - Ui::text_width(&text, s)) / 2.0).floor();
                ui.text(tx + s, xy - 9.0 * s + s, s, &text, [0.0, 0.0, 0.0, 0.6]);
                ui.gras(tx, xy - 9.0 * s, s, &text, crate::theme::VERT);
            }
        }
        // La case choisie : un anneau clair.
        let sx = bx + self.sel as f32 * cell;
        ui.contour(sx, by, cell, cell, 4.0 * s, 1.5 * s, crate::theme::TEXTE);

        // Le corps : la vie et l'armure a gauche, la faim et la soif a droite, l'air au milieu, chacun sa barre.
        let iy = by - 15.0 * s;
        {
            use crate::lettres::Icone;
            use shared::effects as fx;
            let (l, haut) = (4.35 * cell, iy - 10.0 * s);
            let droite = bx + 9.0 * cell - l;
            let mortal = !shared::rules::invulnerable(self.mode);
            // G20 : la vie maximale de ses attributs, et ce qu'ajoute la vie renforcee.
            let boost = self.fx(fx::HEALTH_BOOST).map_or(0.0, |a| 4.0 * (a as f32 + 1.0));
            let max = (self.attr(false, self.me, shared::zokusei::MAX_HEALTH, 20.0) as f32 + boost).max(1.0);
            if mortal && !self.ext_hides(hide::HEALTH) {
                // La couleur dit de quoi l'on souffre : malediction, poison, froid ; elle bat quand la vie est basse.
                let mut c = if self.fx(fx::WITHER).is_some() {
                    [0.42, 0.36, 0.46, 1.0]
                } else if self.fx(fx::POISON).is_some() {
                    [0.55, 0.78, 0.25, 1.0]
                } else if shared::kori::frozen(self.frozen) {
                    [0.55, 0.82, 1.0, 1.0]
                } else if self.rules.hardcore {
                    [0.78, 0.36, 0.62, 1.0]
                } else {
                    crate::theme::ROUGE
                };
                if self.hp <= 0.25 * max {
                    let bat = 0.75 + 0.25 * (self.clock * 7.0).sin();
                    c = [(c[0] + 0.25 * bat).min(1.0), c[1] * bat, c[2] * bat, 1.0];
                }
                let perdu = if self.hp_blink > 0.0 { self.hp_lost / max } else { 0.0 };
                jauge(ui, bx, iy, l, s, Icone::Coeur, c, self.hp / max, perdu, false);
                // L'absorption : une seconde vie, par-dessus la premiere.
                if self.absorb > 0.0 {
                    let (x, w) = (bx + 11.0 * s, l - 11.0 * s);
                    ui.rond(x, iy + 2.0 * s, (w * (self.absorb / max).min(1.0)).round(), 1.5 * s, 0.75 * s, crate::theme::JAUNE);
                }
            }
            // G99 : les pieces aux modificateurs propres comptent par les attributs du joueur.
            let points = self.armor_points().0;
            if points > 0.0 && mortal && !self.ext_hides(hide::ARMOR) {
                jauge(ui, bx, haut, l, s, Icone::Bouclier, crate::theme::DOUX, points / 20.0, 0.0, false);
            }
            // En selle sur une monture vivante, sa vie remplace la faim.
            if let Some([hp, max]) = self.steed_hp.filter(|_| !own_steed) {
                jauge(ui, droite, iy, l, s, Icone::Coeur, crate::theme::ORANGE, hp / max.max(1.0), 0.0, true);
            } else if mortal && !self.ext_hides(hide::FOOD) {
                let c = if self.fx(fx::HUNGER).is_some() { [0.62, 0.72, 0.3, 1.0] } else { crate::theme::ORANGE };
                jauge(ui, droite, iy, l, s, Icone::Repas, c, self.hunger / 20.0, 0.0, true);
                // La soif d'un vrai corps.
                if self.eau_du_corps >= 0.0 {
                    jauge(ui, droite, haut, l, s, Icone::Goutte, crate::theme::BLEU, self.eau_du_corps / 20.0, 0.0, true);
                }
            }
            // L'air qui reste, la tete sous l'eau.
            if self.air < 10.0 && mortal && !self.ext_hides(hide::AIR) {
                let y = haut - 10.0 * s;
                jauge(ui, droite, y, l, s, Icone::Reseau, [0.72, 0.9, 1.0, 1.0], self.air / 10.0, 0.0, true);
            }
        }
        if self.name_t > 0.0 && !self.ext_hides(hide::ITEM_NAME) {
            if let Some(st) = self.inv.get(self.sel).copied().flatten() {
                let name = crate::kinchaku::label(&st);
                let a = (self.name_t / 0.5).min(1.0);
                ui.text((w - Ui::text_width(&name, s)) / 2.0, iy - 24.0 * s, s, &name, [1.0, 1.0, 1.0, a]);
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
                        ui.text((w - Ui::text_width(line, s)) / 2.0, iy - (36.0 + 11.0 * k as f32) * s, s, line, [0.7, 0.7, 0.75, a]);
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
            let (title, ink, bar) = if kind == shared::usa::betes::BALEINE_BLANCHE { ("La Baleine blanche", [0.86, 0.95, 1.0, 1.0], [0.78, 0.88, 0.94, 1.0]) } else if kind == shared::usa::betes::MARTEAU_VAPEUR { ("Le Marteau à vapeur", [1.0, 0.78, 0.5, 1.0], [0.9, 0.46, 0.16, 1.0]) } else if kind == shared::mobs::OROCHI { ("Orochi, le serpent aux trois têtes", crate::theme::ROUGE, [0.75, 0.12, 0.2, 1.0]) } else { ("Ryûjin, dragon de Takamagahara", [0.9, 0.6, 1.0, 1.0], [0.72, 0.25, 0.9, 1.0]) };
            ui.text((w - Ui::text_width(title, s)) / 2.0, y - 11.0 * s, s, title, ink);
            ui.rond(x - s, y - s, bw + 2.0 * s, bh + 2.0 * s, 3.5 * s, crate::theme::voile(crate::theme::NUIT, 0.75));
            ui.rond(x, y, bw * hp.clamp(0.0, 1.0), bh, 2.5 * s, bar);
        }
        // La barre du raid : rouge, sous celle du boss s'il y en a un.
        if let Some((progress, title)) = &self.raid {
            let (bw, bh) = ((w * 0.4).floor(), 5.0 * s);
            let y = if self.boss.is_some() { 36.0 * s } else { 16.0 * s } + self.ext_top(s);
            let x = ((w - bw) / 2.0).floor();
            ui.text((w - Ui::text_width(title, s)) / 2.0, y - 11.0 * s, s, title, crate::theme::ROUGE);
            ui.rond(x - s, y - s, bw + 2.0 * s, bh + 2.0 * s, 3.5 * s, crate::theme::voile(crate::theme::NUIT, 0.75));
            ui.rond(x, y, bw * progress.clamp(0.0, 1.0), bh, 2.5 * s, crate::theme::ROUGE);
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
                _ => crate::theme::TEXTE,
            };
            ui.text((w - Ui::text_width(title, s)) / 2.0, by - 11.0 * s, s, title, WHITE);
            ui.rond(x - s, by - s, bw + 2.0 * s, bh + 2.0 * s, 3.5 * s, crate::theme::voile(crate::theme::NUIT, 0.75));
            ui.rond(x, by, bw * progress.clamp(0.0, 1.0), bh, 2.5 * s, ink);
            // Les crans du style : 6, 10, 12 ou 20 parts.
            let notches = [0, 6, 10, 12, 20].get(*style as usize).copied().unwrap_or(0);
            for k in 1..notches {
                ui.rect((x + bw * k as f32 / notches as f32).floor(), by, s, bh, [0.0, 0.0, 0.0, 0.55]);
            }
            by += 20.0 * s;
        }
        // G31 : l'avancement du minage ne se voit plus qu'aux fissures du bloc, comme dans Minecraft.

        self.draw_end(ui, inp, grabbed, backend, meshes, s);
    }

    /// Message d'information au milieu de l'ecran (mode de jeu, entree dans un monde...).
    fn draw_messages(&self, ui: &mut Ui, s: f32) {
        let (w, h) = (ui.w, ui.h);
        if let Some((text, left)) = &self.info {
            let a = left.min(1.0);
            let tw = Ui::text_width(text, s);
            ui.rond((w - tw) / 2.0 - 10.0 * s, h * 0.25 - 5.0 * s, tw + 20.0 * s, 18.0 * s, 9.0 * s, crate::theme::voile(crate::theme::NUIT, 0.72 * a));
            ui.text((w - tw) / 2.0, h * 0.25, s, text, [1.0, 1.0, 1.0, a]);
        }
    }

    /// Ce qui se dessine par-dessus tout, quel que soit le mode : informations, fenetre ouverte, messages de fin.
    #[allow(clippy::too_many_arguments)]
    fn draw_end(&self, ui: &mut Ui, inp: &Input, grabbed: bool, backend: &str, meshes: usize, s: f32) {
        let (w, h) = (ui.w, ui.h);
        let _ = grabbed;
        self.draw_extensions_late(ui);
        self.draw_chat(ui, inp.mouse, s);
        self.dire_le_tas(ui, s);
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
            ui.rect(tx - 3.0 * s, ty - 2.0 * s, Ui::text_width(&line, s) + 6.0 * s, 11.0 * s, crate::theme::voile(crate::theme::NUIT, 0.5));
            ui.text(tx, ty, s, &line, if name == "Vous" { crate::theme::VERT } else { crate::theme::TEXTE });
        }
        if self.debug && self.ext_hides(crate::extensions::hide::DEBUG) {
            // Une extension remplace l'ecran d'informations.
        } else if self.debug {
            self.draw_debug(ui, backend, meshes, s, true);
        } else if self.debug_rules.contains(&1) && !self.hide_hud {
            // G21 : les lignes « toujours » se montrent sans F3.
            self.draw_debug(ui, backend, meshes, s, false);
        }

        if self.window != WindowKind::None {
            // Ce que les extensions dessinent sur l'ecran ouvert (l'usure, les objets nouveaux).
            self.draw_window_overlays(ui, s);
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
                ui.text(x + 7.0 * s, y + 3.5 * s, s, &line, crate::theme::TEXTE);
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
            ui.rond(x, y - 2.0 * s, width, lh * (lines.len() as f32 + 1.0) + 9.0 * s, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.66));
            ui.gras(x + ((width - Ui::large(title, s, 1)) / 2.0).floor(), y + 2.0 * s, s, title, crate::theme::TEXTE);
            for (k, (name, v)) in lines.iter().enumerate() {
                let ly = y + lh * (k as f32 + 1.0) + 3.0 * s;
                ui.text(x + 4.0 * s, ly, s, name, WHITE);
                let sv = v.to_string();
                ui.text(x + width - Ui::text_width(&sv, s) - 4.0 * s, ly, s, &sv, crate::theme::JAUNE);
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
            let bg = crate::theme::voile(crate::theme::NUIT, 0.8);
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
        ui.rect(0.0, 0.0, w, h, crate::theme::voile(crate::theme::NUIT, 0.55 * k));
        ui.gradient(0.0, 0.0, w, h, [[0.35, 0.03, 0.04, 0.0], [0.35, 0.03, 0.04, 0.0], [0.50, 0.06, 0.06, 0.55 * k], [0.50, 0.06, 0.06, 0.55 * k]]);
        let big = s * 2.0;
        let head = if self.rules.hardcore { "Partie terminée !" } else { "Vous êtes mort !" };
        let y = (h / 4.0 - 10.0 * s).floor();
        ui.title(((w - Ui::large(head, big, 1)) / 2.0).floor(), y, big, head, WHITE);
        if let Some((cause, score)) = &self.died {
            let lines = crate::chatbox::wrap(cause, s, w - 40.0 * s);
            for (i, l) in lines.iter().enumerate() {
                ui.text(((w - Ui::text_width(l, s)) / 2.0).floor(), y + 26.0 * s + i as f32 * 10.0 * s, s, l, WHITE);
            }
            let sc = format!("Score : {score}");
            ui.text(((w - Ui::text_width(&sc, s)) / 2.0).floor(), y + 52.0 * s, s, &sc, crate::theme::DOUX);
        }
        let ready = self.death_t >= 1.0;
        let again = if self.rules.hardcore { "Mode spectateur" } else { "Réapparaître" };
        let out = if self.death_confirm { "Confirmer : écran titre ?" } else { "Écran titre" };
        for (n, ((x, y, bw, bh), label)) in death_buttons(w, h, s).into_iter().zip([again, out]).enumerate() {
            let hot = ready && inp.mouse.0 >= x && inp.mouse.0 < x + bw && inp.mouse.1 >= y && inp.mouse.1 < y + bh;
            let (fill, col) = match (n, ready, hot) {
                (_, false, _) => (crate::theme::voile(crate::theme::BOUTON, 0.7), crate::theme::PALE),
                (0, _, false) => (crate::theme::JAUNE, crate::theme::ENCRE),
                (0, _, true) => (crate::theme::JAUNE_VIF, crate::theme::ENCRE),
                (_, _, h) => (if h { SLOT_HOT } else { crate::theme::BOUTON }, WHITE),
            };
            ui.rond(x, y, bw, bh, 5.0 * s, fill);
            ui.gras((x + (bw - Ui::large(label, s, 1)) / 2.0).floor(), y + 6.0 * s, s, label, col);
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
                Frame::Task => ("Exploit accompli !", crate::theme::JAUNE),
                Frame::Goal => ("But atteint !", crate::theme::JAUNE),
                Frame::Challenge => ("Épreuve relevée !", [0.85, 0.55, 1.0, 1.0]),
            };
            ui.ombre(x, y + s, tw, th, 6.0 * s, 0.35);
            ui.rond(x, y, tw, th, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.92));
            ui.icon(x + 8.0 * s, y + 8.0 * s, 16.0 * s, e.icon, WHITE);
            ui.gras(x + 30.0 * s, y + 6.0 * s, s, head, col);
            ui.text(x + 30.0 * s, y + 18.0 * s, s, e.title, WHITE);
        }
        // G32 : le conseil du tutoriel (TutorialToast), tant que l'etape n'est pas faite, sous les autres notifications.
        if self.tutorial < 5 && self.joined && self.window == WindowKind::None && !self.bureau.ouvert && self.mode == shared::rules::SURVIVAL && !self.dead() {
            use crate::controls::Act;
            let k = |a: Act| self.keys.shown_for(a);
            let log = shared::woods::log(shared::woods::SUGI) as shared::items::Id;
            let (icon, head, line) = match self.tutorial {
                0 => (items::TOOL_BASE + 4 * items::SWORD as shared::items::Id, "Se déplacer".to_string(), format!("{} {} {} {} et la souris", k(Act::Forward), k(Act::Left), k(Act::Back), k(Act::Right))),
                1 => (log, "Trouver un arbre".to_string(), "Ses troncs donnent du bois".to_string()),
                2 if self.tas_proche(shared::woods::is_log) => (log, "Prendre du bois".to_string(), "Clic gauche sur le tas".to_string()),
                2 => (log, "Abattre l'arbre".to_string(), "Tenez le clic gauche".to_string()),
                3 => (shared::blocks::CHEST as shared::items::Id, "Ouvrir l'inventaire".to_string(), format!("Appuyez sur {}", k(Act::Inventory))),
                _ => (shared::woods::planks(shared::woods::SUGI) as shared::items::Id, "Fabriquer des planches".to_string(), "Cliquez sur leur schéma, puis « Monter »".to_string()),
            };
            // Assez large pour sa ligne (les touches et les conseils ne tiennent pas toujours dans les 160).
            let tw = tw.max(Ui::text_width(&line, s).max(Ui::text_width(&head, s)) + 36.0 * s).floor();
            let x = (ui.w - 4.0 * s - tw).floor();
            let y = top + if free_at > now { th + 4.0 * s } else { 0.0 };
            ui.ombre(x, y + s, tw, th, 6.0 * s, 0.35);
            ui.rond(x, y, tw, th, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.92));
            ui.icon(x + 8.0 * s, y + 8.0 * s, 16.0 * s, icon, WHITE);
            ui.gras(x + 30.0 * s, y + 6.0 * s, s, &head, WHITE);
            ui.text(x + 30.0 * s, y + 18.0 * s, s, &line, crate::theme::DOUX);
            if self.tutorial == 0 {
                let done = (self.tut_move.min(2.0) + self.tut_look.min(2.0)) / 4.0;
                ui.rond(x + 6.0 * s, y + th - 3.0 * s, (tw - 12.0 * s) * done, s, 0.5 * s, crate::theme::BLEU);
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
        let y0 = 18.0 * s;
        let head = "Joueurs";
        ui.rond(x0 - 5.0 * s, y0 - 15.0 * s, tw + 10.0 * s, rows as f32 * lh + 20.0 * s, 7.0 * s, crate::theme::voile(crate::theme::NUIT, 0.84));
        ui.gras(((w - Ui::large(head, s, 1)) / 2.0).floor(), y0 - 11.0 * s, s, head, crate::theme::TEXTE);
        for (i, ligne) in self.tab.iter().enumerate() {
            let (name, platform, ping, mode, _) = ligne;
            let (c, r) = (i / rows, i % rows);
            let (x, y) = (x0 + c as f32 * (cw + 5.0 * s), y0 + r as f32 * lh);
            ui.rond(x, y, cw, lh - s, 2.0 * s, crate::theme::voile(crate::theme::BOUTON, 0.7));
            platform_logo(ui, x + s, y, s, *platform);
            let spectator = *mode == shared::rules::SPECTATOR;
            ui.text(x + 11.0 * s, y + 0.5 * s, s, &shown(name), if spectator { [0.6, 0.6, 0.62, 1.0] } else { WHITE });
            let ou = lieu(ligne);
            ui.text(x + cw - 14.0 * s - Ui::text_width(&ou, s), y + 0.5 * s, s, &ou, crate::theme::TEXTE);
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
                let col = if k < bars { crate::theme::VERT } else { crate::theme::FILET };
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

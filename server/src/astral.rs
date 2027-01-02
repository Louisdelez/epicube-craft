//! L'Astral (lots A de `docs/plan-terre/09-pays-et-astral.md`) : la Terre vue d'un autre cote. Le meme terrain, les memes
//! villes, ce que les joueurs y ont bati ; mais aucun habitant, et tous les etres des contes.
//!
//! - Ses blocs sont ceux de la Terre : la meme generation, la meme base de cubes, qu'elle lui prete, et chaque bloc change la-bas
//!   change ici au tick suivant (`suivre_la_terre`). Rien d'ici ne s'enregistre.
//! - Rien ne s'y pose ni ne s'y casse : `World::fige` refuse toute ecriture, `verrou` arrete les gestes et les commandes.
//! - On y passe et on en revient au meme endroit, par `/astral`.
use super::*;
use shared::blocks as b;
use shared::mobs::{self as mk, Espece};
use shared::planete::astral::TerreAstrale;
use shared::planete::globe;
use shared::suisse::betes as ch;
use shared::terre::{self, ASTRAL, GLOBE};
use shared::usa::betes as us;
use std::sync::Arc;

const REFUS: &str = "Dans l'Astral, rien ne se construit ni ne se casse";
/// Une fois par seconde pour chaque joueur, pas tous au meme tick ; et les rares, toutes les trente secondes.
const TOUR: u64 = 20;
const TOUR_RARES: u64 = 600;
const PRES: f64 = 26.0;
const LOIN: f64 = 72.0;
/// Combien d'etres autour de chacun, la nuit ; moitie moins le jour. Et ceux de l'eau.
const PLAFOND: usize = 14;
const PLAFOND_EAU: usize = 5;
/// Apres un coup donne ou recu, on ne quitte pas le combat en changeant de monde : dix secondes.
const COMBAT: u64 = 200;

/// Les etres d'un sol : l'espece, son poids, son groupe.
type Commun = (Espece, u32, i32, i32);
/// Ceux qu'on ne voit que de loin en loin : l'espece, sa chance a chaque tour, la nuit seulement, sa hauteur au-dessus du sol.
type Rare = (Espece, f64, bool, f64);

struct Peuple {
    terre: &'static [Commun],
    neige: &'static [Commun],
    sable: &'static [Commun],
    fond: &'static [Commun],
    eau: &'static [Commun],
    rares: &'static [Rare],
}

static JAPON: Peuple = Peuple {
    terre: &[
        (mk::ZOMBIE, 60, 2, 3), (mk::SKELETON, 50, 1, 3), (mk::SPIDER, 40, 1, 2), (mk::BOMBYX, 40, 1, 2), (mk::NUPPEPPO, 15, 1, 2), (mk::SHADE, 12, 1, 2), (mk::KAMAITACHI, 10, 1, 1), (mk::YAMAUBA, 8, 1, 1),
        (mk::JOROGUMO, 8, 1, 2), (mk::KODAMA_MOB, 8, 1, 1), (mk::KOKE_SHIKA, 8, 1, 3), (mk::KESARAN, 8, 1, 2), (mk::KUSARE_UMA, 6, 1, 1), (mk::BAKU, 6, 1, 2), (mk::GAKI, 6, 1, 2), (mk::TSUKIMONO, 5, 1, 1), (mk::KARAKURI, 4, 1, 1),
        (mk::HONE_UMA, 4, 1, 1), (mk::KITSUNE_TSUKI, 4, 1, 1), (mk::YAMA_INOSHISHI, 6, 1, 2), (mk::TATARIGAMI, 5, 1, 1), (mk::INOSHISHI_BITO, 5, 1, 3), (mk::INOSHISHI_MUSHA, 2, 1, 1), (mk::TAMA_MUSHI, 4, 1, 3), (mk::ONMYOJI, 3, 1, 1), (mk::DORO_BUSHI, 6, 1, 2),
    ],
    neige: &[(mk::YUKI_BUSHI, 80, 2, 3), (mk::ZOMBIE, 40, 1, 3), (mk::YUKI_DARUMA, 20, 1, 1), (mk::KAMAITACHI, 20, 1, 1), (mk::YAMAUBA, 15, 1, 1), (mk::SHADE, 10, 1, 1)],
    sable: &[(mk::ZOMBIE, 60, 1, 3), (mk::SKELETON, 50, 1, 3), (mk::USHI_ONI, 12, 1, 1), (mk::SHADE, 10, 1, 1)],
    fond: &[(mk::GAKI, 40, 1, 2), (mk::SKELETON, 40, 1, 3), (mk::ISHI_MUSHI, 30, 1, 3), (mk::BRAISIER, 20, 1, 2), (mk::YOGAN_NUPPE, 15, 1, 2), (mk::IO_MOCHI, 20, 1, 3), (mk::USHI_ONI, 10, 1, 1), (mk::YOGAN_GANI, 10, 1, 1), (mk::SAZAE_ONI, 6, 1, 1)],
    eau: &[(mk::FUNAYUREI, 80, 1, 2), (mk::KUSARE_OMUGAI, 15, 1, 1), (mk::SANGO_OMUGAI, 10, 1, 1), (mk::SHACHIHOKO, 15, 1, 2), (mk::O_SHACHIHOKO, 1, 1, 1)],
    rares: &[
        (mk::ITTAN_MOMEN, 0.05, false, 8.0), (mk::MAKURA, 0.05, true, 12.0), (mk::OKUBI, 0.04, true, 14.0), (mk::SHIKIGAMI, 0.05, true, 4.0), (mk::GASHADOKURO, 0.03, true, 0.0), (mk::NIO, 0.02, false, 0.0), (mk::DAIDARABOTCHI, 0.01, true, 0.0),
        (mk::OROCHI, 0.006, true, 10.0), (mk::KURAONI, 0.006, true, 0.0),
    ],
};

static USA: Peuple = Peuple {
    terre: &[
        (us::EPOUVANTAIL, 90, 2, 3), (us::HORS_LA_LOI, 45, 2, 3), (us::JACKALOPE, 20, 1, 3), (us::HIDEBEHIND, 10, 1, 1), (us::WAMPUS, 10, 1, 1), (us::SPLINTERCAT, 10, 1, 1), (us::SQUONK, 10, 1, 1), (us::HUGAG, 10, 1, 1), (us::FEU_DES_MARAIS, 12, 1, 3),
        (us::AUTOMATE, 3, 1, 1), (us::PIRATE, 3, 1, 3),
    ],
    neige: &[(us::EPOUVANTAIL, 60, 1, 3), (us::HIDEBEHIND, 25, 1, 1), (us::SPLINTERCAT, 20, 1, 1), (us::HUGAG, 15, 1, 1), (us::JACKALOPE, 15, 1, 2)],
    sable: &[(us::HORS_LA_LOI, 80, 2, 3), (us::CHAT_CACTUS, 30, 1, 1), (us::JACKALOPE, 25, 1, 3), (us::EPOUVANTAIL, 25, 1, 2), (us::PIRATE, 8, 1, 3)],
    fond: &[(us::MINEUR_FANTOME, 100, 1, 2), (us::HORS_LA_LOI, 30, 2, 3), (us::AUTOMATE, 4, 1, 1)],
    eau: &[(mk::FUNAYUREI, 30, 1, 1), (us::BALEINE_BLANCHE, 3, 1, 1)],
    rares: &[(us::CAVALIER, 0.04, true, 0.0), (us::DIABLE_JERSEY, 0.04, true, 14.0), (us::SNALLYGASTER, 0.03, true, 16.0), (us::BIGFOOT, 0.04, false, 0.0), (us::HOMME_PAPILLON, 0.03, true, 12.0), (us::MARTEAU_VAPEUR, 0.006, false, 0.0)],
};

static SUISSE: Peuple = Peuple {
    terre: &[(ch::PORTEUR_DE_BORNE, 80, 1, 3), (ch::REITRE_DE_FER, 50, 2, 3), (ch::DAHU, 15, 1, 2), (ch::NAIN, 10, 1, 1), (ch::SERVAN, 8, 1, 1), (ch::AUTOMATE_HORLOGER, 4, 1, 1), (ch::BONHOMME_HIVER, 15, 1, 1)],
    neige: &[(ch::BONHOMME_HIVER, 100, 1, 3), (ch::PORTEUR_DE_BORNE, 25, 1, 2), (ch::DAHU, 15, 1, 2), (ch::CREATURE_DU_GLACIER, 5, 1, 1), (ch::PROCESSION, 6, 1, 1)],
    sable: &[(ch::PORTEUR_DE_BORNE, 80, 1, 3), (ch::REITRE_DE_FER, 50, 2, 3)],
    fond: &[(ch::CRISTALLIER, 100, 1, 2), (ch::PORTEUR_DE_BORNE, 30, 1, 2), (ch::NAIN, 10, 1, 1)],
    eau: &[(mk::FUNAYUREI, 30, 1, 1)],
    rares: &[(ch::VOUIVRE, 0.04, true, 12.0), (ch::BASILIC, 0.03, true, 0.0), (ch::DIABLE_DU_PONT, 0.03, true, 0.0), (ch::ROLLIBOCK, 0.02, false, 0.0), (ch::DRAGON_DU_PILATE, 0.006, false, 20.0)],
};

/// Partout ailleurs : ce que les contes de tous les pays ont en commun, les fantomes, les morts qui marchent, les betes de la nuit.
static AILLEURS: Peuple = Peuple {
    terre: &[(mk::SKELETON, 60, 1, 3), (mk::ZOMBIE, 50, 1, 3), (mk::SPIDER, 40, 1, 2), (mk::SHADE, 20, 1, 2), (us::EPOUVANTAIL, 20, 1, 2), (mk::YAMAUBA, 8, 1, 1), (us::FEU_DES_MARAIS, 10, 1, 2), (mk::DORO_BUSHI, 10, 1, 2)],
    neige: &[(ch::BONHOMME_HIVER, 60, 1, 2), (mk::YUKI_BUSHI, 60, 1, 3), (mk::SHADE, 15, 1, 1)],
    sable: &[(mk::SUNA_ONI, 80, 2, 3), (mk::KARE_BUSHI, 50, 1, 3), (mk::MIIRA_RAKUDA, 10, 1, 1), (mk::SHADE, 10, 1, 1)],
    fond: &[(mk::SKELETON, 50, 1, 3), (mk::SPIDER, 40, 1, 2), (mk::ISHI_MUSHI, 25, 1, 3), (us::MINEUR_FANTOME, 25, 1, 2)],
    eau: &[(mk::FUNAYUREI, 60, 1, 2), (mk::KUSARE_OMUGAI, 10, 1, 1), (us::BALEINE_BLANCHE, 1, 1, 1)],
    rares: &[(mk::MAKURA, 0.04, true, 12.0), (mk::OKUBI, 0.02, true, 14.0)],
};

fn peuple(pays: Option<terre::Terre>) -> &'static Peuple {
    match pays {
        Some(terre::JAPON) => &JAPON,
        Some(terre::USA) => &USA,
        Some(terre::SUISSE) => &SUISSE,
        _ => &AILLEURS,
    }
}

impl Server {
    /// Avant d'ouvrir l'Astral, la Terre doit l'etre : elle lui prete sa base et ce qu'elle a en memoire. Rien si elle ne s'ouvre pas.
    pub(crate) fn monde_astral(&mut self) -> Option<World> {
        let ici = self.dim;
        self.enter(GLOBE);
        if self.dim != GLOBE {
            return None;
        }
        let (base, cubes) = self.world.preter();
        let mut w = World::open(self.world.seed, self.save_dir.clone(), ASTRAL);
        // Avec, en plus, les lieux inventes.
        self.lieux_astraux = self.terre().map(|t| Arc::new(TerreAstrale::new(t)));
        w.terre = self.lieux_astraux.clone().map(|t| t as Arc<dyn shared::planete::source::Source>);
        w.emprunter(base);
        for (k, c) in cubes {
            w.suivre(k, c);
        }
        self.enter(ici);
        Some(w)
    }

    pub(crate) fn astral_ouvert(&self) -> bool {
        self.dim == ASTRAL || self.parked.contains_key(&ASTRAL)
    }

    /// Ce qui a change sur la Terre depuis le dernier tick change aussi dans l'Astral.
    pub(crate) fn suivre_la_terre(&mut self) {
        if !self.astral_ouvert() {
            return;
        }
        let ici = self.dim;
        self.enter(GLOBE);
        let neufs = if self.dim == GLOBE { self.world.refleter() } else { vec![] };
        if !neufs.is_empty() {
            self.enter(ASTRAL);
            for (k, c) in neufs {
                self.world.suivre(k, c);
            }
        }
        self.enter(ici);
    }

    /// `/astral` : passe dans l'Astral la ou l'on est sur la Terre ; de l'Astral, ramene sur la Terre au meme endroit.
    pub(crate) fn passer_l_astral(&mut self, id: u32) -> Result<(), String> {
        let c = self.clients.get(&id).ok_or("Personne")?;
        let vers = match c.dim {
            GLOBE => ASTRAL,
            ASTRAL => GLOBE,
            _ => return Err("L'Astral est l'autre côté de la Terre : allez d'abord sur la Terre (/terre)".into()),
        };
        if c.dead {
            return Err("Pas maintenant".into());
        }
        if c.combat.fight && self.tick.saturating_sub(c.combat.last) < COMBAT && shared::rules::touches(c.mode) && c.mode != shared::rules::CREATIVE {
            return Err("On ne change pas de monde au milieu d'un combat".into());
        }
        let pos = c.pos;
        self.enter(vers);
        if self.dim != vers {
            return Err("L'Astral ne s'ouvre pas".into());
        }
        self.move_to_dim(id, vers, pos);
        self.info(id, if vers == ASTRAL { "L'Astral : le monde des légendes. Rien ne s'y construit ni ne s'y casse. /astral pour revenir." } else { "Vous revenez sur la Terre" });
        Ok(())
    }

    /// Ce geste changerait-il l'Astral ? S'il ne fait que viser un bloc avec un objet a boire ou a lancer, il reste, sans le bloc.
    pub(crate) fn verrou(&mut self, id: u32, msg: &mut ClientMsg) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| terre::fige(c.dim)) else { return false };
        let refuse = match msg {
            ClientMsg::Dig { .. } => true,
            ClientMsg::Use { target, .. } => {
                let vise = target.take().is_some();
                let tenu = c.held();
                // Une barque, un chariot : cela se pose aussi sans viser de bloc.
                let pose = tenu.is_some_and(|h| items::fune_of(h).is_some() || mk::vehicle_of_item(h).is_some());
                pose || vise && tenu.is_none_or(|h| items::place_block(h).is_some())
            }
            ClientMsg::SignText { .. }
            | ClientMsg::LecternPage { .. }
            | ClientMsg::LecternTake
            | ClientMsg::Hinagata { .. }
            | ClientMsg::Kumiki { .. }
            | ClientMsg::Kensa { .. }
            | ClientMsg::Shiken { .. }
            | ClientMsg::Meirei { .. } => true,
            _ => false,
        };
        // Une fois par seconde au plus : miner sans fin ne remplit pas l'ecran.
        if refuse && self.tick % TOUR < 4 {
            self.info(id, REFUS);
        }
        refuse
    }

    /// Une commande qui batirait dans l'Astral.
    pub(crate) fn commande_figee(&self, dim: terre::Terre, nom: &str) -> Result<(), String> {
        let ecrit = matches!(nom, "poser" | "remplir" | "cloner" | "batir" | "butin" | "donnees" | "objet" | "remplir_biome" | "epreuve");
        if ecrit && terre::fige(dim) { Err(REFUS.into()) } else { Ok(()) }
    }

    /// Ce qui vit dans l'Astral : les etres, les tirs, ce qui tombe a terre, la vie des joueurs. Aucun bloc n'y bouge.
    pub(crate) fn tick_astral(&mut self) {
        let w = &mut self.world;
        (w.updates.clear(), w.science = Default::default(), w.signal.clear(), w.signal_spots.clear(), w.old_hangings.clear(), w.voiles_tombes.clear());
        (w.new_homes.clear(), w.new_bells.clear(), w.new_guards.clear(), w.new_chunks.clear(), w.primed.clear());
        if self.asleep {
            return;
        }
        self.tick_rockets();
        self.gear_tick();
        self.tick_clouds();
        self.tick_drops();
        self.tick_orbs();
        self.tick_survival();
        self.tick_leashes();
        self.tick_mobs();
        self.tick_besaces();
        self.serrer();
        self.cram();
        self.barre_des_boss();
        self.orochi_bar();
        self.tick_charges();
        self.tick_seats();
        self.steed_hud();
        self.naissances_astrales();
        self.tick_gestes();
        self.tick_projs();
        crate::chrono::mark("tick_astral");
    }

    fn naissances_astrales(&mut self) {
        let joueurs: Vec<(u32, Vec3, Vec3)> =
            self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == ASTRAL && c.mode != shared::rules::SPECTATOR).map(|(id, c)| (*id, Vec3::from(c.pos), Vec3::new(c.yaw.sin(), 0.0, c.yaw.cos()))).collect();
        if self.tick % TOUR == 0 {
            self.departs(&joueurs.iter().map(|j| globe::monde(j.1)).collect::<Vec<_>>());
        }
        if !self.spawning || !self.game.on(shared::gamerules::SPAWN_MOBS) {
            return;
        }
        for (id, p, regard) in joueurs {
            if (self.tick + id as u64) % TOUR != 0 || globe::au_coeur(p.z) {
                continue;
            }
            let peuple = peuple(self.ici_de(p).pays);
            let nuit = !self.jour_en(p);
            self.communs(peuple, p, regard, nuit);
            if (self.tick + id as u64) % TOUR_RARES == 0 {
                self.rares(peuple, p, nuit);
                self.gardes_des_lieux(p);
            }
        }
    }

    fn communs(&mut self, peuple: &Peuple, p: Vec3, regard: Vec3, nuit: bool) {
        let (mut vus, mut nageurs) = (0, 0);
        for m in self.mobs.iter().filter(|m| !m.dead && m.hp > 0.0 && (m.pos - p).length_squared() < 128.0 * 128.0) {
            if self.world.water(m.pos.floor().as_ivec3().to_array()) { nageurs += 1 } else { vus += 1 }
        }
        let plafond = if nuit { PLAFOND } else { PLAFOND / 2 };
        // Loin sous la surface, ce sont ceux des grottes.
        let dessous = self.top_solid(p.x.floor() as i32, p.z.floor() as i32).is_some_and(|y| p.y < y as f64 - 12.0);
        for _ in 0..6 {
            let a = self.rng.d() * std::f64::consts::TAU;
            let d = if dessous { 12.0 + 28.0 * self.rng.d() } else { PRES + (LOIN - PRES) * self.rng.d() };
            let dir = Vec3::new(a.sin(), 0.0, a.cos());
            if !dessous && d < 48.0 && dir.dot(regard) > 0.45 {
                continue;
            }
            let (x, z) = ((p.x + dir.x * d).floor() as i32, (p.z + dir.z * d).floor() as i32);
            let Some(haut) = (if dessous { self.sol_de_grotte(x, z, p.y.floor() as i32) } else { self.world.column_find(x, z, |k, _| k != AIR) }) else { continue };
            if (haut as f64 - p.y).abs() > 48.0 {
                continue;
            }
            let sol = self.world.get([x, haut, z]).map_or(AIR, |k| k.0);
            let eau = sol == b::WATER;
            let (liste, reste) = match sol {
                b::WATER => (peuple.eau, PLAFOND_EAU.saturating_sub(nageurs)),
                b::SNOW | b::SNOW_LAYER | b::SNOW_BLOCK | b::ICE => (peuple.neige, plafond.saturating_sub(vus)),
                b::SAND | b::AKASUNA => (peuple.sable, plafond.saturating_sub(vus)),
                _ if dessous => (peuple.fond, plafond.saturating_sub(vus)),
                _ => (peuple.terre, plafond.saturating_sub(vus)),
            };
            if reste == 0 {
                continue;
            }
            if self.groupe_astral(liste, [x, haut, z], eau, reste) > 0 {
                return;
            }
        }
    }

    /// Le sol d'une salle pres de cette hauteur.
    fn sol_de_grotte(&self, x: i32, z: i32, y: i32) -> Option<i32> {
        let libre = |y: i32| self.world.get([x, y, z]).is_some_and(|k| k.0 == AIR);
        (0..24).map(|k| if k % 2 == 0 { y - k / 2 } else { y + k / 2 + 1 }).find(|&s| libre(s + 1) && libre(s + 2) && self.world.get([x, s, z]).is_some_and(|(k, m)| blocks::solid(k, m)))
    }

    fn groupe_astral(&mut self, liste: &[Commun], [x, haut, z]: [i32; 3], eau: bool, reste: usize) -> usize {
        let paisible = self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_MONSTERS);
        let liste: Vec<Commun> = liste.iter().filter(|e| !paisible || !mk::hostile(e.0)).copied().collect();
        let total: u32 = liste.iter().map(|e| e.1).sum();
        if total == 0 {
            return 0;
        }
        let mut roule = self.rng.range(0, total as i32) as u32;
        let Some(&(e, _, min, max)) = liste.iter().find(|e| {
            let la = roule < e.1;
            roule = roule.wrapping_sub(if la { 0 } else { e.1 });
            la
        }) else {
            return 0;
        };
        let n = self.rng.range(min, max + 1).min(reste as i32);
        let mut nes = 0;
        for k in 0..n * 3 {
            if nes >= n {
                break;
            }
            let ecart = if k == 0 { 0 } else { 3 };
            let (px, pz) = (x + self.rng.range(-ecart, ecart + 1), z + self.rng.range(-ecart, ecart + 1));
            let pos = Vec3::new(px as f64 + 0.5, haut as f64 + 1.0, pz as f64 + 0.5);
            let place = if eau {
                // Sous la surface, de toute sa hauteur.
                let h = mk::size(e).1.ceil() as i32 + 1;
                (0..=h).all(|k| self.world.water([px, haut - k, pz])).then(|| pos - Vec3::Y * h as f64)
            } else {
                let sol = self.world.get([px, haut, pz]).is_some_and(|(k, m)| blocks::solid(k, m) && !shared::woods::is_leaves(k));
                (sol && self.fits(e, pos)).then_some(pos)
            };
            if let Some(pos) = place {
                self.nait(e, pos, false, &mut None);
                nes += 1;
            }
        }
        nes as usize
    }

    /// Les gardes d'un lieu invente, pres de quelqu'un : jamais plus de six la.
    fn gardes_des_lieux(&mut self, p: Vec3) {
        if self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_MONSTERS) {
            return;
        }
        let Some(o) = self.lieux_astraux.as_ref().and_then(|t| t.ici(p.x.floor() as i32, p.z.floor() as i32)) else { return };
        let mut reste = 6usize.saturating_sub(self.mobs.iter().filter(|m| m.pos.distance(p) < 96.0 && o.gardes.iter().any(|g| g.1 == m.espece())).count());
        for (q, e) in &o.gardes {
            let la = Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5);
            let seul = *e == ch::DRAGON_DU_PILATE;
            if reste == 0 || !(12.0..80.0).contains(&la.distance(p)) || seul && self.mobs.iter().any(|m| m.espece() == *e) || self.world.get(*q).is_none() || !self.fits(*e, la) {
                continue;
            }
            self.nait(*e, la, false, &mut None);
            reste -= 1;
        }
    }

    /// Les grandes figures, une a la fois autour de quelqu'un.
    fn rares(&mut self, peuple: &Peuple, p: Vec3, nuit: bool) {
        let paisible = self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_MONSTERS);
        for &(e, chance, de_nuit, haut) in peuple.rares {
            if de_nuit && !nuit || paisible && mk::hostile(e) || self.mobs.iter().any(|m| m.espece() == e && m.pos.distance(p) < 300.0) || !self.rng.chance(chance) {
                continue;
            }
            self.faire_paraitre(e, p, 28.0..52.0, haut);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::fictif;

    /// Ce qui ne parait pas de soi-meme : le Ryujin et ses cristaux, qui ont leur ciel ; les crocs d'un sort ; un chariot.
    const SUR_APPEL: [Espece; 4] = [mk::WYRM, mk::REISEKI, mk::KIBA, mk::NOROI_GURUMA];

    /// Chaque etre invente a sa place dans l'Astral, dans son pays, et rien de reel ne s'y glisse.
    #[test]
    fn chaque_etre_invente_vit_dans_l_astral() {
        let tous = |p: &'static Peuple| [p.terre, p.neige, p.sable, p.fond, p.eau].into_iter().flatten().map(|c| c.0).chain(p.rares.iter().map(|r| r.0));
        let partout: HashSet<Espece> = [&JAPON, &USA, &SUISSE, &AILLEURS].into_iter().flat_map(tous).collect();
        assert!(partout.iter().all(|e| fictif::permis(ASTRAL, *e)));
        for e in [fictif::JAPON, fictif::USA, fictif::SUISSE].into_iter().flatten() {
            assert!(partout.contains(e) != SUR_APPEL.contains(e), "{e}");
        }
        for (p, l) in [(&USA, fictif::USA), (&SUISSE, fictif::SUISSE)] {
            assert!(l.iter().all(|e| tous(p).any(|x| x == *e)));
        }
    }

    /// On passe de la Terre a l'Astral et retour, au meme endroit ; ce qui est bati sur la Terre s'y voit aussitot, avant
    /// comme apres une sauvegarde ; rien ne s'y change ; des etres y viennent, et aucun habitant. Sans la recette, rien a dire.
    #[test]
    fn l_astral_montre_la_terre_et_ne_change_pas() {
        if !crate::planete::prete() {
            return;
        }
        let d = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-cubes/astral"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut srv = Server::new(7, Some(d.clone()));
        let (tx, _rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        (c.ready, c.mode) = (true, shared::rules::SURVIVAL);
        srv.clients.insert(1, c);
        assert!(srv.passer_l_astral(1).is_err(), "on n'y va que de la Terre");
        srv.sur_terre(1, 46.60, 7.09, None).unwrap();
        let pos = srv.clients[&1].pos;
        let p = pos.map(|v| v.floor() as i32);
        let q = [p[0] + 3, p[1] + 5, p[2]];
        let lire = |s: &mut Server, dim: terre::Terre, q: [i32; 3]| {
            s.enter(dim);
            s.world.charger_cube(crate::cubes::cle_de(q));
            s.world.get(q).unwrap()
        };
        // Avant l'ouverture de l'Astral, puis pendant, charge ou non.
        lire(&mut srv, GLOBE, q);
        assert!(srv.world.set(q, b::GOLD_BLOCK, 0));
        srv.passer_l_astral(1).unwrap();
        assert_eq!((srv.clients[&1].dim, srv.clients[&1].pos), (ASTRAL, pos));
        assert_eq!(lire(&mut srv, ASTRAL, q).0, b::GOLD_BLOCK);
        let r = [q[0], q[1] + 1, q[2]];
        srv.enter(GLOBE);
        assert!(srv.world.set(r, b::STONE, 0));
        srv.suivre_la_terre();
        assert_eq!(lire(&mut srv, ASTRAL, r).0, b::STONE);
        // Rien ne s'y change, ni a la main, ni autrement.
        assert!(!srv.world.set(r, AIR, 0));
        srv.break_block(r, true);
        srv.explode_with(Vec3::new(r[0] as f64, r[1] as f64 + 1.0, r[2] as f64), 5.0, true);
        srv.on_msg(1, ClientMsg::Dig { pos: r });
        assert_eq!(lire(&mut srv, ASTRAL, r).0, b::STONE);
        assert!(srv.drops.is_empty());
        // La Terre s'enregistre ; l'Astral la lit toujours, et n'ecrit rien.
        srv.save_all();
        srv.enter(ASTRAL);
        srv.world.decharger_cubes(|_| false);
        assert_eq!((lire(&mut srv, ASTRAL, q).0, lire(&mut srv, ASTRAL, r).0), (b::GOLD_BLOCK, b::STONE));
        assert!(!d.join("d3_cubes.base").exists());
        // De nuit, les etres des contes viennent ; personne d'autre.
        for (dx, dz) in (-5..=5).flat_map(|a| (-5..=5).map(move |b| (a, b))) {
            let (x, z) = (p[0] + dx * 16, p[2] + dz * 16);
            let sol = shared::planete::source::source().unwrap().sol(x, z).0;
            for dy in -1..=1 {
                srv.world.charger_cube([x >> 4, (sol >> 4) + dy, z >> 4]);
            }
        }
        srv.spawning = true;
        srv.enter(ASTRAL);
        for _ in 0..600 {
            srv.tick += 1;
            srv.naissances_astrales();
        }
        assert!(srv.mobs.len() >= 3, "{} etres", srv.mobs.len());
        assert!(srv.mobs.iter().all(|m| fictif::etre(m.espece())));
        println!("{:?}", srv.mobs.iter().map(|m| mk::label(m.espece())).collect::<Vec<_>>());
        for _ in 0..40 {
            srv.tick();
        }
        // `/tp` en degres reste dans l'Astral.
        srv.sur_terre(1, 46.61, 7.10, None).unwrap();
        assert_eq!(srv.clients[&1].dim, ASTRAL);
        // Et l'on revient d'ou l'on est.
        let la = srv.clients[&1].pos;
        srv.clients.get_mut(&1).unwrap().combat.fight = false;
        srv.passer_l_astral(1).unwrap();
        assert_eq!((srv.clients[&1].dim, srv.clients[&1].pos), (GLOBE, la));
        srv.enter(GLOBE);
        assert!(srv.mobs.iter().all(|m| !fictif::etre(m.espece())));
        drop(srv);
        let _ = std::fs::remove_dir_all(&d);
    }
}

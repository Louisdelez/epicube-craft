//! Le vrai corps du joueur (fiche S8) : ce qu'il mange, boit, brule, et ce que le chaud et le froid lui font. Les lois sont dans
//! `science::vivant::corps` ; ici, ce que le monde lui donne (l'air, l'eau, le toit, le feu, ses habits, ses efforts) et ce que
//! le jeu en montre : la barre de faim, celle de la soif, les mots qui previennent et les blessures.
//!
//! - **La barre de faim** est son sucre : huit mille quatre cents kilojoules dans le foie et les muscles, plus ce que le ventre
//!   digere. Au repos, il en brule la moitie de ce qu'il depense, l'autre moitie vient de sa graisse. La barre vide, il ne court plus,
//!   mais il ne meurt pas : la faim tue en des semaines, quand la graisse et le muscle sont partis.
//! - **La barre de soif** est son eau : vide a dix pour cent de moins, le delire ; a dix-sept, la mort (`corps::mort`).
//! - **Le temps** du corps est celui du monde : un jour du jeu est un jour de faim et de soif. Ce qu'on fait compte en vrais
//!   kilojoules, au metre couru et au bloc casse, et non au temps qui passe : dix minutes de course restent dix minutes de course.
//! - **Les habits** : on s'habille selon la saison (d'une demi-tenue l'ete a deux tenues et demie l'hiver) ; les pieces chaudes et
//!   l'armure s'y ajoutent.
//!
//! Rien en creatif, en spectateur ni en Paisible ; dans l'Astral, le corps attend. La regle `vrai_corps` rend l'ancienne faim.
use crate::*;
use shared::science::vivant::aliment::{self as al, Aliment, VITAMINES};
use shared::science::vivant::corps::{Autour, Corps, Mal, SOMMEIL};
use glam::DVec3 as Vec3;
use shared::usa::dits::dit;

/// Le sucre d'un corps (kJ), et ce que vaut un point de la barre.
pub(crate) const SUCRE: f64 = 8400.0;
/// Ce que coute un point de fatigue du jeu (kJ) : dix metres de course, vingt blocs de terre.
const FATIGUE: f64 = 3.0;
/// Ce qu'une journee ordinaire ajoute au repos : etre debout, marcher un peu.
const DEBOUT: f64 = 1.4;
/// Ce qu'un estomac tient (kg), et une gorgee (L).
const VENTRE: f64 = 1.8;
const GORGEE: f64 = 0.5;

/// Le corps d'un joueur, et ce que le jeu en a deja montre.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Organisme {
    pub(crate) corps: Corps,
    /// Le sucre du foie et des muscles (kJ).
    pub(crate) reserve: f64,
    /// La faim montree la derniere fois : un ecart vient d'ailleurs (un gateau, un effet, une commande).
    montre: f64,
    /// L'heure du monde de sa derniere seconde.
    heure: f64,
    /// Ce qu'on lui a deja dit (un bit par mal), et l'eau montree au client.
    dit: u16,
    eau_dite: f64,
    /// Ce qui s'est repare depuis le dernier point de vie rendu.
    gueri: f64,
}

impl Organisme {
    pub(crate) fn neuf(faim: f64, heure: f64) -> Organisme {
        let faim = faim.clamp(0.0, 20.0);
        Organisme { corps: Corps::adulte(true), reserve: SUCRE * faim / 20.0, montre: faim, heure, dit: 0, eau_dite: -2.0, gueri: 0.0 }
    }

    /// Les points de vie qu'une heure debout repare : un en quatre heures, deux fois plus au lit ; rien a qui a soif ou le ventre vide,
    /// moitie moins a qui manque de vitamine C ou de fer.
    pub(crate) fn guerison(&self) -> f64 {
        if self.faim() < 6.0 || self.eau() < 8.0 {
            return 0.0;
        }
        let manque = self.corps.manques().iter().filter(|m| m.1 > 0.5).count();
        0.25 * 0.5f64.powi(manque.min(3) as i32)
    }

    pub(crate) fn faim(&self) -> f64 {
        20.0 * ((self.reserve + 0.9 * self.corps.digere) / SUCRE).clamp(0.0, 1.0)
    }

    pub(crate) fn eau(&self) -> f64 {
        20.0 * (1.0 + self.corps.soif() / 0.10).clamp(0.0, 1.0)
    }

    /// Il mange : faux si son ventre est deja plein.
    pub(crate) fn manger(&mut self, a: &Aliment, kilos: f64) -> bool {
        if self.corps.ventre + kilos > VENTRE && self.corps.ventre > 0.3 {
            return false;
        }
        self.corps.manger(a, kilos);
        // (L'eau en trop repart.)
        self.garder_l_eau();
        true
    }

    /// Il boit : faux s'il n'a pas soif.
    pub(crate) fn boire(&mut self, litres: f64) -> bool {
        if self.corps.soif() > -0.002 {
            return false;
        }
        self.corps.boire(litres);
        self.garder_l_eau();
        true
    }

    fn garder_l_eau(&mut self) {
        let trop = self.corps.soif() - 0.005;
        if trop > 0.0 {
            self.corps.eau /= 1.0 + trop / 1.005;
        }
    }

    /// Un bout de vie : `travail`, les kilojoules de ses efforts.
    pub(crate) fn vivre(&mut self, au: &Autour, heures: f64, travail: f64) -> Option<Mal> {
        let repos = self.corps.repos_w() * 3.6 * heures;
        let effort = if au.effort <= SOMMEIL { SOMMEIL } else { (au.effort + travail / repos.max(1.0)).min(12.0) };
        let avant = self.corps.digere;
        let mal = self.corps.vivre(&Autour { effort, ..*au }, heures);
        let vient = (avant - self.corps.digere).max(0.0);
        // Au repos la moitie vient du sucre, a la course les quatre cinquiemes.
        let part = 0.5 + 0.3 * ((effort - 1.0) / 8.0).clamp(0.0, 1.0);
        self.reserve = (self.reserve + vient - part * repos * effort.max(0.9)).clamp(0.0, SUCRE);
        mal
    }

    pub(crate) fn en_nombres(&self) -> Vec<f64> {
        let c = &self.corps;
        let mut v = vec![c.maigre, c.graisse, c.eau, c.sang, c.globules, c.frissons, c.ventre, c.digere, c.poison, c.alcool, c.coeur, c.peau, c.saigne, c.fievre, c.veille, c.dormi, self.reserve];
        v.extend(c.vitamines);
        v
    }

    pub(crate) fn de_nombres(n: &[f64], heure: f64) -> Option<Organisme> {
        if n.len() != 25 || n.iter().any(|x| !x.is_finite()) || n[0] <= 0.0 {
            return None;
        }
        let mut o = Organisme::neuf(20.0, heure);
        let c = &mut o.corps;
        for (k, x) in [&mut c.maigre, &mut c.graisse, &mut c.eau, &mut c.sang, &mut c.globules, &mut c.frissons, &mut c.ventre, &mut c.digere, &mut c.poison, &mut c.alcool, &mut c.coeur, &mut c.peau, &mut c.saigne, &mut c.fievre, &mut c.veille, &mut c.dormi].into_iter().enumerate() {
            *x = n[k];
        }
        c.vitamines.copy_from_slice(&n[17..25]);
        o.reserve = n[16].clamp(0.0, SUCRE);
        o.montre = o.faim();
        Some(o)
    }

    /// L'etat du corps, en quelques lignes (`/corps`).
    pub(crate) fn fiche(&self) -> Vec<String> {
        let c = &self.corps;
        let mut l = vec![
            dit("Poids : {} kg, dont {} de graisse ; au cœur, {} degrés.", &[&format!("{:.1}", c.masse()), &format!("{:.1}", c.graisse), &format!("{:.1}", c.coeur)]),
            dit("Sucre en réserve : {} % ; eau : il manque {} L.", &[&format!("{:.0}", 100.0 * self.reserve / SUCRE), &format!("{:.1}", (-c.soif()).max(0.0) * shared::science::vivant::corps::EAU * (c.maigre + c.graisse))]),
        ];
        let m = c.manques();
        if m.is_empty() {
            l.push("Aucune vitamine ne manque.".to_string());
        }
        for (k, x) in m {
            l.push(dit("{} : la réserve est entamée ({} % du chemin vers {}).", &[VITAMINES[k].nom, &format!("{:.0}", 100.0 * x), VITAMINES[k].mal]));
        }
        l
    }
}

/// Les mots qui previennent, dans l'ordre des bits de `dit` ; au-dela, les vitamines.
const MOTS: [(Mal, &str); 5] = [
    (Mal::Soif, "Tu as soif : bois de l'eau douce, la main vide sur l'eau ou au tokkuri"),
    (Mal::Faim, "Tu maigris : ton corps vit sur sa graisse, puis sur ses muscles"),
    (Mal::Froid, "Tu trembles de froid : couvre-toi, abrite-toi ou approche-toi d'un feu"),
    (Mal::Chaleur, "Tu as trop chaud : à l'ombre, à l'eau, et bois"),
    (Mal::Alcool, "La tête te tourne : tu as trop bu"),
];

/// L'aliment qui rend chaque vitamine, pour qui en manque.
const REMEDES: [&str; 8] = [
    "des agrumes, des baies ou du chou",
    "des carottes, de la courge, du fromage ou des œufs",
    "du porc, des haricots ou du grain complet",
    "de la viande, du poisson ou des champignons",
    "de la viande, du lait ou des œufs",
    "du soleil sur la peau ou du poisson",
    "de la viande, des haricots ou du chocolat",
    "du poisson, des fruits de mer ou des algues",
];

impl Server {
    /// Les corps vivent-ils selon les vraies lois, dans ce monde ?
    pub(crate) fn vrai_corps(&self) -> bool {
        self.game.on(shared::gamerules::VRAI_CORPS) && !shared::terre::fige(self.dim) && self.rules.difficulty != shared::rules::PEACEFUL
    }

    /// Ce que l'air, le toit, l'eau et le feu font a un corps qui est la.
    fn autour_du_corps(&self, c: &Client) -> Autour {
        let p = Vec3::from(c.pos);
        let q = [p.x.floor() as i32, (p.y + 1.0).floor() as i32, p.z.floor() as i32];
        let (jour, lampes) = self.light_levels(q, true, 0);
        let eau = self.world.water([q[0], q[1] - 1, q[2]]) && self.world.water(q);
        // (L'eau qu'il a sur la tete n'est pas un toit.)
        let toit = !eau && self.sous_un_toit(q);
        // Le jour, de 0 (minuit) a 1 (midi) ; l'air est le plus chaud deux heures apres midi.
        let heure = self.heure_du_jour() / 24000.0 + 0.25;
        let soleil = (std::f64::consts::TAU * (heure - 0.5)).cos().max(0.0);
        let (mut t, mut humide, mut vent, clair) = if self.dim == shared::terre::GLOBE {
            let a = self.air_terre(p);
            (a.temps.degres as f64, a.humide as f64 / 100.0, a.force() as f64, 1.0 - 0.8 * a.temps.nuages as f64)
        } else {
            let (_, haut, n) = self.normales_le(q, self.day);
            let t = (n.degres - shared::planete::air::GRADIENT * haut as f32) as f64 + 0.5 * n.ecart as f64 * (std::f64::consts::TAU * (heure - 0.583)).cos();
            (t, n.humide as f64 / 100.0, n.force as f64, 1.0 - 0.8 * n.nuages as f64 / 100.0)
        };
        // On s'habille selon la saison ; puis ce qu'on porte.
        let chaudes = c.armor.iter().flatten().filter(|s| shared::kori::warm(&[Some(**s), None, None, None])).count() as f64;
        let habits = (1.0 + (18.0 - t) / 22.0).clamp(0.5, 2.5) + 0.8 * chaudes + 0.2 * (c.armor.iter().flatten().count() as f64 - chaudes);
        if toit && jour == 0 {
            // Au fond d'une grotte ou d'une mine : la moyenne de l'annee, et pas un souffle.
            t = (0..12).map(|k| self.climat_le(q, self.day + 30 * k)).map(|(_, h, n)| (n.degres - shared::planete::air::GRADIENT * h as f32) as f64).sum::<f64>() / 12.0;
            (humide, vent) = (0.85, 0.0);
        } else if toit {
            // Une maison garde la moitie de ce qui manque a dix-huit degres.
            t += 0.5 * (18.0 - t).max(0.0);
            vent = 0.0;
        }
        if lampes >= 10 || self.tick < c.chaud {
            t += if toit { 14.0 } else { 8.0 };
        }
        if eau {
            // Une riviere ou un lac suivent la moyenne du mois, sans le jour ni la nuit, et ne passent pas sous le gel.
            let (_, haut, n) = self.normales_le(q, self.day);
            t = (n.degres - shared::planete::air::GRADIENT * haut as f32).max(1.0) as f64;
        }
        Autour { t, humide, vent, habits, soleil: if toit { 0.0 } else { 700.0 * soleil * clair }, eau, effort: if c.sleeping.is_some() { SOMMEIL } else { DEBOUT } }
    }

    /// Une fois par seconde : chaque corps vit son bout de journee.
    pub(crate) fn tick_corps(&mut self) {
        if self.tick % TPS as u64 != 13 {
            return;
        }
        let vrai = self.vrai_corps();
        let heure = self.horloge_jours() * 24.0;
        // Ce qu'une seconde fait d'heures, selon l'echelle du temps.
        let seconde = self.echelle() / shared::temps::HEURE;
        let ici: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim).map(|(id, _)| *id).collect();
        if shared::terre::fige(self.dim) {
            // Dans l'Astral, le corps est reste sur la Terre : il attend, ni faim ni soif.
            for id in ici {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.organisme.is_some()) {
                    c.exhaustion = 0.0;
                    c.organisme.as_mut().unwrap().heure = heure;
                }
            }
            return;
        }
        for id in ici {
            let c = &self.clients[&id];
            if !vrai || shared::rules::invulnerable(c.mode) {
                let c = self.clients.get_mut(&id).unwrap();
                if c.organisme.take().is_some() {
                    c.send(ServerMsg::Corps { eau: -1.0, coeur: 37.0 });
                }
                continue;
            }
            let au = self.autour_du_corps(c);
            let c = self.clients.get_mut(&id).unwrap();
            let faim = c.hunger;
            let mut o = c.organisme.take().unwrap_or_else(|| Box::new(Organisme::neuf(faim, heure)));
            // Une nuit dormie passe d'un coup : il a vecu ces heures-la en dormant.
            let saut = heure - o.heure;
            o.heure = heure;
            // Ce qui a nourri ou affame par ailleurs : un gateau, un repas de village, un effet, une commande.
            let ecart = faim - o.montre;
            if ecart > 1e-6 {
                o.corps.manger(&shared::aliments::plat(), 0.045 * ecart);
                o.reserve = (o.reserve + 0.02 * ecart * SUCRE).min(SUCRE);
            } else if ecart < -1e-6 {
                o.corps.digere = 0.0;
                o.reserve = SUCRE * faim / 20.0;
            }
            if (4.0 * seconde..=16.0).contains(&saut) {
                o.vivre(&Autour { effort: SOMMEIL, t: au.t.max(16.0), vent: 0.0, eau: false, habits: 2.5, ..au }, saut, 0.0);
            }
            let travail = FATIGUE * std::mem::take(&mut c.exhaustion).max(0.0);
            let mal = o.vivre(&au, seconde, travail);
            (o.montre, c.hunger) = (o.faim(), o.faim());
            c.saturation = if o.reserve > 0.3 * SUCRE { 1.0 } else { 0.0 };
            // Sur la Terre, `air` montre le givre et la fievre que ce corps a vraiment.
            c.peau.froid = ((36.0 - o.corps.coeur) / 2.0).clamp(0.0, 1.0) as f32;
            c.peau.chaud = ((o.corps.coeur - 38.2) / 1.8).clamp(0.0, 1.0) as f32;
            c.stats_dirty = true;
            let eau = o.eau();
            if (eau - o.eau_dite).abs() >= 0.2 {
                o.eau_dite = eau;
                c.send(ServerMsg::Corps { eau, coeur: o.corps.coeur });
            }
            // Il se repare, bien plus vite couche, s'il a de quoi.
            let dort = self.clients[&id].sleeping.is_some();
            let regle = self.regen && self.game.on(shared::gamerules::NATURAL_REGENERATION);
            let heures = seconde * if dort { 2.0 } else { 1.0 } + if (4.0 * seconde..=16.0).contains(&saut) { saut * 2.0 } else { 0.0 };
            o.gueri += if regle { heures * o.guerison() } else { 0.0 };
            if let Some(c) = self.clients.get_mut(&id).filter(|_| o.gueri >= 1.0) {
                c.hp = (c.hp + o.gueri.floor()).min(c.max_hp());
                o.gueri = o.gueri.fract();
            }
            self.maux_du_corps(id, &mut o, mal);
            if let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead) {
                c.organisme = Some(o);
            }
        }
    }

    /// Ce que ses maux lui font sentir, et lui font.
    fn maux_du_corps(&mut self, id: u32, o: &mut Organisme, mal: Option<Mal>) {
        use shared::effects as fx;
        let c = &o.corps;
        let manques = c.manques();
        // (Le mal, ce qu'il pese : 0 rien, 1 il blesse, et le degat qu'il fait.)
        let poids = [
            -c.soif() / 0.10,
            (0.10 - c.gras()) / 0.08,
            (36.0 - c.coeur) / 2.0,
            (c.coeur - 38.2) / 1.8,
            c.alcool / 2.0,
        ];
        let degats = [blessure::Dmg::Soif, blessure::Dmg::Starve, blessure::Dmg::Freeze, blessure::Dmg::Canicule, blessure::Dmg::Magic];
        let mut dire: Vec<String> = Vec::new();
        for (k, x) in poids.iter().enumerate() {
            let seuil = if k == 0 { 0.35 } else { 0.3 };
            if *x > seuil && o.dit & 1 << k == 0 {
                o.dit |= 1 << k;
                dire.push(MOTS[k].1.to_string());
            } else if *x < seuil * 0.4 {
                o.dit &= !(1 << k);
            }
        }
        for k in 0..8 {
            let x = manques.iter().find(|m| m.0 == k).map_or(0.0, |m| m.1);
            if x > 0.4 && o.dit & 1 << (5 + k) == 0 {
                o.dit |= 1 << (5 + k);
                dire.push(dit("{} : ton corps en manque, et {} vient. Mange {}.", &[VITAMINES[k].nom, VITAMINES[k].mal, REMEDES[k]]));
            } else if x == 0.0 {
                o.dit &= !(1 << (5 + k));
            }
        }
        let seconde = self.tick / TPS as u64;
        let mut effets: Vec<fx::Effect> = Vec::new();
        if seconde % 8 == 0 {
            // Le delire de la soif et de l'ivresse ; ce que chaque manque ote.
            if poids[0] > 0.8 || poids[4] > 0.4 {
                effets.push(fx::Effect::new(fx::NAUSEA, 0, 200));
            }
            if poids[0] > 0.6 || poids[2] > 0.5 {
                effets.push(fx::Effect::new(fx::SLOWNESS, 0, 200));
            }
            let nuit = self.heure_du_jour() > 13_000.0;
            for (k, x) in manques.iter().filter(|m| m.1 >= 1.0) {
                let _ = x;
                match k {
                    0 | 5 => effets.push(fx::Effect::new(fx::WEAKNESS, 0, 200)),
                    1 if nuit => effets.push(fx::Effect::new(fx::BLINDNESS, 0, 200)),
                    2 | 7 => effets.push(fx::Effect::new(fx::SLOWNESS, 0, 200)),
                    3 => effets.push(fx::Effect::new(fx::NAUSEA, 0, 100)),
                    4 | 6 => effets.push(fx::Effect::new(fx::MINING_FATIGUE, 0, 200)),
                    _ => {}
                }
            }
        }
        for t in dire {
            self.info(id, &t);
        }
        for e in effets {
            self.give_effect(id, e);
        }
        // Ce qui tue : le noyau le dit ; avant cela, un point toutes les quatre secondes au bord du gouffre.
        let mort = mal.filter(|_| c.mort().is_some());
        let k = mort.map(|m| match m {
            Mal::Soif => 0,
            Mal::Faim => 1,
            Mal::Froid => 2,
            Mal::Chaleur => 3,
            _ => 4,
        });
        if let Some(k) = k {
            self.hurt(id, 1000.0, degats[k], Vec3::ZERO, false, shared::proto::blow::PLAIN);
        } else if seconde % 4 == 0 {
            if let Some(k) = (0..5).filter(|k| poids[*k] >= 1.0 && *k != 4).max_by(|a, b| poids[*a].total_cmp(&poids[*b])) {
                self.hurt(id, 1.0, degats[k], Vec3::ZERO, false, shared::proto::blow::PLAIN);
            }
        }
    }

    /// La main vide sur l'eau : on boit a meme. Vrai si l'on a bu, ou si l'eau est salee.
    pub(crate) fn boire_a_meme(&mut self, id: u32, p: [i32; 3]) -> bool {
        if !self.vrai_corps() || !self.world.water(p) {
            return false;
        }
        let salee = if self.dim == shared::terre::GLOBE {
            p[1] <= 1
        } else {
            p[1] <= self.world.graine().sea() && shared::gen::pays_at(self.world.graine(), p[0], p[2]).is_ocean()
        };
        let maintenant = Instant::now();
        let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead && c.inv[c.sel].is_none() && maintenant >= c.next_eat) else { return false };
        let Some(o) = c.organisme.as_deref_mut() else { return false };
        c.next_eat = maintenant + Duration::from_millis(700);
        if salee {
            // Les reins rendent plus d'eau qu'elle n'en apporte.
            if o.corps.soif() < -0.02 {
                o.corps.eau -= 0.5 * GORGEE;
            }
            self.info(id, "Cette eau est salée : elle donne plus soif encore");
            return true;
        }
        if o.boire(GORGEE) {
            let eau = o.eau();
            o.eau_dite = eau;
            let coeur = o.corps.coeur;
            c.send(ServerMsg::Corps { eau, coeur });
            self.sound(p, shared::proto::sound::BETE, shared::proto::sound::BETE_TRAITE_CERF);
        }
        true
    }

    /// Ce qu'on avale : le mets et sa portion. None : ce corps-la suit l'ancienne regle ; faux : le ventre est plein.
    pub(crate) fn avaler(c: &mut Client, quoi: shared::items::Id) -> Option<bool> {
        let o = c.organisme.as_deref_mut()?;
        let ok = match quoi {
            shared::items::MILK_BUCKET => o.manger(&al::LAIT, 2.0 * shared::aliments::LAMPEE),
            _ => match shared::aliments::aliment(quoi) {
                Some((a, kg)) => o.manger(&a, kg),
                None => true,
            },
        };
        (o.montre, c.hunger) = (o.faim(), o.faim());
        Some(ok)
    }
}

#[cfg(test)]
mod essai {
    use super::*;
    use shared::blocks::*;
    use shared::items::{self, Stack};
    use std::sync::mpsc;

    /// Une dalle de pierre dans le ciel d'un monde (la Suisse : un vrai climat), un joueur en survie dessus.
    fn monde(jour: u64) -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.enter(shared::terre::SUISSE);
        srv.spawning = false;
        for (x, z) in (-10..=10).flat_map(|a| (-10..=10).map(move |b| (a, b))) {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 200, z], STONE, 0);
            for y in 201..=208 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        (srv.day, srv.time) = (jour, 0.3);
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 201.0, 0.5]);
        (c.ready, c.dim, c.sel, c.on_ground) = (true, srv.dim, 0, true);
        srv.clients.insert(1, c);
        (srv, rx)
    }

    /// Le jour le plus chaud ou le plus froid de l'annee.
    fn saison(chaud: bool) -> u64 {
        let (srv, _rx) = monde(0);
        let t = |d: &u64| srv.journee_le([0, 200, 0], *d).0.t * if chaud { 1.0 } else { -1.0 };
        (0..365).max_by(|a, b| t(a).total_cmp(&t(b))).unwrap()
    }

    /// Des heures du corps, par la vraie fonction du serveur.
    fn heures(srv: &mut Server, n: f64) {
        for _ in 0..(n / 0.04).round() as u32 {
            srv.time += 0.04 / 24.0;
            (srv.day, srv.time) = (srv.day + srv.time as u64, srv.time.fract());
            srv.tick = srv.tick / 20 * 20 + 33;
            srv.tick_corps();
        }
    }

    fn corps(srv: &Server) -> &Organisme {
        srv.clients[&1].organisme.as_deref().expect("un vrai corps")
    }

    fn tient(srv: &mut Server, id: Option<items::Id>, n: u8) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv = [None; 36];
        c.inv[0] = id.map(|i| Stack::new(i, n));
        c.next_eat = Instant::now() - Duration::from_secs(1);
    }

    /// Un jour d'ete sans rien : la faim et la soif ont baisse, personne n'est mort ; en trois a six jours, la soif tue.
    #[test]
    fn un_jour_sans_boire_ni_manger() {
        let (mut srv, _rx) = monde(saison(true));
        heures(&mut srv, 0.1);
        let c = &srv.clients[&1];
        assert!(c.hunger > 19.0 && corps(&srv).eau() > 19.0);
        heures(&mut srv, 24.0);
        let c = &srv.clients[&1];
        println!("apres un jour : faim {:.1}, eau {:.1}, vie {:.0}, coeur {:.1}", c.hunger, corps(&srv).eau(), c.hp, corps(&srv).corps.coeur);
        assert!((3.0..12.0).contains(&c.hunger) && (6.0..17.0).contains(&corps(&srv).eau()) && c.hp >= 20.0);
        let mut n = 0;
        // (La blessure ote tout ; c'est `tick` qui prononce la mort.)
        while srv.clients[&1].hp > 0.0 && n < 300 {
            heures(&mut srv, 1.0);
            n += 1;
        }
        println!("mort de soif apres {} heures de plus", n);
        assert!((24..150).contains(&n));
        assert_eq!(srv.clients[&1].cause.as_ref().map(|c| c.kind), Some(blessure::Dmg::Soif));
    }

    /// On boit a l'eau douce, la main vide ; l'eau de mer donne soif ; on mange jusqu'a ce que le ventre soit plein ; et trois
    /// repas et deux litres et demi par jour gardent un corps en forme un mois durant.
    #[test]
    fn boire_manger_et_tenir() {
        let (mut srv, _rx) = monde(saison(true));
        srv.world.set([1, 201, 0], WATER, 0);
        heures(&mut srv, 8.0);
        let avant = corps(&srv).eau();
        tient(&mut srv, None, 0);
        assert!(srv.boire_a_meme(1, [1, 201, 0]));
        assert!(corps(&srv).eau() > avant + 1.0, "une gorgee d'un demi-litre : {avant} -> {}", corps(&srv).eau());
        assert!(!srv.boire_a_meme(1, [2, 201, 0]), "il n'y a pas d'eau la");
        let faim = srv.clients[&1].hunger;
        tient(&mut srv, Some(items::BREAD), 9);
        assert!(srv.eat(1));
        let c = &srv.clients[&1];
        assert!(c.hunger > faim + 3.0 && c.inv[0].unwrap().n == 8, "{faim} -> {}", c.hunger);
        for _ in 0..12 {
            srv.clients.get_mut(&1).unwrap().next_eat = Instant::now() - Duration::from_secs(1);
            srv.eat(1);
        }
        let c = &srv.clients[&1];
        println!("pains manges d'affilee : {}, ventre {:.2} kg", 9 - c.inv[0].unwrap().n, corps(&srv).corps.ventre);
        assert!(c.inv[0].unwrap().n >= 1 && corps(&srv).corps.ventre <= VENTRE + 0.01);
        // Un mois a trois repas varies par jour.
        let m0 = corps(&srv).corps.masse();
        for j in 0..30 {
            for k in 0..3 {
                heures(&mut srv, 8.0);
                let plat = [[items::BREAD, items::NABE, items::APPLE], [items::COOKED_RICE, items::BENTO, items::CARROT_ITEM], [items::BREAD, items::COOKED_FISH, items::EDAMAME]][(j + k) % 3];
                for id in plat {
                    tient(&mut srv, Some(id), 2);
                    srv.eat(1);
                }
                for _ in 0..2 {
                    tient(&mut srv, None, 0);
                    srv.boire_a_meme(1, [1, 201, 0]);
                }
            }
        }
        let (c, o) = (&srv.clients[&1], corps(&srv));
        println!("apres un mois : {:.1} kg (de {m0:.1}), faim {:.1}, eau {:.1}, manques {:?}", o.corps.masse(), c.hunger, o.eau(), o.corps.manques());
        assert!(c.hp >= 20.0 && (o.corps.masse() - m0).abs() < 6.0 && o.eau() > 12.0);
    }

    /// Une nuit d'hiver dehors refroidit sans tuer qui est habille ; l'eau glacee tue en une heure ou deux ; un feu rechauffe.
    #[test]
    fn le_froid() {
        let (mut srv, _rx) = monde(saison(false));
        srv.time = 0.6;
        heures(&mut srv, 9.0);
        let c = &srv.clients[&1];
        let t = srv.autour_du_corps(c);
        println!("nuit d'hiver : air {:.1}, habits {:.1} clo, coeur {:.1}, vie {:.0}", t.t, t.habits, corps(&srv).corps.coeur, c.hp);
        assert!(c.hp > 0.0 && corps(&srv).corps.coeur > 35.0);
        for (x, z) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            for y in 201..=203 {
                srv.world.set([x, y, z], WATER, 0);
            }
        }
        let mut n = 0.0;
        while srv.clients[&1].hp > 0.0 && n < 12.0 {
            heures(&mut srv, 0.2);
            n += 0.2;
        }
        println!("dans l'eau glacee : mort en {n:.1} h");
        assert!((0.4..4.0).contains(&n));
    }

    /// La regle eteinte, le creatif et le Paisible gardent l'ancienne faim ; le corps se garde d'une partie a l'autre.
    #[test]
    fn regle_et_sauvegarde() {
        let (mut srv, _rx) = monde(100);
        heures(&mut srv, 30.0);
        let o = corps(&srv).clone();
        let lu = Organisme::de_nombres(&o.en_nombres(), 0.0).unwrap();
        assert_eq!((lu.corps, lu.reserve), (o.corps, o.reserve));
        srv.game.0[shared::gamerules::VRAI_CORPS] = 0;
        heures(&mut srv, 0.1);
        assert!(srv.clients[&1].organisme.is_none());
        srv.game.0[shared::gamerules::VRAI_CORPS] = 1;
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        heures(&mut srv, 0.1);
        assert!(srv.clients[&1].organisme.is_none());
    }

    /// Trois mois de pain et d'eau : le scorbut vient, le jeu le dit, et le chou le guerit.
    #[test]
    fn le_scorbut() {
        let (mut srv, rx) = monde(saison(true));
        srv.world.set([1, 201, 0], WATER, 0);
        let jour = |srv: &mut Server, quoi: items::Id| {
            for _ in 0..4 {
                heures(srv, 6.0);
                tient(srv, Some(quoi), 1);
                srv.eat(1);
                for _ in 0..2 {
                    tient(srv, None, 0);
                    srv.boire_a_meme(1, [1, 201, 0]);
                }
            }
        };
        heures(&mut srv, 0.1);
        let mut n = 0;
        while n < 120 && corps(&srv).corps.manques().iter().all(|m| m.0 != 0 || m.1 < 1.0) {
            jour(&mut srv, items::BREAD);
            n += 1;
        }
        println!("scorbut au bout de {n} jours de pain");
        assert!((45..90).contains(&n));
        let dit: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect();
        assert!(dit.iter().any(|t| t.contains("le scorbut")), "{dit:?}");
        let chou = shared::apport::CHOU as items::Id;
        for _ in 0..12 {
            jour(&mut srv, chou);
        }
        assert!(corps(&srv).corps.manques().iter().all(|m| m.0 != 0 || m.1 < 0.9));
    }
}

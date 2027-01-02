//! Les vraies betes de la ferme (fiche S8) : chacune a son sexe, son age, son poids, sa graisse, son ventre et son pis. Les lois
//! sont dans `science::vivant::bete` ; ici, ce que le monde leur donne : l'herbe des pres ou elles peuvent aller, le foin
//! pose pres d'elles, le grain de la main ; et ce qu'elles rendent : le lait, les oeufs, la laine, les petits, le fumier.
//!
//! - Une bete vit ses journees une a une, quand le jour a passe et qu'un joueur est a moins de `PRES` blocs. Loin de tous,
//!   elle attend : elle ne meurt pas de faim parce qu'on est parti en voyage.
//! - Celle dont personne ne s'est jamais occupe est chez elle : elle trouve toujours de quoi vivre. Des qu'on la nourrit, la
//!   trait ou la tond, elle depend de nous.
//! - L'herbe pousse selon le vrai temps du lieu (`bete::herbe`) sur les blocs d'herbe qu'elle atteint a pied, a vingt-quatre blocs
//!   au plus ; toutes les betes du meme pre se la partagent selon leur appetit.
//!
//! Approximations : l'herbe broutee ne laisse pas de trace sur le bloc ; pas d'eau a boire ; la poule et le cochon glanent sur le
//! pre une part fixe de ce qui y pousse ; le petit tete n'importe quelle mere de son espece a seize blocs.
use crate::*;
use glam::DVec3 as Vec3;
use shared::science::vivant::bete::{self, Bete, Fourrage, ESPECES};
use shared::blocks::{self, AIR, FARMLAND, GRASS};
use shared::items::{self, Stack};
use shared::mobs as mk;
use shared::usa::dits::dit;
use shared::vivant_jeu::{bete_de_ferme, fourrage};
use std::collections::{HashSet, VecDeque};

/// Jusqu'ou un joueur fait vivre les betes, jusqu'ou elles vont brouter, et d'ou elles vont chercher une botte (blocs).
const PRES: f64 = 96.0;
const PATURE: i32 = 24;
const BOTTES: i32 = 6;
/// Ce que le troupeau prend de l'herbe qui pousse : le reste est foule ou garde pour repousser.
const BROUTE: f64 = 0.7;
/// Ce que la poule et le cochon glanent (graines, vers, racines), au regard de l'herbe qui pousse.
const GLANE: f64 = 0.03;
/// Un seau (L), et au plus les jours vecus d'un coup.
const SEAU: f64 = 10.0;
const RATTRAPE: f64 = 30.0;
/// Les betes qu'on fait vivre par seconde, au plus.
const PAR_TOUR: usize = 24;

/// Ce qui fait vivre une bete de la ferme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Etat {
    pub(crate) bete: Bete,
    /// Le jour du monde jusqu'ou elle a vecu.
    pub(crate) depuis: f64,
    /// Quelqu'un s'en occupe : elle ne vit plus que de ce qu'on lui donne et de son pre.
    pub(crate) tenue: bool,
    pub(crate) lait: f64,
    pub(crate) laine: f64,
    pub(crate) oeufs: f64,
    pub(crate) fumier: f64,
    /// Ce qu'elle a trouve au dernier jour, au regard de son appetit ; les jours que son pis est reste plein.
    pub(crate) repue: f64,
    pub(crate) plein: f64,
    /// Ses vivres : le melange, et les kilos de matiere seche.
    pub(crate) vivres: Option<(Fourrage, f64)>,
    /// Ce qu'elle vaut pour son lait, sa laine ou ses oeufs, au regard de sa race (1) : ce qu'elle tient de ses parents et
    /// transmet, ce que sa vie y a ajoute et ne se transmet pas ; et ce que vaut le pere du petit qu'elle porte.
    pub(crate) don: f64,
    pub(crate) acquis: f64,
    pub(crate) pere: f64,
}

/// D'une vache a l'autre d'un meme troupeau, le lait varie d'un cinquieme ; trois dixiemes de cette variance se transmettent
/// (l'heritabilite du lait).
const ECART_DON: f64 = 0.2 * 0.5477;
const ECART_ACQUIS: f64 = 0.2 * 0.8367;

/// Un tirage de Gauss.
fn normale(rng: &mut shared::util::Rng) -> f64 {
    (-2.0 * (1.0 - rng.d()).ln()).sqrt() * (std::f64::consts::TAU * rng.d()).cos()
}

impl Etat {
    fn neuf(bete: Bete, depuis: f64) -> Etat {
        Etat { bete, depuis, tenue: false, lait: 0.0, laine: 0.0, oeufs: 0.0, fumier: 0.0, repue: 1.0, plein: 0.0, vivres: None, don: 1.0, acquis: 0.0, pere: 1.0 }
    }

    /// Pour la sauvegarde : une suite de nombres.
    pub(crate) fn en_nombres(&self) -> Vec<f64> {
        let (b, v) = (&self.bete, self.vivres.unwrap_or((bete::FOIN, 0.0)));
        vec![
            b.espece as f64, b.femelle as u8 as f64, b.age, b.masse, b.reserve, b.plus_lourde, b.pleine.unwrap_or(-1.0), b.traite.unwrap_or(-1.0),
            self.tenue as u8 as f64, self.lait, self.laine, self.oeufs, self.fumier, self.repue, self.plein, v.0.ms, v.0.em, v.0.fibre, v.0.proteine, v.1,
            self.don, self.acquis, self.pere,
        ]
    }

    pub(crate) fn de_nombres(n: &[f64], depuis: f64) -> Option<Etat> {
        if n.len() != 23 || n.iter().any(|x| !x.is_finite()) || n[0] < 0.0 || n[0] >= ESPECES.len() as f64 || n[3] <= 0.0 {
            return None;
        }
        let ou = |x: f64| (x >= 0.0).then_some(x);
        let bete = Bete { espece: n[0] as u8, femelle: n[1] > 0.0, age: n[2], masse: n[3], reserve: n[4], plus_lourde: n[5], pleine: ou(n[6]), traite: ou(n[7]), morte: false };
        let vivres = (n[19] > 0.0).then_some((Fourrage { ms: n[15], em: n[16], fibre: n[17], proteine: n[18] }, n[19]));
        Some(Etat { bete, depuis, tenue: n[8] > 0.0, lait: n[9], laine: n[10], oeufs: n[11], fumier: n[12], repue: n[13], plein: n[14], vivres, don: n[20], acquis: n[21], pere: n[22] })
    }

    /// Ce qu'elle donne au regard de sa race.
    pub(crate) fn valeur(&self) -> f64 {
        (self.don + self.acquis).clamp(0.3, 3.0)
    }

    /// Des vivres de plus, meles aux autres.
    fn donner(&mut self, f: Fourrage, kilos: f64) {
        self.vivres = Some(match self.vivres {
            Some((g, n)) if n > 0.0 => (Fourrage::melange(&[(g, n), (f, kilos)]), n + kilos),
            _ => (f, kilos),
        });
    }

    /// Ce qu'elle mangerait en un jour (kg de matiere seche), a volonte.
    fn faim(&self) -> f64 {
        self.bete.espece().appetit * self.bete.masse.powf(0.75) * if self.bete.traite.is_some() { 1.4 } else { 1.0 }
    }

    /// L'age du jeu (en secondes, negatif pour un petit) qui va avec le sien.
    fn age_du_jeu(&self) -> f64 {
        let a = self.bete.age / self.bete.espece().puberte;
        if a >= 1.0 { 0.0 } else { (-mk::BABY_TIME * (1.0 - a)).min(-3.0) }
    }

    /// Le petit tete encore : jusqu'au cinquieme de son enfance (trois mois pour un veau, sept semaines pour un agneau).
    fn tete(&self) -> bool {
        self.bete.espece().oeufs == 0.0 && self.bete.age < 0.2 * self.bete.espece().puberte
    }
}

/// Un pre d'un seul tenant : ses cases, et ses metres carres d'herbe.
struct Pre {
    cases: HashSet<[i32; 2]>,
    herbe: f64,
}

impl Server {
    /// Cette bete vit-elle selon les vraies lois ? Son espece dans le noyau.
    pub(crate) fn vraie_bete(&self, m: &mobs::Mob) -> Option<u8> {
        if !self.vrai_vivant() || m.age_lock {
            return None;
        }
        bete_de_ferme(m.espece())
    }

    /// Son etat ; une bete qu'on n'avait pas encore regardee en recoit un : quatre adultes sur cinq sont des femelles, d'un a quatre
    /// ans de plus que leur puberte, et quatre meres sur cinq ont eu un petit dans l'annee.
    pub(crate) fn etat_de(&mut self, i: usize) -> Option<&mut Etat> {
        let k = self.vraie_bete(&self.mobs[i])?;
        if self.mobs[i].ferme.is_none() {
            let e = &ESPECES[k as usize];
            let maintenant = self.horloge_jours();
            let femelle = self.rng.chance(0.8);
            let jeune = self.mobs[i].age < 0.0;
            let mut b = if jeune {
                Bete::agee(k, femelle, e.puberte * (1.0 + self.mobs[i].age / mk::BABY_TIME).clamp(0.0, 0.99))
            } else {
                Bete::agee(k, femelle, e.puberte * (1.2 + 2.0 * self.rng.d()))
            };
            if !jeune && femelle && e.lait > 0.0 && self.rng.chance(0.8) {
                b.traite = Some(30.0 + 200.0 * self.rng.d());
            }
            let mut f = Etat::neuf(b, maintenant);
            (f.don, f.acquis) = (1.0 + ECART_DON * normale(&mut self.rng), ECART_ACQUIS * normale(&mut self.rng));
            f.lait = if b.traite.is_some() { 0.6 * e.lait } else { 0.0 };
            f.laine = if jeune || self.mobs[i].shorn > 0.0 { 0.0 } else { e.laine * (0.5 + 0.5 * self.rng.d()) };
            self.mobs[i].ferme = Some(Box::new(f));
        }
        self.mobs[i].ferme.as_deref_mut()
    }

    /// Le pre ou cette bete peut aller a pied : tout ce qui se touche sans cloture, a `PATURE` blocs au plus.
    fn pre_de(&self, pos: Vec3) -> Pre {
        let c = [pos.x.floor() as i32, (pos.y + 0.1).floor() as i32, pos.z.floor() as i32];
        let libre = |x: i32, y: i32, z: i32| self.world.get([x, y, z]).is_some_and(|(b, m)| !blocks::solid(b, m));
        // On monte sur un bloc plein, pas sur une barriere.
        let plein = |x: i32, y: i32, z: i32| self.world.get([x, y, z]).is_some_and(|(b, m)| blocks::solid(b, m) && blocks::shape(b) == blocks::Shape::Cube);
        let mut pre = Pre { cases: HashSet::new(), herbe: 0.0 };
        let mut file = VecDeque::new();
        let Some(y) = [0, -1, 1, -2, 2, -3].iter().map(|d| c[1] + d).find(|y| plein(c[0], *y - 1, c[2]) && libre(c[0], *y, c[2])) else { return pre };
        pre.cases.insert([c[0], c[2]]);
        file.push_back([c[0], y, c[2]]);
        while let Some([x, y, z]) = file.pop_front() {
            if self.world.get([x, y - 1, z]).is_some_and(|b| b.0 == GRASS) {
                pre.herbe += 1.0;
            }
            for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let (u, w) = (x + dx, z + dz);
                if (u - c[0]).abs() > PATURE || (w - c[2]).abs() > PATURE || pre.cases.contains(&[u, w]) {
                    continue;
                }
                if let Some(h) = [y, y - 1, y + 1].into_iter().find(|h| plein(u, *h - 1, w) && libre(u, *h, w) && (*h <= y || libre(x, y + 1, z))) {
                    pre.cases.insert([u, w]);
                    file.push_back([u, h, w]);
                }
            }
        }
        pre
    }

    /// Une fois par seconde : les betes de la ferme qui ont un jour de retard le vivent.
    pub(crate) fn etable_cycle(&mut self) {
        if !self.vrai_vivant() {
            return;
        }
        let maintenant = self.horloge_jours();
        let rythme = self.rythme_du_vivant();
        let joueurs: Vec<Vec3> = self.clients.values().filter(|c| !c.dead).map(|c| Vec3::from_array(c.pos)).collect();
        let mut attend = Vec::new();
        for i in 0..self.mobs.len() {
            if self.mobs[i].hp <= 0.0 || self.mobs[i].dead || self.vraie_bete(&self.mobs[i]).is_none() {
                continue;
            }
            let pres = joueurs.iter().any(|p| p.distance(self.mobs[i].pos) < PRES);
            let Some(f) = self.etat_de(i) else { continue };
            if !pres || f.depuis > maintenant {
                f.depuis = maintenant;
            }
            let du = (maintenant - f.depuis) * rythme >= 1.0 - 1e-6;
            let (age, nu) = (f.age_du_jeu(), f.laine < 0.25 * f.bete.espece().laine);
            let m = &mut self.mobs[i];
            // Le jeu suit : la taille du petit, la toison ; l'oeuf ne vient plus au hasard.
            m.age = age;
            m.egg = 1.0;
            if m.kind == mk::SHEEP {
                m.shorn = if nu { 1.0 } else { 0.0 };
            }
            if du {
                attend.push(i);
            }
        }
        let mut pres: Vec<Pre> = Vec::new();
        for i in attend.into_iter().take(PAR_TOUR) {
            let c = [self.mobs[i].pos.x.floor() as i32, self.mobs[i].pos.z.floor() as i32];
            let k = pres.iter().position(|p| p.cases.contains(&c)).unwrap_or_else(|| {
                pres.push(self.pre_de(self.mobs[i].pos));
                pres.len() - 1
            });
            self.vivre_a_la_ferme(i, &pres[k], maintenant, rythme);
        }
    }

    /// Les journees que cette bete doit vivre.
    fn vivre_a_la_ferme(&mut self, i: usize, pre: &Pre, maintenant: f64, rythme: f64) {
        let (pos, id) = (self.mobs[i].pos, self.mobs[i].id);
        let case = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
        let Some(mut f) = self.mobs[i].ferme.as_deref().cloned() else { return };
        let e = f.bete.espece();
        let jours = ((maintenant - f.depuis) * rythme + 1e-6).min(RATTRAPE).floor();
        let debut = maintenant - (maintenant - f.depuis).min(RATTRAPE / rythme);
        // Sa part du pre, selon son appetit.
        let tous: f64 = self
            .mobs
            .iter()
            .filter(|m| m.hp > 0.0 && pre.cases.contains(&[m.pos.x.floor() as i32, m.pos.z.floor() as i32]))
            .filter_map(|m| m.ferme.as_deref().map(|g| g.faim()))
            .sum::<f64>()
            .max(f.faim());
        let part = f.faim() / tous;
        // Une lampe allonge les jours de la poule.
        let lampe = e.oeufs > 0.0 && self.light_levels([case[0], case[1], case[2]], false, 9).1 >= 9;
        // Le petit tete : une mere de son espece, a seize blocs, encore en lait.
        let mere = f.tete().then(|| {
            (0..self.mobs.len()).find(|j| {
                let m = &self.mobs[*j];
                m.hp > 0.0 && m.pos.distance(pos) < 16.0 && m.ferme.as_deref().is_some_and(|g| g.bete.espece == f.bete.espece && g.bete.traite.is_some_and(|t| t < 305.0))
            })
        });
        let mere = mere.flatten();
        let petits = f.bete.traite.is_some() && self.mobs.iter().any(|m| m.hp > 0.0 && m.pos.distance(pos) < 16.0 && m.ferme.as_deref().is_some_and(|g| g.bete.espece == f.bete.espece && g.tete()));
        let mut ne = false;
        for k in 0..jours as u32 {
            let (j, et0) = self.journee_le(case, (debut + k as f64 / rythme) as u64);
            // L'eau de l'annee, au regard de ce que l'air prend ce jour-la.
            let eau = (self.precip_moyenne(case) / 365.0 / (0.8 * et0).max(0.3)).clamp(0.15, 1.0);
            let pousse = bete::herbe(&j, eau) * pre.herbe / 1000.0 * BROUTE * part;
            let faim = f.faim();
            let mut parts: Vec<(Fourrage, f64)> = Vec::new();
            if let Some(q) = mere {
                parts.push((bete::LAIT, faim));
                if let Some(g) = self.mobs[q].ferme.as_deref_mut() {
                    g.lait = (g.lait - faim / bete::LAIT.ms).max(0.0);
                }
            } else {
                let broute = if e.fibres >= 0.6 { (bete::HERBE, pousse) } else { (bete::GRAIN_BLE, GLANE * pousse) };
                if broute.1 > 0.0 {
                    parts.push((broute.0, broute.1.min(faim)));
                }
                let manque = faim - parts.iter().map(|x| x.1).sum::<f64>();
                if manque > 0.02 * faim {
                    if f.tenue && f.vivres.is_none_or(|v| v.1 < manque) {
                        self.ouvrir_une_botte(i, case, &mut f);
                    }
                    if let Some((g, n)) = f.vivres {
                        let pris = n.min(manque);
                        parts.push((g, pris));
                        f.vivres = (n - pris > 1e-6).then_some((g, n - pris));
                    }
                    // Celle que personne ne tient va chercher plus loin.
                    if !f.tenue {
                        let reste = faim - parts.iter().map(|x| x.1).sum::<f64>();
                        parts.push((if e.fibres >= 0.6 { bete::HERBE } else { bete::GRAIN_BLE }, reste.max(0.0)));
                    }
                }
            }
            let offert: f64 = parts.iter().map(|x| x.1).sum();
            f.repue = (offert / faim).min(1.0);
            let ration = if offert > 0.0 { Fourrage::melange(&parts) } else { bete::HERBE };
            let maigre = f.bete.masse < 0.85 * f.bete.plus_lourde;
            let p = f.bete.vivre(&ration, offert, if lampe { 16.0 } else { j.duree }, 1.0);
            // Le pis ne contient qu'un jour et demi de lait ; deux semaines pleines et sans petit, et il tarit.
            let (pis, vaut) = (1.5 * e.lait * f.valeur(), f.valeur());
            f.lait = (f.lait + p.lait * vaut).min(pis);
            f.plein = if f.tenue && !petits && pis > 0.0 && f.lait >= 0.99 * pis { f.plein + 1.0 } else { 0.0 };
            if f.plein > 14.0 {
                (f.bete.traite, f.lait, f.plein) = (None, 0.0, 0.0);
            }
            f.laine = (f.laine + p.laine * vaut).min(1.5 * e.laine * vaut);
            f.oeufs += p.oeufs * vaut;
            f.fumier += p.fumier;
            ne |= p.a_terme;
            if !maigre && f.bete.masse < 0.85 * f.bete.plus_lourde {
                self.dire_pres(pos, "Une bête maigrit : elle n'a pas assez à manger.");
            }
            if f.bete.morte {
                self.mobs[i].hp = 0.0;
                self.dire_pres(pos, "Une bête est morte de faim.");
                break;
            }
            if ne {
                break;
            }
        }
        f.depuis = debut + jours / rythme;
        while f.oeufs >= 1.0 && self.mobs[i].hp > 0.0 {
            f.oeufs -= 1.0;
            let oeuf = mobs::climat::egg_of(self.mobs[i].pet.variant);
            self.spawn_drop(pos + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(oeuf, 1), 0.5);
        }
        if f.fumier >= 1.0 {
            f.fumier = self.fumer_autour(case, &shared::science::vivant::sol::FUMIER, f.fumier, 0.5);
        }
        let petits = if ne { f.bete.mettre_bas(self.rng.d()) } else { 0 };
        self.mobs[i].ferme = Some(Box::new(f));
        if petits > 0 {
            self.naissance(id, petits);
        }
    }

    /// Une botte de foin ou de paille posee pres d'elle : elle l'ouvre, et la partage avec les autres betes tenues qui sont la.
    fn ouvrir_une_botte(&mut self, i: usize, c: [i32; 3], f: &mut Etat) {
        let r = BOTTES;
        let voit = |p: [i32; 3]| self.world.get(p).map(|x| x.0).filter(|b| shared::suisse::foin::nourrit(*b) || [shared::apport::BOTTE_BLE, blocks::WARA].contains(b));
        let botte = (-2..=2)
            .flat_map(|dy| (-r..=r).flat_map(move |dz| (-r..=r).map(move |dx| [c[0] + dx, c[1] + dy, c[2] + dz])))
            .filter_map(|p| voit(p).map(|b| (p, b)))
            .min_by_key(|(p, b)| ((*b == blocks::WARA) as i32, (0..3).map(|k| (p[k] - c[k]).pow(2)).sum::<i32>()));
        let Some((p, b)) = botte else { return };
        let Some((g, kilos)) = fourrage(b as items::Id) else { return };
        // Le cochon et la poule laissent la paille et le foin.
        if f.bete.espece().fibres < 0.6 && g.fibre > 0.6 {
            return;
        }
        self.world.set(p, AIR, 0);
        let ici = self.mobs[i].pos;
        let autres: Vec<usize> = (0..self.mobs.len())
            .filter(|j| *j != i && self.mobs[*j].hp > 0.0 && self.mobs[*j].pos.distance(ici) < 2.0 * r as f64)
            .filter(|j| self.mobs[*j].ferme.as_deref().is_some_and(|g| g.tenue && g.bete.espece().fibres >= 0.6 && !g.tete()))
            .collect();
        let tous = f.faim() + autres.iter().filter_map(|j| self.mobs[*j].ferme.as_deref()).map(|g| g.faim()).sum::<f64>();
        for j in autres {
            if let Some(h) = self.mobs[j].ferme.as_deref_mut() {
                h.donner(g, kilos * h.faim() / tous);
            }
        }
        f.donner(g, kilos * f.faim() / tous);
    }

    /// Le fumier va aux champs laboures a huit blocs, un demi-kilo par metre carre et par fois (`au_plus`), au plus pauvre d'abord.
    /// Rend ce qui reste ; sans champ, il se perd sur le pre au bout de cent kilos.
    pub(crate) fn fumer_autour(&mut self, c: [i32; 3], quoi: &shared::science::vivant::sol::Apport, mut kilos: f64, au_plus: f64) -> f64 {
        let mut champs: Vec<([i32; 3], f64)> = Vec::new();
        for dy in -2..=1 {
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if self.world.get(p).is_some_and(|b| b.0 == FARMLAND) {
                        let s = &self.champ_mut(p).sol;
                        champs.push((p, s.offre[0] + s.frais_n));
                    }
                }
            }
        }
        champs.sort_by(|a, b| a.1.total_cmp(&b.1));
        let dose = (kilos / champs.len().max(1) as f64).clamp(0.5, au_plus);
        for (p, riche) in champs {
            if kilos < dose || riche > 30.0 {
                break;
            }
            self.champ_mut(p).sol.apporter(quoi, dose);
            kilos -= dose;
        }
        kilos.min(100.0)
    }

    /// Les petits naissent pres de leur mere, a sa robe ; ils sont a qui la tient.
    fn naissance(&mut self, mere: u32, petits: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == mere) else { return };
        let (e, pos, robe, par, tenue) = (m.espece(), m.pos, m.pet.variant, m.love_by.clone(), m.ferme.as_deref().is_some_and(|f| f.tenue));
        let Some(k) = bete_de_ferme(e) else { return };
        let (don, pere) = m.ferme.as_deref().map_or((1.0, 1.0), |f| (f.don, f.pere));
        let depuis = self.horloge_jours();
        for _ in 0..petits {
            let id = self.next_drop;
            self.spawn_mob(e, pos, -mk::BABY_TIME, mk::max_hp(e));
            let femelle = self.rng.chance(0.5);
            if let Some(b) = self.mobs.iter_mut().find(|b| b.id == id) {
                let mut f = Etat::neuf(Bete::nee(k, femelle), depuis);
                // La moitie de chaque parent, et le hasard du tirage des genes (la moitie de la variance de la race).
                f.don = 0.5 * (don + pere) + ECART_DON * std::f64::consts::FRAC_1_SQRT_2 * normale(&mut self.rng);
                f.acquis = ECART_ACQUIS * normale(&mut self.rng);
                f.tenue = tenue;
                b.ferme = Some(Box::new(f));
                (b.pet.variant, b.pet.kept) = (robe, true);
            }
        }
        let eleveur = par.and_then(|cle| self.clients.iter_mut().find(|(_, c)| compagnons_cle(&c.account) == cle).map(|(id, c)| (*id, c)));
        if let Some((id, c)) = eleveur {
            c.kiroku.add(shared::kiroku::ANIMALS_BRED, 1);
            self.emaki_breed(id, e);
            self.cabri_ne(id, e);
        }
        self.dire_pres(pos, &dit("Une bête a mis bas : {} petits.", &[&petits.to_string()]));
    }

    /// Un mot a ceux qui sont pres.
    pub(crate) fn dire_pres(&self, pos: Vec3, texte: &str) {
        for (id, c) in &self.clients {
            if Vec3::from_array(c.pos).distance(pos) < 48.0 {
                self.tell(*id, texte, shared::proto::chat::INFO);
            }
        }
    }

    /// La main vide : on regarde la bete de pres. Vrai si c'en est une.
    pub(crate) fn regarder_la_bete(&mut self, id: u32, mob_id: u32) -> bool {
        if self.clients.get(&id).is_none_or(|c| c.dead || c.inv[c.sel].is_some()) {
            return false;
        }
        let Some(i) = self.bete_sous_la_main(id, mob_id) else { return false };
        let nom = mk::label(self.mobs[i].espece());
        let Some(f) = self.etat_de(i) else { return false };
        let vivres = f.vivres.map_or(0.0, |v| v.1 / f.faim());
        let vue = shared::vivant_jeu::Vue { bete: &f.bete, lait: f.lait, laine: f.laine, repue: f.repue, vivres, vaut: f.valeur() };
        for l in shared::vivant_jeu::fiche_de_la_bete(&nom, &vue) {
            self.tell(id, &l, shared::proto::chat::INFO);
        }
        true
    }

    /// Le rang de cette bete de la ferme, si ce joueur peut la toucher.
    fn bete_sous_la_main(&self, id: u32, mob_id: u32) -> Option<usize> {
        let i = self.mobs.iter().position(|m| m.id == mob_id && m.hp > 0.0 && !m.dead)?;
        self.vraie_bete(&self.mobs[i])?;
        self.clients.get(&id).filter(|c| !c.dead && c.eye().distance(self.mobs[i].pos) <= 6.0)?;
        Some(i)
    }

    /// Le grain, le foin, la racine qu'on lui tend. Rassasiee et en age, elle est prete pour un partenaire. Vrai s'il a servi.
    pub(crate) fn nourrir_la_bete(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        let Some((g, kilos)) = fourrage(st.id) else { return false };
        let Some(i) = self.bete_sous_la_main(id, mob_id) else { return false };
        let cle = self.clients.get(&id).map(|c| compagnons_cle(&c.account));
        let Some(f) = self.etat_de(i) else { return false };
        let e = f.bete.espece();
        if f.tete() || (e.fibres < 0.6 && g.fibre > 0.6) {
            self.tell(id, "Elle n'en veut pas.", shared::proto::chat::INFO);
            return true;
        }
        // Dix jours de vivres devant elle : assez.
        let plein = f.vivres.is_some_and(|v| v.1 > 10.0 * f.faim() + kilos);
        if !plein {
            f.donner(g, kilos);
        }
        f.tenue = true;
        let pret = f.bete.age >= e.puberte && f.bete.pleine.is_none() && f.bete.reserve > 0.04 * f.bete.masse;
        let m = &mut self.mobs[i];
        m.pet.kept = true;
        let mut dite = None;
        if pret && m.love <= 0.0 && m.breed_cd <= 0.0 {
            m.love = mk::LOVE_TIME;
            m.love_by = cle;
            dite = Some("L'animal est pret a se reproduire");
        }
        if let Some(t) = dite {
            self.tell(id, t, shared::proto::chat::INFO);
        } else if plein {
            self.tell(id, "Elle a déjà dix jours de vivres devant elle.", shared::proto::chat::INFO);
        }
        if !plein {
            self.consume_held(id);
        }
        true
    }

    /// Une femelle et un male de la ferme peuvent-ils faire des petits ? (Vrai pour les betes que ces lois ne suivent pas.)
    pub(crate) fn couple_possible(&mut self, i: usize, j: usize) -> bool {
        if self.vraie_bete(&self.mobs[i]).is_none() || self.vraie_bete(&self.mobs[j]).is_none() {
            return true;
        }
        let a = self.etat_de(i).map(|f| (f.bete.femelle, f.bete.pleine.is_none()));
        let b = self.etat_de(j).map(|f| (f.bete.femelle, f.bete.pleine.is_none()));
        matches!((a, b), (Some((x, vide)), Some((y, creuse))) if x != y && if x { vide } else { creuse })
    }

    /// La saillie : la femelle est pleine, et le petit viendra a son heure. Vrai si ces lois s'en occupent.
    pub(crate) fn saillie(&mut self, i: usize, j: usize) -> bool {
        if self.vraie_bete(&self.mobs[i]).is_none() || self.vraie_bete(&self.mobs[j]).is_none() {
            return false;
        }
        let (mere, pere) = if self.etat_de(i).is_some_and(|f| f.bete.femelle) { (i, j) } else { (j, i) };
        let don = self.etat_de(pere).map_or(1.0, |f| f.don);
        let par = self.mobs[i].love_by.clone().or_else(|| self.mobs[j].love_by.clone());
        self.mobs[mere].love_by = par;
        let pos = self.mobs[mere].pos;
        if let Some(f) = self.etat_de(mere) {
            f.bete.saillir();
            f.pere = don;
            let jours = f.bete.espece().gestation;
            self.dire_pres(pos, &dit("Un petit est en route : encore {} jours.", &[&format!("{jours:.0}")]));
        }
        true
    }

    /// Le seau sous le pis : ce qu'il y a dedans passe dans le seau, qui n'est plein qu'a dix litres ; une chevre n'y suffit
    /// pas. None : ces lois ne suivent pas cette bete ; vrai : le seau est plein.
    pub(crate) fn traire(&mut self, id: u32, mob_id: u32) -> Option<bool> {
        let i = self.bete_sous_la_main(id, mob_id)?;
        let deja = self.seaux.get(&id).copied().unwrap_or(0.0);
        let f = self.etat_de(i)?;
        if f.bete.espece().lait <= 0.0 {
            return None;
        }
        if f.bete.traite.is_none() || f.bete.age < f.bete.espece().puberte {
            self.tell(id, "Pas de lait : il lui faut d'abord un petit.", shared::proto::chat::INFO);
            return Some(false);
        }
        let pris = f.lait.min(SEAU - deja);
        f.lait -= pris;
        f.tenue = true;
        f.plein = 0.0;
        self.mobs[i].pet.kept = true;
        let plein = deja + pris >= SEAU - 0.05;
        if plein {
            self.seaux.remove(&id);
        } else {
            self.seaux.insert(id, deja + pris);
            self.tell(id, &dit("Dans le seau : {} L ; il en faut {}.", &[&format!("{:.1}", deja + pris), &format!("{SEAU:.0}")]), shared::proto::chat::INFO);
        }
        Some(plein)
    }

    /// Les ciseaux : la laine qu'elle a sur le dos, un bloc par kilo. None : ces lois ne suivent pas cette bete.
    pub(crate) fn tondre(&mut self, i: usize) -> Option<u8> {
        let f = self.etat_de(i)?;
        if f.bete.espece().laine <= 0.0 {
            return None;
        }
        let kilos = f.laine.floor();
        if kilos >= 1.0 {
            f.laine -= kilos;
            f.tenue = true;
            let nu = f.laine < 0.25 * f.bete.espece().laine;
            let m = &mut self.mobs[i];
            m.pet.kept = true;
            m.shorn = if nu { 1.0 } else { 0.0 };
        }
        Some(kilos as u8)
    }
}

fn compagnons_cle(compte: &shared::account::Id) -> String {
    mobs::compagnons::owner_key(compte)
}

#[cfg(test)]
mod essai {
    use super::*;
    const FENCE: shared::blocks::B = shared::blocks::PALISADE;
    use shared::suisse::betes::{NEZ_NOIR, VACHE_BRUNE};
    use shared::usa::betes::{COCHON, POULE};
    use std::sync::mpsc;

    /// Un pre de `cote` metres de cote, clos, dans le ciel de Suisse, au quarantieme jour de l'ete ; l'eleveur au milieu.
    fn pre(cote: i32) -> (Server, Vec3, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.enter(shared::terre::SUISSE);
        srv.spawning = false;
        let r = cote / 2;
        for (x, z) in (-r - 1..=r + 1).flat_map(|a| (-r - 1..=r + 1).map(move |b| (a, b))) {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 200, z], GRASS, 0);
            let bord = x.abs() > r || z.abs() > r;
            for y in 201..=208 {
                srv.world.set([x, y, z], if bord && y == 201 { FENCE } else { AIR }, 0);
            }
        }
        srv.world.updates.clear();
        (srv.day, srv.time) = (ete(&srv), 0.3);
        let c = Vec3::new(0.5, 201.0, 0.5);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, c.to_array());
        (cl.ready, cl.dim, cl.sel, cl.account) = (true, srv.dim, 0, [1; 16]);
        srv.clients.insert(1, cl);
        (srv, c, rx)
    }

    /// Le jour du monde ou il fait le plus chaud, la premiere annee.
    fn ete(srv: &Server) -> u64 {
        (0..365).max_by(|a, b| srv.journee_le([0, 200, 0], *a).0.t.total_cmp(&srv.journee_le([0, 200, 0], *b).0.t)).unwrap()
    }

    fn nait(srv: &mut Server, e: mk::Espece, pos: Vec3, femelle: bool) -> usize {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        let i = srv.mobs.len() - 1;
        let k = srv.vraie_bete(&srv.mobs[i]).unwrap();
        let mut f = Etat::neuf(Bete::agee(k, femelle, 2.0 * ESPECES[k as usize].puberte), srv.horloge_jours());
        f.tenue = true;
        srv.mobs[i].ferme = Some(Box::new(f));
        i
    }

    fn fermes(srv: &Server) -> usize {
        srv.mobs.iter().filter(|m| m.ferme.is_some()).count()
    }

    fn etat(srv: &Server, i: usize) -> &Etat {
        srv.mobs[i].ferme.as_deref().unwrap()
    }

    /// Des jours qui passent par la vraie boucle : minuit dans `tick`, puis les secondes de l'etable.
    fn jours(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.time = 0.99999;
            srv.tick();
            srv.time = 0.3;
            // (Personne ne bouge : c'est la faim qu'on regarde.)
            srv.etable_cycle();
        }
    }

    fn tient(srv: &mut Server, id: items::Id, n: u8) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv = [None; 36];
        c.inv[0] = Some(Stack::new(id, n));
    }

    fn a(srv: &Server, id: items::Id) -> u32 {
        srv.clients[&1].inv.iter().flatten().filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }

    /// Une vache sur un grand pre d'ete mange et donne son lait ; dans un enclos de six metres elle maigrit, et une botte de foin
    /// lui rend son ventre.
    #[test]
    fn le_pre_nourrit_selon_sa_taille() {
        let (mut srv, c, _rx) = pre(46);
        let v = nait(&mut srv, VACHE_BRUNE, c + Vec3::X * 2.0, true);
        srv.mobs[v].ferme.as_deref_mut().unwrap().bete.traite = Some(40.0);
        let m0 = etat(&srv, v).bete.masse;
        jours(&mut srv, 5);
        let f = etat(&srv, v);
        println!("46 m : repue {:.2}, {:.1} L au pis, {:.0} kg (de {m0:.0})", f.repue, f.lait, f.bete.masse);
        assert!(f.repue > 0.5 && f.lait > 10.0, "deux mille metres carres d'ete");

        let (mut srv, c, _rx) = pre(6);
        let v = nait(&mut srv, VACHE_BRUNE, c + Vec3::X * 2.0, true);
        let m0 = etat(&srv, v).bete.masse;
        jours(&mut srv, 20);
        let f = etat(&srv, v);
        println!("6 m : repue {:.3}, {:.0} kg (de {m0:.0})", f.repue, f.bete.masse);
        assert!(f.repue < 0.1 && f.bete.masse < m0 - 10.0, "quarante metres carres ne nourrissent pas une vache");
        // Une botte posee pres d'elle : elle l'ouvre.
        srv.world.set([3, 201, 2], shared::apport::BOTTE_FOIN, 0);
        jours(&mut srv, 1);
        assert_eq!(srv.world.get([3, 201, 2]).unwrap().0, AIR, "la botte est ouverte");
        assert!(etat(&srv, v).repue > 0.9, "et la vache repue : {}", etat(&srv, v).repue);
        // Laissee sans rien, elle finit par en mourir : pas en une semaine, en quelques mois.
        let mut n = 0;
        while srv.mobs.iter().any(|m| m.ferme.is_some() && m.hp > 0.0) && n < 400 {
            jours(&mut srv, 1);
            n += 1;
        }
        println!("morte de faim au bout de {n} jours");
        assert!((25..200).contains(&n));
    }

    /// Une bete dont personne ne s'occupe trouve de quoi vivre ; et loin de tout joueur, une bete tenue attend.
    #[test]
    fn personne_ne_meurt_dans_le_dos_du_joueur() {
        let (mut srv, c, _rx) = pre(6);
        let v = nait(&mut srv, VACHE_BRUNE, c, true);
        srv.mobs[v].ferme.as_deref_mut().unwrap().tenue = false;
        jours(&mut srv, 120);
        assert!(srv.mobs[v].hp > 0.0 && etat(&srv, v).repue > 0.9, "elle est chez elle");
        srv.mobs[v].ferme.as_deref_mut().unwrap().tenue = true;
        let avant = etat(&srv, v).bete;
        srv.clients.get_mut(&1).unwrap().pos[0] += 500.0;
        jours(&mut srv, 60);
        assert_eq!(etat(&srv, v).bete, avant, "elle attend qu'on revienne");
    }

    /// Le seau se remplit du lait qu'il y a ; il faut plusieurs chevres pour un seau, et une vache tarie n'en donne pas.
    #[test]
    fn traire() {
        let (mut srv, c, _rx) = pre(20);
        let v = nait(&mut srv, VACHE_BRUNE, c + Vec3::X, true);
        tient(&mut srv, items::BUCKET, 1);
        let id = srv.mobs[v].id;
        assert!(srv.milk_interact(1, id) && a(&srv, items::BUCKET) == 1, "sans petit, pas de lait : le seau reste vide");
        {
            let f = srv.mobs[v].ferme.as_deref_mut().unwrap();
            (f.bete.traite, f.lait) = (Some(50.0), 25.0);
        }
        tient(&mut srv, items::BUCKET, 3);
        for reste in [15.0, 5.0] {
            assert!(srv.milk_interact(1, id));
            assert!((etat(&srv, v).lait - reste).abs() < 1e-6);
        }
        assert_eq!(a(&srv, items::BUCKET), 1, "deux seaux pleins");
        srv.milk_interact(1, id);
        assert_eq!((a(&srv, items::BUCKET), srv.seaux[&1]), (1, 5.0), "le troisieme n'est qu'a moitie");
        // Deux chevres de trois litres : le seau est plein a la seconde.
        for k in 0..2 {
            let g = nait(&mut srv, mk::YAGI, c + Vec3::Z * (1.0 + k as f64), true);
            let f = srv.mobs[g].ferme.as_deref_mut().unwrap();
            (f.bete.traite, f.lait) = (Some(50.0), 3.0);
            let id = srv.mobs[g].id;
            assert!(srv.milk_interact(1, id));
            assert_eq!(a(&srv, items::BUCKET), 1 - k, "chevre {k}");
        }
        assert!(srv.seaux.is_empty());
    }

    /// Une truie et un verrat : pleine cent quatorze jours, puis une portee, qui tete, grandit et devient adulte.
    #[test]
    fn une_portee() {
        let (mut srv, c, _rx) = pre(46);
        let (t, v) = (nait(&mut srv, COCHON, c + Vec3::X, true), nait(&mut srv, COCHON, c + Vec3::X * 1.6, false));
        let (idt, idv) = (srv.mobs[t].id, srv.mobs[v].id);
        for id in [idt, idv] {
            tient(&mut srv, shared::apport::GRAINS_ORGE, 64);
            srv.interact(1, id);
            assert!(a(&srv, shared::apport::GRAINS_ORGE) == 63, "un grain de pris");
        }
        let (i, j) = (srv.mobs.iter().position(|m| m.id == idt).unwrap(), srv.mobs.iter().position(|m| m.id == idv).unwrap());
        assert!(srv.mobs[i].love > 0.0 && srv.mobs[j].love > 0.0);
        for _ in 0..8 {
            srv.breed_cycle();
        }
        assert_eq!((fermes(&srv), etat(&srv, i).bete.pleine), (2, Some(0.0)), "pleine, et pas de petit tout de suite");
        // Deux truies ne font rien ensemble.
        let u = nait(&mut srv, COCHON, c - Vec3::X, true);
        assert!(!srv.couple_possible(i, u) && srv.couple_possible(u, j));
        srv.mobs.truncate(2);
        // De quoi manger tout ce temps.
        for k in [i, j] {
            srv.mobs[k].ferme.as_deref_mut().unwrap().donner(bete::GRAIN_ORGE, 5000.0);
        }
        jours(&mut srv, 113);
        assert_eq!(fermes(&srv), 2);
        jours(&mut srv, 2);
        let petits = fermes(&srv) - 2;
        // (Un passant du monde a pu venir : on ne compte que les betes.)
        srv.mobs.retain(|m| m.ferme.is_some());
        println!("{petits} porcelets");
        assert!((10..=13).contains(&petits) && srv.mobs[2].age < -1000.0);
        let id = srv.mobs[2].id;
        for m in &mut srv.mobs[2..] {
            m.ferme.as_deref_mut().unwrap().donner(bete::GRAIN_ORGE, 3000.0);
        }
        jours(&mut srv, 60);
        let q = srv.mobs.iter().find(|m| m.id == id).unwrap();
        println!("a soixante jours : {:.0} kg, age du jeu {:.0} s", q.ferme.as_deref().unwrap().bete.masse, q.age);
        assert!(q.age < 0.0 && q.age > -1000.0);
        jours(&mut srv, 165);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().age, 0.0, "adulte a sept mois et demi");
    }

    /// Les poules nourries pondent presque un oeuf par jour en ete ; la laine repousse en un an ; et tout se garde.
    #[test]
    fn oeufs_laine_et_sauvegarde() {
        let (mut srv, c, _rx) = pre(20);
        let p = nait(&mut srv, POULE, c + Vec3::X, true);
        srv.mobs[p].ferme.as_deref_mut().unwrap().donner(bete::GRAIN_BLE, 50.0);
        jours(&mut srv, 20);
        let oeufs = srv.drops.iter().filter(|d| [items::EGG, items::CHA_TAMAGO, items::AO_TAMAGO].contains(&d.stack.id)).map(|d| d.stack.n as u32).sum::<u32>();
        println!("{oeufs} oeufs en vingt jours d'ete");
        assert!((13..=19).contains(&oeufs));

        let m = nait(&mut srv, NEZ_NOIR, c - Vec3::X, true);
        let id = srv.mobs[m].id;
        srv.mobs[m].ferme.as_deref_mut().unwrap().donner(bete::FOIN, 2000.0);
        srv.mobs[m].ferme.as_deref_mut().unwrap().laine = 4.2;
        srv.etable_cycle();
        assert_eq!(srv.mobs[m].shorn, 0.0);
        tient(&mut srv, items::SHEARS, 1);
        srv.drops.clear();
        srv.interact(1, id);
        assert_eq!(srv.drops.iter().map(|d| d.stack.n).collect::<Vec<_>>(), [4], "quatre kilos");
        srv.interact(1, id);
        assert_eq!((srv.drops.len(), srv.mobs[m].shorn), (1, 1.0), "tondu");
        jours(&mut srv, 60);
        assert_eq!(srv.mobs[m].shorn, 1.0, "deux mois : encore ras");
        jours(&mut srv, 60);
        assert_eq!(srv.mobs[m].shorn, 0.0, "quatre mois : la toison revient");

        // D'une partie a l'autre.
        let (traits, saves) = (srv.mob_traits(), srv.mob_saves());
        let (mut autre, _, _rx) = pre(20);
        autre.world.restored = saves.into_iter().map(|s| { autre.restore_mob(s); autre.mobs.last().unwrap().id }).collect();
        autre.world.mob_traits = traits;
        autre.restore_marks();
        autre.mobs.retain(|m| m.ferme.is_some());
        srv.mobs.retain(|m| m.ferme.is_some());
        assert_eq!(autre.mobs.len(), 2);
        for (x, y) in srv.mobs.iter().zip(&autre.mobs) {
            let (x, y) = (x.ferme.as_deref().unwrap(), y.ferme.as_deref().unwrap());
            // (Au dernier chiffre pres : l'ecriture en texte arrondit.)
            for (a, b) in x.en_nombres().iter().zip(y.en_nombres()) {
                assert!((a - b).abs() <= 1e-9 * a.abs().max(1.0), "{a} et {b}");
            }
        }
    }

    /// L'eleveur choisit : en gardant a chaque generation les meilleures meres et le meilleur pere, le troupeau gagne ; en prenant au
    /// hasard, il ne bouge pas. C'est `R = h2 S`.
    #[test]
    fn la_selection() {
        let mut rng = shared::util::Rng::new(77);
        let mut va = |choisir: bool| {
            let mut l: Vec<(f64, f64)> = (0..200).map(|_| (1.0 + ECART_DON * normale(&mut rng), ECART_ACQUIS * normale(&mut rng))).collect();
            for _ in 0..5 {
                if choisir {
                    l.sort_by(|a, b| (b.0 + b.1).total_cmp(&(a.0 + a.1)));
                }
                let g: Vec<f64> = l[..40].iter().map(|x| x.0).collect();
                l = (0..200).map(|k| (0.5 * (g[k % 40] + g[(k * 7 + 3) % 40]) + ECART_DON * std::f64::consts::FRAC_1_SQRT_2 * normale(&mut rng), ECART_ACQUIS * normale(&mut rng))).collect();
            }
            l.iter().map(|x| x.0 + x.1).sum::<f64>() / 200.0
        };
        let (choisi, hasard) = (va(true), va(false));
        println!("cinq generations : {choisi:.2} en choisissant, {hasard:.2} au hasard");
        // Un cinquieme garde : intensite 1,4 ; R = 0,3 x 1,4 x 0,2 = 0,084 par generation.
        assert!((1.25..1.60).contains(&choisi) && (0.90..1.10).contains(&hasard));
    }

    /// Le fumier retourne aux champs d'a cote, et l'on voit la bete de pres.
    #[test]
    fn fumier_et_fiche() {
        let (mut srv, c, rx) = pre(20);
        srv.world.set([4, 200, 4], FARMLAND, 7);
        let avant = srv.champ_mut([4, 200, 4]).sol.clone();
        let v = nait(&mut srv, VACHE_BRUNE, c + Vec3::X, true);
        srv.mobs[v].ferme.as_deref_mut().unwrap().donner(bete::FOIN, 200.0);
        jours(&mut srv, 3);
        let s = &srv.champ_mut([4, 200, 4]).sol;
        assert!(s.frais > avant.frais && s.offre[2] > avant.offre[2], "le champ a recu du fumier");
        while rx.try_recv().is_ok() {}
        srv.clients.get_mut(&1).unwrap().inv = [None; 36];
        let id = srv.mobs[v].id;
        srv.interact(1, id);
        let dit: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect();
        println!("{}", dit.join("\n"));
        assert!(dit.len() >= 3 && dit[0].contains("femelle"));
    }
}

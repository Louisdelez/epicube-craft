//! Ce qui cuit dans un vrai four : une piece creuse de l'atelier, batie en pierre ou en brique, ou l'on fait du feu. On y pose de la viande,
//! du riz, une brique crue ; la chaleur qu'il y fait vraiment (le tirage, la cheminee, le charbon : `science::fluides`) dit si cela cuit, a
//! quelle vitesse, et si cela brule. Il n'y a plus de four qui sache d'avance ce qu'il fera.
use super::*;
use serde::{Deserialize, Serialize};
use shared::cuisson::{self, Cuisson};
use shared::usa::dits::dit;
use shared::{apport as ap, lots, sortes};
use std::collections::BTreeMap;

type P3 = [i32; 3];

/// Une chose posee dans un four : ou en est sa cuisson (de 0 a 1), et de combien elle a deja trop chauffe.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Met {
    pub st: Stack,
    pub fait: f64,
    pub trop: f64,
}
const FICHIER: &str = "cuissons.bin";
/// Tant de choses differentes a la fois, dans un meme bloc de four.
const PLACES: usize = 4;
/// Ce que tient un metre cube de creux (kg) : des briques que la flamme contourne.
const TASSEMENT: f64 = 1_500.0;
/// La part du rayonnement des braises que garde ce qui grille au-dessus : l'air frais en emporte le reste.
const GRIL: f64 = 0.045;
/// Les battements entre deux regards.
const CADENCE: u64 = 10;
/// A ce point de trop, il n'en reste que du charbon.
pub(crate) const NOIR: f64 = 0.6;

/// La chaleur que recoit ce que l'on pose dans ce creux (degres Celsius). Au-dessus d'un bac ouvert, rien ne retient l'air chaud : ce qui
/// grille ne recoit que le rayonnement des braises, a une main.
pub(crate) fn recu(v: &shared::science::fluides::Volume) -> f64 {
    let vu = v.charge.as_deref().filter(|c| v.ouverte && c.braise > 0.0).map_or(0.0, |c| (GRIL * c.t.powi(4)).sqrt().sqrt());
    v.etat.t.max(vu) - 273.15
}

impl Server {
    /// Le creux de cette piece : sa place (m3), et la chaleur qu'il y fait (degres Celsius).
    pub(crate) fn chaleur_du_four(&self, pos: P3) -> Option<(f64, f64)> {
        let t = self.tenue(pos)?;
        let l = t.m.fluides.volumes_de(t.p);
        let place = l.iter().map(|v| v.cases as f64).sum::<f64>() / 4096.0;
        let chaud = l.iter().filter(|v| v.cases > 8 && v.vif).map(recu).fold(f64::MIN, f64::max);
        (place > 0.004).then_some((place, if chaud > f64::MIN { chaud } else { 15.0 }))
    }
    /// Ce que sa sole peut encore porter (kg).
    pub(crate) fn place_au_four(&self, pos: P3) -> f64 {
        let deja: f64 = self.world.science.mets.get(&pos).map_or(0.0, |l| l.iter().map(|m| cuisson::poids(&m.st)).sum());
        self.chaleur_du_four(pos).map_or(0.0, |(place, _)| (place * TASSEMENT - deja).max(0.0))
    }
    /// La chaleur au coeur de ses braises, ou un forgeron plante son fer (degres Celsius).
    pub(crate) fn braises_du_four(&self, pos: P3) -> f64 {
        let Some(t) = self.tenue(pos) else { return 15.0 };
        let coeur = t.m.fluides.volumes_de(t.p).iter().filter_map(|v| v.charge.as_deref()).filter(|c| c.braise > 0.5).map(|c| c.t - 273.15).fold(15.0, f64::max);
        coeur.max(self.chaleur_du_four(pos).map_or(15.0, |x| x.1))
    }

    /// Pose dans le four `n` au plus de ce que tient la main ; ce qui est trop gros s'y met au kilo, en morceaux.
    pub(crate) fn enfourner(&mut self, id: u32, pos: P3, st: Stack, n: u8) -> bool {
        let Some(c) = cuisson::du(&st) else { return false };
        self.eveiller_le_four(pos);
        let Some((_, t)) = self.chaleur_du_four(pos) else { return false };
        let (reste, morceau) = match self.loger(pos, st, n.min(st.n)) {
            Ok(x) => x,
            Err(()) => {
                self.info(id, &dit("Ce four est plein.", &[]));
                return true;
            }
        };
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = reste.or(morceau);
            c.inv_dirty = true;
            if let Some(m) = morceau.filter(|_| reste.is_some()) {
                self.donner_chute(id, m);
            }
        }
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.dire_le_four(id, &st, &c, t);
        true
    }
    /// Range dans le creux du four `n` au plus de cette pile, ou le morceau qui y tient ; rend ce qui reste de la pile, et du morceau.
    fn loger(&mut self, pos: P3, st: Stack, n: u8) -> Result<(Option<Stack>, Option<Stack>), ()> {
        let (place, _) = self.chaleur_du_four(pos).ok_or(())?;
        let mets = self.world.science.mets.entry(pos).or_default();
        let libre = place * TASSEMENT - mets.iter().map(|m| cuisson::poids(&m.st)).sum::<f64>();
        let un = cuisson::poids(&Stack { n: 1, ..st }).max(0.01);
        let deja = mets.iter().position(|m| m.st.id == st.id && m.st.id != ap::CHUTE && m.st.n < 64);
        let n = ((libre / un).floor().clamp(0.0, 64.0) as u8).min(n).min(deja.map_or(64, |k| 64 - mets[k].st.n));
        let sauf = |n: u8| (st.n > n).then(|| Stack { n: st.n - n, ..st });
        let r = if n == 0 {
            // Un seul est deja trop gros : on en coupe ce qui tient.
            let quoi = sortes::chute(&st).map_or(st.id, |c| c.0);
            let coupe = |kg: f64| sortes::en_chute(quoi, kg).filter(|_| sortes::utile(quoi).is_some());
            match coupe(libre.floor()).filter(|_| libre >= 1.0 && libre < un && mets.len() < PLACES) {
                Some(st) => {
                    mets.push(Met { st, fait: 0.0, trop: 0.0 });
                    Ok((sauf(1), coupe(un - libre.floor())))
                }
                None => Err(()),
            }
        } else if let Some(k) = deja {
            let m = &mut mets[k];
            // Ce qui entre froid ramene la fournee en arriere d'autant.
            m.fait *= m.st.n as f64 / (m.st.n + n) as f64;
            m.st.n += n;
            Ok((sauf(n), None))
        } else if mets.len() < PLACES {
            mets.push(Met { st: Stack { n, ..st }, fait: 0.0, trop: 0.0 });
            Ok((sauf(n), None))
        } else {
            Err(())
        };
        if mets.is_empty() {
            self.world.science.mets.remove(&pos);
        }
        self.redire_mets(pos);
        r
    }
    /// Une tremie verse dans un four : par le haut, ce qui s'y cuit ; par le cote, de quoi le chauffer, quand le foyer se vide.
    pub(crate) fn verser_au_four(&mut self, pos: P3, st: Stack, haut: bool) -> bool {
        self.eveiller_le_four(pos);
        if haut && cuisson::du(&st).is_some() {
            let Ok((_, morceau)) = self.loger(pos, Stack { n: 1, ..st }, 1) else { return false };
            // Le morceau de trop attend a cote.
            if let Some(m) = morceau {
                self.drop_at_block([pos[0], pos[1] + 1, pos[2]], m);
            }
            return true;
        }
        // La ou l'on jetterait soi-meme son charbon.
        let foyer = self.etat_four(pos).filter(|_| shared::science::engin_de(pos).is_none()).map_or(pos, |e| self.foyer_de(&e));
        self.nourrir_le_feu(foyer, st)
    }
    /// Ce qu'une tremie, sous un four, peut en tirer : ce qui y est cuit.
    pub(crate) fn cuit_dans(&self, pos: P3) -> Option<Stack> {
        self.world.science.mets.get(&pos)?.iter().map(|m| m.st).find(|s| cuisson::du(s).is_none())
    }
    pub(crate) fn prendre_un_cuit(&mut self, pos: P3, st: Stack) {
        let Some(l) = self.world.science.mets.get_mut(&pos) else { return };
        if let Some(k) = l.iter().position(|m| items::same(&m.st, &st)) {
            l[k].st.n = l[k].st.n.saturating_sub(1);
            l.retain(|m| m.st.n > 0);
        }
        if l.is_empty() {
            self.world.science.mets.remove(&pos);
        }
        self.redire_mets(pos);
    }
    fn dire_le_four(&self, id: u32, st: &Stack, c: &Cuisson, t: f64) {
        let nom = items::name(sortes::chute(st).map_or(st.id, |c| c.0));
        let d = |x: f64| format!("{x:.0}");
        let l = if t < c.bas {
            dit("{} : il fait {} °C, il en faut {}.", &[&nom, &d(t), &d(c.bon)])
        } else if t > c.haut {
            dit("{} : il fait {} °C, ça va brûler.", &[&nom, &d(t)])
        } else {
            dit("{} : il fait {} °C, ce sera cuit dans {}.", &[&nom, &d(t), &shared::temps::dire(1.0 / c.allure(t).max(1e-9))])
        };
        self.info(id, &l);
    }
    /// Reprend dans le four ce qui est cuit ; accroupi, ou s'il n'y a rien de cuit, ce qui y est.
    pub(crate) fn defourner(&mut self, id: u32, pos: P3, tout: bool) -> bool {
        let Some(mets) = self.world.science.mets.get_mut(&pos) else { return false };
        let k = mets.iter().position(|m| cuisson::du(&m.st).is_none());
        let pris = match k {
            Some(k) => mets.remove(k),
            None if tout && !mets.is_empty() => mets.remove(0),
            None => {
                let l: Vec<String> = mets.iter().map(|m| dit("{} : cuit à {} %", &[&items::name(sortes::chute(&m.st).map_or(m.st.id, |c| c.0)), &format!("{:.0}", 100.0 * m.fait)])).collect();
                let t = self.chaleur_du_four(pos).map_or(15.0, |x| x.1);
                self.info(id, &format!("{} ({t:.0} °C)", l.join(", ")));
                return true;
            }
        };
        if mets.is_empty() {
            self.world.science.mets.remove(&pos);
        }
        // Ce qui est cuit fait l'experience du cuisinier.
        if k.is_some() {
            self.give_xp(id, (0.3 * pris.st.n as f64).ceil() as u32);
        }
        self.give(id, pris.st);
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.redire_mets(pos);
        true
    }
    /// Ce que le client dessine dans ce four.
    pub(crate) fn mets_vus(&self, pos: P3) -> Vec<(u32, u8)> {
        self.world.science.mets.get(&pos).map_or(Vec::new(), |l| l.iter().map(|m| (sortes::chute(&m.st).map_or(m.st.id, |c| c.0), m.st.n)).collect())
    }
    pub(crate) fn redire_mets(&self, pos: P3) {
        if let Some(k) = self.world.science.de.get(&pos) {
            self.dire_pieces(*k, true);
        }
    }

    /// La cuisson avance, du temps du monde.
    pub(crate) fn tick_cuissons(&mut self) {
        if self.world.science.mets.is_empty() || self.tick % CADENCE != 5 {
            return;
        }
        let dt = self.temps.pas.max(0.0) * CADENCE as f64;
        let ou: Vec<P3> = self.world.science.mets.keys().copied().collect();
        for pos in ou {
            match self.world.get(pos) {
                // Personne n'approche : le feu dort, la cuisson aussi.
                None => continue,
                Some((b, _)) if b != ap::PIECE => {
                    for m in self.world.science.mets.remove(&pos).unwrap_or_default() {
                        self.drop_at_block(pos, m.st);
                    }
                    continue;
                }
                _ => {}
            }
            let Some((_, t)) = self.chaleur_du_four(pos) else { continue };
            let Some(mets) = self.world.science.mets.get_mut(&pos) else { continue };
            let mut change = false;
            for m in mets.iter_mut() {
                // Ce qui est deja cuit ne craint plus que le trop chaud : comme ce qu'il etait.
                let c = cuisson::du(&m.st);
                let (haut, temps) = c.map_or((if items::meal(m.st.id).is_some() { 320.0 } else { 1500.0 }, 1500.0), |c| (c.haut, c.temps));
                if t > haut {
                    m.trop += dt * (t / haut - 0.5) / temps;
                }
                if let Some(c) = c {
                    m.fait += dt * c.allure(t);
                    if m.fait >= 1.0 {
                        (m.st, m.fait) = (c.cuite(&m.st), 0.0);
                        change = true;
                    }
                }
            }
            let mut cendres = 0.0;
            mets.retain(|m| {
                let noir = m.trop >= NOIR;
                if noir {
                    // Il n'en reste que le charbon : un cinquieme de son poids.
                    cendres += 0.2 * cuisson::poids(&m.st);
                }
                !noir
            });
            if mets.is_empty() {
                self.world.science.mets.remove(&pos);
            }
            if cendres > 0.0 {
                change = true;
                self.puffs("fumee", pos.map(|x| x as f64 + 0.5), [0.3, 0.4, 0.3], 0.02, 12);
                if let Some(st) = lots::objet(shared::science::substances::de("carbone") as u64 + 1, cendres) {
                    self.drop_at_block([pos[0], pos[1] + 1, pos[2]], st);
                }
            }
            if change {
                self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                self.redire_mets(pos);
            }
        }
    }

    pub(crate) fn save_cuissons(&self) {
        let Some(dir) = &self.world.dir else { return };
        let f = dir.join(FICHIER);
        if self.world.science.mets.is_empty() && !f.exists() {
            return;
        }
        if let Ok(b) = bincode::serialize(&self.world.science.mets) {
            disque::ecrire_en_gardant_plus_tard(f, b);
        }
    }
    pub(crate) fn load_cuissons(&mut self) {
        let lu: Option<BTreeMap<P3, Vec<Met>>> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(FICHIER))).and_then(|b| bincode::deserialize(&b).ok());
        self.world.science.mets.extend(lu.unwrap_or_default());
    }
    /// Un four d'avant, qui cuisait par magie : il rend ce qu'il tenait, et devient un vrai four, le meme que celui du schema.
    pub(crate) fn refaire_four(&mut self, pos: P3, b: blocks::B, m: u8) -> bool {
        let Some(plan) = Self::plan_du_four(b as items::Id).filter(|p| self.connaitre(p)) else { return false };
        if let Some(f) = self.world.furnaces.remove(&pos) {
            [f.input, f.fuel, f.output].into_iter().flatten().for_each(|s| self.drop_at_block(pos, s));
        }
        self.world.furnace_xp.remove(&pos);
        self.save_plans();
        self.dire_tous_les_plans();
        // Sa facade reste du cote ou elle etait.
        let tour = shared::ro::tour_du_four(m);
        self.world.set(pos, ap::PIECE, shared::science::meta(&plan));
        self.world.set_art(pos, shared::science::parure(shared::science::cle(&plan), tour));
        self.world.science.sales.push(pos);
        true
    }
}

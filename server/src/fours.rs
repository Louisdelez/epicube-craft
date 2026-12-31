//! Les machines qui font une chose d'une autre, en temps du monde (`shared::temps`), avec ce qui les fait vraiment aller :
//!
//! - un foyer : du charbon au kilo, une prise d'air, une chaleur qui monte et qui se perd. Trop froid, rien ne se fait ; trop chaud, cela
//!   brule (`machines::Foyer`) ;
//! - un bras ou un moteur : tant de tours de manivelle, tant de joules ;
//! - le soleil et le vent d'un sechoir ; le poids au bout du levier d'une presse a fromage.
//!
//! Une fournee se travaille ensemble, dans le temps d'un seul objet. Ce qui a besoin d'un bras ne travaille pas quand personne n'est la ;
//! tout le reste rattrape l'absence.
use super::*;
use serde::{Deserialize, Serialize};
use shared::apport as ap;
use shared::blocks::B;
use shared::lots;
use shared::postes::{self as po, Geste};
use shared::science::substances;
use shared::usa::{dits::dit, machines::{self as ma, vaut_charbon}};

type P3 = [i32; 3];
const FICHIER: &str = "machines_reglages.bin";

/// Ou en est une machine : son feu, sa manivelle, ses reglages.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Marche {
    /// Ce qu'elle chauffe (degres), si elle brule, et ce qu'elle a de charbon (kg).
    t: f64,
    feu: bool,
    kg: f64,
    /// Sa prise d'air ; rien : on n'y a pas touche.
    air: Option<f64>,
    trop: f64,
    poids: f64,
    /// Ce qu'un bras vient d'y mettre (J) ; ses tours, et sa cadence des dernieres secondes (tr/min).
    #[serde(skip)]
    bras: f64,
    #[serde(skip)]
    tours: f64,
    #[serde(skip)]
    cadence: f64,
    /// L'allure ou va son travail, au dernier battement.
    #[serde(skip)]
    allure: f64,
    /// Ce qu'un cran d'infusion ne compte pas encore (s).
    #[serde(skip)]
    cuit: f64,
}
impl Default for Marche {
    fn default() -> Self {
        Marche { t: 15.0, feu: false, kg: 0.0, air: None, trop: 0.0, poids: 0.5, bras: 0.0, tours: 0.0, cadence: 0.0, allure: 0.0, cuit: 0.0 }
    }
}
impl Marche {
    #[cfg(test)]
    pub(crate) fn chaude(t: f64) -> Marche {
        Marche { t, ..Default::default() }
    }
    /// Ce que l'on voit de son foyer.
    fn foyer(&self, fo: &ma::Foyer) -> po::Feu {
        let air = self.air.unwrap_or_else(|| fo.air_pour((fo.bon.0 + fo.bon.1) / 2.0, 15.0));
        let watts = if self.feu { fo.watts(air) / ma::RENDEMENT } else { 0.0 };
        let reste = if watts > 0.0 { self.kg * ma::CHARBON / watts } else { 0.0 };
        po::Feu { t: self.t as f32, allume: self.feu, kg: self.kg as f32, plein: fo.plein as f32, air: air as f32, watts: watts as f32, reste: reste as f32, bon: (fo.bon.0 as f32, fo.bon.1 as f32), brule: fo.brule as f32 }
    }
}
/// Ce qu'un bras peut donner, pas longtemps (W) ; ce qu'un tour rapide fait au plus.
const FORT: f64 = 220.0;
/// Une journee et sa nuit au sechoir, sous un ciel ordinaire : ce qu'il en reste de bonnes heures.
const SECHOIR_MOYEN: f64 = 0.6;

impl Server {
    /// Le vent et le soleil sur un sechoir : ce qu'il en est, et de combien il va.
    fn vent_ici(&self, p: P3) -> po::Vent {
        let (m, haut) = (self.air_ici(p), [p[0], p[1] + 1, p[2]]);
        let pluie = !matches!(self.precip_at(haut), meteo::Precip::None);
        let soleil = self.is_day();
        let (t, humide, vent) = if self.dim == shared::terre::GLOBE {
            let a = self.air_terre(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5));
            (a.temps.degres as f64, a.humide as f64 / 100.0, a.force() as f64)
        } else {
            (m.temperature - 273.15, 0.6, 3.0)
        };
        po::Vent { t: t as f32, humide: humide as f32, vent: vent as f32, soleil, pluie, allure: ma::seche(t, humide, vent, soleil, pluie) as f32 }
    }
    /// Ce que cette machine met de travail en `pas` secondes du monde, en secondes de travail ordinaire : son bras, son moteur, l'air.
    fn ouvrage_de(&mut self, p: P3, b: B, pas: f64) -> f64 {
        if ma::a_bras(b) && b != ap::PRESSE_FROMAGE {
            // A la main, on va a l'heure de sa montre ; une conche, un derrick, a celle du monde.
            let k = if ma::a_la_main(b) { 1.0 } else { self.echelle().max(1.0) };
            let moteur = (self.world.science.watts(p) * ma::MOTEUR / ma::BRAS).min(8.0) * if ma::a_la_main(b) { DT } else { pas };
            let e = self.world.science.marches.entry(p).or_default();
            // Sa cadence, sur la derniere seconde.
            e.cadence += (e.tours * 60.0 / DT - e.cadence) * (DT / 0.7);
            e.tours = 0.0;
            return std::mem::take(&mut e.bras) / ma::BRAS * k + moteur;
        }
        let allure = match b {
            ap::SECHOIR if pas > 6.0 * shared::temps::HEURE => SECHOIR_MOYEN,
            ap::SECHOIR => self.vent_ici(p).allure as f64,
            ap::PRESSE_FROMAGE => 0.25 + 1.5 * self.world.science.marches.entry(p).or_default().poids,
            _ => 1.0,
        };
        self.world.science.marches.entry(p).or_default().allure = allure;
        pas * allure
    }

    pub(crate) fn tick_furnaces(&mut self) {
        if self.world.furnaces.is_empty() {
            return;
        }
        // Un four, un gril d'avant qui brulaient encore par magie : ils deviennent de vrais fours, et rendent ce qu'ils tenaient.
        let vus: Vec<(P3, B, u8)> = self.world.furnaces.keys().filter_map(|p| self.world.get(*p).map(|(b, m)| (*p, b, m))).collect();
        let (mut lit_changes, mut rendus) = (Vec::new(), Vec::new());
        for (pos, kind, meta) in vus {
            if shared::ro::bati(kind) {
                self.refaire_four(pos, kind, meta);
                continue;
            }
            if !ap::machine_de(kind) {
                continue;
            }
            let pas = self.poste_vit(pos);
            let foyer = ma::foyer(kind);
            // Les derricks qui ont du petrole sous eux.
            let pompe = kind == ap::DERRICK && self.suintement_sous(pos);
            let mut reste = if foyer.is_some() { pas } else { self.ouvrage_de(pos, kind, pas) };
            let dehors = self.air_ici(pos).temperature - 273.15;
            let vu = self.world.vecu.postes.get(&pos).map_or(0, |x| x.1);
            let Some(f) = self.world.furnaces.get_mut(&pos) else { continue };
            let e = self.world.science.marches.entry(pos).or_default();
            // Ce que cette machine fait de ce qu'elle a, et combien elle en fait d'un coup.
            let lot_de = |f: &world::Furnace| -> Option<(items::Id, u8, f64, u8)> {
                let (r, n, temps) = if kind == ap::DERRICK { pompe.then_some((ap::PETROLE, 1, ma::POMPE_TEMPS))? } else { shared::ro::donne(kind, f.input?.id)? };
                let place = match f.output {
                    None => items::max_stack(r),
                    Some(o) if o.id == r => items::max_stack(r).saturating_sub(o.n),
                    _ => 0,
                };
                let lot = f.input.map_or(1, |s| s.n).min(shared::temps::fournee(kind)).min(place / n.max(1));
                (lot > 0).then_some((r, n, temps, lot))
            };
            // Ce qu'on y ajoute n'est pas encore fait, et refroidit ce qui chauffe : une livre d'eau par objet.
            let mis = f.input.map_or(0, |s| s.n).min(shared::temps::fournee(kind));
            if mis > vu {
                if vu > 0 {
                    f.cook *= vu as f64 / mis as f64;
                    e.trop *= vu as f64 / mis as f64;
                }
                if let Some(fo) = &foyer {
                    e.t -= ((mis - vu) as f64 * 0.5 * 3500.0 * (e.t.min(95.0) - dehors).max(0.0) / fo.masse).min(0.6 * (e.t - dehors).max(0.0));
                }
            }
            let (avant, mut fini) = (f.output.map_or(0, |o| o.n), false);
            let mut finir = |f: &mut world::Furnace, (r, n, lot): (items::Id, u8, u8), perdu: bool| {
                f.cook = 0.0;
                if let Some(inp) = f.input.filter(|_| kind != ap::DERRICK) {
                    if !perdu {
                        *self.world.furnace_xp.entry(pos).or_default() += craft::smelt_xp(inp.id) * lot as f64;
                    }
                    // Le seau de seve bout, le sirop reste, et le seau se rend.
                    let seau = ma::rendu(inp.id).map(|x| Stack::new(x, lot));
                    f.input = (inp.n > lot).then_some(Stack { n: inp.n.saturating_sub(lot), ..inp });
                    match (f.input, seau) {
                        (None, s) => f.input = s,
                        (_, Some(s)) => rendus.push((pos, s)),
                        _ => {}
                    }
                }
                if perdu {
                    // Il n'en reste que du charbon.
                    rendus.extend(lots::objet(substances::de("carbone") as u64 + 1, 0.1 * lot as f64).map(|s| (pos, s)));
                    return;
                }
                f.output = Some(match f.output {
                    Some(o) => Stack { n: o.n + n * lot, ..o },
                    None => Stack::new(r, n * lot),
                });
            };
            if let Some(fo) = &foyer {
                let long = (fo.masse / fo.pertes / 12.0).clamp(1.0, 600.0).max(pas / 4000.0);
                while reste > 1e-9 {
                    // Une tremie nourrit le foyer : un feu qui baisse en reprend un morceau.
                    if e.kg < 0.2 * fo.plein {
                        if let Some((kg, st)) = f.fuel.and_then(|s| Some((lots::brut(s.id).map(|(kg, c)| kg * vaut_charbon(&c)).filter(|k| *k > 0.0).or_else(|| (s.id == ap::LOT).then(|| lots::masse(s.art) * lots::compo(s.art).map_or(0.0, |c| vaut_charbon(&c))).filter(|k| *k > 0.0))?, s))) {
                            e.kg += kg;
                            // Une machine nourrie ainsi, on l'a allumee en la garnissant.
                            e.feu = true;
                            f.fuel = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                        }
                    }
                    e.feu &= e.kg > 0.0;
                    // Tant que nul n'y touche, un volet de tole qui se tord a la chaleur l'ouvre a froid et la tient a point.
                    let air = e.air.unwrap_or_else(|| if e.t < fo.bon.0 { 1.0 } else { fo.air_pour((fo.bon.0 + fo.bon.1) / 2.0, dehors) });
                    let watts = if e.feu { fo.watts(air) } else { 0.0 };
                    let travail = lot_de(f);
                    if travail.is_none() {
                        (f.cook, e.trop) = (0.0, 0.0);
                    }
                    let mut d = reste.min(long);
                    if watts > 0.0 {
                        d = d.min((e.kg * ma::CHARBON * ma::RENDEMENT / watts).max(1e-3));
                    }
                    e.allure = travail.map_or(0.0, |_| fo.allure(e.t));
                    if let Some((r, n, temps, lot)) = travail {
                        if e.allure > 0.0 {
                            d = d.min(((temps - f.cook) / e.allure).max(1e-3));
                            f.cook += d * e.allure;
                        }
                        e.trop += fo.exces(e.t) * d / temps;
                        let perdu = e.trop >= 1.0;
                        if perdu || f.cook >= temps - 1e-6 {
                            finir(f, (r, n, lot), perdu);
                            (e.trop, fini) = (0.0, true);
                        }
                    }
                    e.kg = (e.kg - watts * d / (ma::CHARBON * ma::RENDEMENT)).max(0.0);
                    e.t = fo.apres(e.t, watts, dehors, d);
                    // Tant qu'il reste de l'eau, la seve bout et ne chauffe plus.
                    if kind == ap::EVAPORATEUR && travail.is_some() {
                        e.t = e.t.min(104.0);
                    }
                    reste -= d;
                    // Un foyer mort et froid : rien n'arrivera plus.
                    if !e.feu && (e.t - dehors).abs() < 0.05 {
                        e.t = dehors;
                        break;
                    }
                }
            } else {
                let actif = reste > 0.0;
                for _ in 0..10_000 {
                    let Some((r, n, temps, lot)) = lot_de(f) else {
                        (f.cook, e.trop) = (0.0, 0.0);
                        break;
                    };
                    if reste <= 1e-9 {
                        break;
                    }
                    let d = reste.min((temps - f.cook).max(0.0));
                    f.cook += d;
                    reste -= d;
                    // Un fromage serre trop fort trop tot garde son petit-lait : il se fend.
                    if kind == ap::PRESSE_FROMAGE && e.poids > 0.7 && f.cook < 0.3 * temps {
                        e.trop += 5.0 * (e.poids - 0.7) / 0.3 * d / temps;
                    }
                    if f.cook < temps - 1e-6 {
                        continue;
                    }
                    finir(f, (r, n, lot), e.trop >= 1.0);
                    (e.trop, fini) = (0.0, true);
                }
                e.feu = actif && lot_de(f).is_some();
            }
            let lit = e.feu;
            (f.burn, f.burn_max) = (lit as u8 as f64, 1.0);
            let mis = f.input.map_or(0, |s| s.n).min(shared::temps::fournee(kind));
            if let Some(x) = self.world.vecu.postes.get_mut(&pos) {
                x.1 = mis;
            }
            lit_changes.push((pos, lit));
            if fini || f.output.map_or(0, |o| o.n) != avant {
                self.cont_dirty.insert(pos);
            }
        }
        for (pos, s) in rendus {
            self.drop_at_block([pos[0], pos[1] + 1, pos[2]], s);
        }
        for (pos, lit) in lit_changes {
            if let Some((b, m)) = self.world.get(pos).filter(|(b, m)| shared::ro::is_oven(*b) && (m & shared::ro::LIT != 0) != lit) {
                self.world.set(pos, b, (m & !shared::ro::LIT) | if lit { shared::ro::LIT } else { 0 });
                self.cont_dirty.insert(pos);
            }
        }
        if self.world.science.marches.len() > self.world.furnaces.len() + 64 {
            let f = &self.world.furnaces;
            let a = &self.world.brewers;
            self.world.science.marches.retain(|p, _| f.contains_key(p) || a.contains_key(p));
        }
    }

    // ---------------------------------------------------------------- devant la machine

    // ---------------------------------------------------------------- l'alambic

    /// Les alambics de ce monde : un petit feu de charbon sous une cucurbite, ce que l'on y a mis qui infuse, et trois fioles au bout
    /// du serpentin. Trop froid, rien ne passe ; trop chaud, l'infusion brule et ne vaut plus rien.
    pub(crate) fn tick_brewers(&mut self) {
        use shared::potion as pot;
        let ici: Vec<P3> = self.world.brewers.keys().copied().collect();
        let Some(fo) = ma::foyer(blocks::YAKUEN) else { return };
        for p in ici {
            // (Celui qui dort dans un chunk pas charge attend.)
            let Some((b, _)) = self.world.get(p) else { continue };
            if b != blocks::YAKUEN {
                self.world.brewers.remove(&p);
                self.world.science.marches.remove(&p);
                continue;
            }
            let (pas, dehors) = (self.poste_vit(p), self.air_ici(p).temperature - 273.15);
            let slots = self.world.chests.entry(p).or_insert_with(|| vec![None; 5]);
            slots.resize(5, None);
            let Some(b) = self.world.brewers.get_mut(&p) else { continue };
            let e = self.world.science.marches.entry(p).or_default();
            // La braise magique d'avant devient du charbon ; ce qu'une tremie apporte tombe dans le foyer.
            if b.0 > 0 {
                (e.kg, e.feu) = ((e.kg + 0.03 * std::mem::take(&mut b.0) as f64).min(fo.plein), true);
            }
            if let Some(f) = slots[4].filter(|_| e.kg < 0.3 * fo.plein) {
                let kg = if f.id == pot::ing::FUEL { 0.3 } else { lots::brut(f.id).map_or(0.0, |(kg, c)| kg * vaut_charbon(&c)) };
                if kg > 0.0 {
                    (e.kg, e.feu) = (e.kg + kg, true);
                    slots[4] = (f.n > 1).then_some(Stack { n: f.n - 1, ..f });
                }
            }
            let donne = |slots: &[Slot], k: usize| slots[k].and_then(|st| pot::brew(slots[3]?.id, st.id, pot::of(&st)?));
            let (mut reste, mut fini) = (pas, false);
            let long = (fo.masse / fo.pertes / 12.0).clamp(1.0, 600.0).max(pas / 4000.0);
            // (`b.1` compte a rebours : quatre cents crans par infusion.)
            let mut fait = if b.1 > 0 { shared::temps::INFUSION * (1.0 - b.1 as f64 / pot::BREW_TICKS as f64) + e.cuit } else { 0.0 };
            while reste > 1e-9 {
                e.feu &= e.kg > 0.0;
                let air = e.air.unwrap_or_else(|| if e.t < fo.bon.0 { 1.0 } else { fo.air_pour((fo.bon.0 + fo.bon.1) / 2.0, dehors) });
                let watts = if e.feu { fo.watts(air) } else { 0.0 };
                let infuse = (0..3).any(|k| donne(slots, k).is_some());
                if !infuse {
                    (fait, e.trop) = (0.0, 0.0);
                }
                let mut d = reste.min(long);
                if watts > 0.0 {
                    d = d.min((e.kg * ma::CHARBON * ma::RENDEMENT / watts).max(1e-3));
                }
                e.allure = if infuse { fo.allure(e.t) } else { 0.0 };
                if e.allure > 0.0 {
                    d = d.min(((shared::temps::INFUSION - fait) / e.allure).max(1e-3));
                    fait += d * e.allure;
                }
                if infuse {
                    e.trop += fo.exces(e.t) * d / shared::temps::INFUSION;
                    let perdu = e.trop >= 1.0;
                    if perdu || fait >= shared::temps::INFUSION - 1e-6 {
                        for k in 0..3 {
                            if let Some((item, potion)) = donne(slots, k) {
                                slots[k] = Some(if perdu { pot::stack(items::POTION, pot::MUNDANE) } else { pot::stack(item, potion) });
                            }
                        }
                        slots[3] = slots[3].filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
                        (fait, e.trop, fini) = (0.0, 0.0, !perdu);
                    }
                }
                e.kg = (e.kg - watts * d / (ma::CHARBON * ma::RENDEMENT)).max(0.0);
                e.t = fo.apres(e.t, watts, dehors, d);
                reste -= d;
                if !e.feu && (e.t - dehors).abs() < 0.05 {
                    e.t = dehors;
                    break;
                }
            }
            let cran = shared::temps::INFUSION / pot::BREW_TICKS as f64;
            b.1 = if fait > 0.0 { pot::BREW_TICKS - ((fait / cran) as u32).min(pot::BREW_TICKS - 1) } else { 0 };
            e.cuit = if fait > 0.0 { fait - (pot::BREW_TICKS - b.1) as f64 * cran } else { 0.0 };
            if fini {
                self.sound(p, shared::proto::sound::ENCHANT, 1);
                // L'emaki de ceux qui se tiennent devant : une potion preparee (brewed_potion).
                let la: Vec<u32> = self.devant.iter().filter(|(_, o)| o.pos == p).map(|(id, _)| *id).collect();
                for id in la {
                    self.emaki_event(id, shared::emaki::ev::BREW);
                }
            }
        }
    }
    fn etat_de_l_alambic(&self, pos: P3) -> po::Machine {
        use shared::potion as pot;
        let e = self.world.science.marches.get(&pos).cloned().unwrap_or_default();
        let c = |k: usize| self.world.chests.get(&pos).and_then(|v| v.get(k).copied().flatten());
        let temps = self.world.brewers.get(&pos).map_or(0, |b| b.1);
        let fera = (0..3).find_map(|k| c(k).and_then(|st| pot::brew(c(3)?.id, st.id, pot::of(&st)?)));
        let fait = if temps > 0 { 1.0 - temps as f64 / pot::BREW_TICKS as f64 } else { 0.0 };
        po::Machine {
            pos, bloc: blocks::YAKUEN, vite: self.echelle() as f32, dehors: (self.air_ici(pos).temperature - 273.15) as f32,
            dedans: c(3), fioles: [c(0), c(1), c(2)], fera: fera.map(|f| (f.0, 1)), lot: 1, fait: fait as f32,
            trop: e.trop.min(1.0) as f32, feu: ma::foyer(blocks::YAKUEN).map(|fo| e.foyer(&fo)),
            reste: fera.filter(|_| e.allure > 1e-3).map(|_| (shared::temps::INFUSION * (1.0 - fait) / e.allure) as f32),
            ..Default::default()
        }
    }
    fn geste_a_l_alambic(&mut self, id: u32, pos: P3, g: Geste) {
        use shared::potion as pot;
        let creatif = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        let cases = self.world.chests.entry(pos).or_insert_with(|| vec![None; 5]);
        cases.resize(5, None);
        self.world.brewers.entry(pos).or_insert((0, 0));
        match g {
            Geste::Mettre { case, part, .. } => {
                self.main_a(id, case, |srv, st| {
                    let Some(v) = srv.world.chests.get_mut(&pos) else { return };
                    let (mut n, mut rendu) = (0u8, None);
                    if pot::of(&st).is_some() && pot::is_bottle(st.id) {
                        // Une fiole par bec.
                        for x in v[..3].iter_mut().filter(|x| x.is_none()).take(part.objets() as usize) {
                            if n < st.n {
                                (*x, n) = (Some(Stack { n: 1, ..st }), n + 1);
                            }
                        }
                    } else if pot::is_ingredient(st.id) {
                        rendu = v[3].take_if(|s| !items::same(s, &st));
                        let deja = v[3].map_or(0, |s| s.n);
                        n = st.n.min(part.objets()).min(items::max_stack(st.id).saturating_sub(deja));
                        v[3] = Some(Stack { n: deja + n, ..st }).filter(|s| s.n > 0);
                    } else {
                        return srv.info(id, &dit("{} : l'alambic n'en tire rien.", &[&items::name(po::montre(&st))]));
                    }
                    if let Some(c) = srv.clients.get_mut(&id).filter(|_| n > 0 && !creatif) {
                        let k = c.sel;
                        c.inv[k] = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                        c.inv_dirty = true;
                    }
                    if n > 0 {
                        srv.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                    }
                    if let Some(a) = rendu {
                        srv.give(id, a);
                    }
                });
            }
            Geste::Prendre { ou, part } => {
                let k = if ou >= po::FIOLE { (ou - po::FIOLE) as usize } else { 3 };
                let Some(case) = self.world.chests.get_mut(&pos).and_then(|v| v.get_mut(k)).filter(|_| k < 4) else { return };
                let Some(st) = *case else { return };
                let n = st.n.min(part.objets());
                *case = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                self.give(id, Stack { n, ..st });
            }
            _ => {}
        }
    }

    /// Ce que l'on voit d'une machine.
    pub(crate) fn etat_de_la_machine(&self, pos: P3) -> Option<po::Machine> {
        let (b, _) = self.world.get(pos).filter(|x| ap::machine_de(x.0) || x.0 == blocks::YAKUEN)?;
        if b == blocks::YAKUEN {
            return Some(self.etat_de_l_alambic(pos));
        }
        let f = self.world.furnaces.get(&pos).cloned().unwrap_or_default();
        let e = self.world.science.marches.get(&pos).cloned().unwrap_or_default();
        let vite = self.echelle();
        let dehors = self.air_ici(pos).temperature - 273.15;
        let recette = if b == ap::DERRICK { self.suintement_sous(pos).then_some((ap::PETROLE, 1, ma::POMPE_TEMPS)) } else { f.input.and_then(|s| shared::ro::donne(b, s.id)) };
        let lot = f.input.map_or(1, |s| s.n).min(shared::temps::fournee(b));
        let mut m = po::Machine { pos, bloc: b, vite: vite as f32, dehors: dehors as f32, dedans: f.input, sorti: f.output, fera: recette.map(|r| (r.0, r.1)), lot, trop: e.trop.min(1.0) as f32, ..Default::default() };
        let temps = recette.map_or(1.0, |r| r.2);
        if recette.is_some() {
            m.fait = (f.cook / temps).clamp(0.0, 1.0) as f32;
        }
        if let Some(fo) = ma::foyer(b) {
            m.feu = Some(e.foyer(&fo));
        }
        let mut allure = e.allure;
        if ma::a_bras(b) && b != ap::PRESSE_FROMAGE {
            let (moteur, tour) = (self.world.science.watts(pos) * ma::MOTEUR, ma::tour(b));
            let bras = e.cadence / 60.0 * tour;
            allure = (moteur.min(8.0 * ma::BRAS) + bras) / ma::BRAS / if ma::a_la_main(b) { vite } else { 1.0 };
            m.bras = Some(po::Bras { tours: (e.cadence + if tour > 0.0 { moteur / tour * 60.0 } else { 0.0 }) as f32, watts: bras as f32, moteur: moteur as f32, faut: (temps * ma::BRAS / tour / if ma::a_la_main(b) { 1.0 } else { vite.max(1.0) }) as f32 });
        }
        if b == ap::SECHOIR {
            m.vent = Some(self.vent_ici(pos));
        }
        if b == ap::PRESSE_FROMAGE {
            m.poids = Some(e.poids as f32);
        }
        m.reste = recette.filter(|_| allure > 1e-3).map(|_| ((temps - f.cook) / allure).max(0.0) as f32);
        Some(m)
    }
    pub(crate) fn geste_a_la_machine(&mut self, id: u32, pos: P3, g: Geste) {
        let Some(b) = self.world.get(pos).map(|x| x.0).filter(|b| ap::machine_de(*b) || *b == blocks::YAKUEN) else { return };
        if b == blocks::YAKUEN && matches!(g, Geste::Mettre { ou, .. } | Geste::Prendre { ou, .. } if ou != po::FOYER) {
            return self.geste_a_l_alambic(id, pos, g);
        }
        let (foyer, creatif) = (ma::foyer(b), self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE));
        match g {
            Geste::Mettre { case, part, ou: po::FOYER } if foyer.is_some() => {
                let plein = foyer.map_or(0.0, |f| f.plein);
                self.main_a(id, case, |srv, st| {
                    let Some((kg, compo)) = lots::se_jette(&st, false).filter(|x| vaut_charbon(&x.1) > 0.2) else {
                        return srv.info(id, &dit("{} : cela ne brûle pas, et ne fond pas.", &[&items::name(po::montre(&st))]));
                    };
                    let vaut = vaut_charbon(&compo);
                    let e = srv.world.science.marches.entry(pos).or_default();
                    let veut = kg.min(part.kilos()).min(((plein - e.kg) / vaut).max(0.0));
                    if veut < lots::GRAIN {
                        return srv.info(id, &dit("Le foyer est plein.", &[]));
                    }
                    e.kg += veut * vaut;
                    srv.oter_de_la_main(id, st, kg, veut, &compo);
                    srv.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                });
            }
            Geste::Mettre { case, part, .. } => {
                self.main_a(id, case, |srv, st| {
                    if shared::ro::donne(b, st.id).is_none() {
                        return srv.info(id, &dit("{} : cette machine n'en fait rien.", &[&items::name(po::montre(&st))]));
                    }
                    let f = srv.world.furnaces.entry(pos).or_default();
                    // Ce qu'elle tenait d'autre revient au sac.
                    let autre = f.input.filter(|s| !items::same(s, &st));
                    if autre.is_some() {
                        (f.input, f.cook) = (None, 0.0);
                    }
                    let deja = f.input.map_or(0, |s| s.n);
                    let n = st.n.min(part.objets()).min(items::max_stack(st.id).saturating_sub(deja));
                    if n > 0 {
                        f.input = Some(Stack { n: deja + n, ..st });
                        if let Some(c) = srv.clients.get_mut(&id).filter(|_| !creatif) {
                            let k = c.sel;
                            c.inv[k] = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                            c.inv_dirty = true;
                        }
                        srv.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                    }
                    if let Some(a) = autre {
                        srv.give(id, a);
                    }
                    srv.cont_dirty.insert(pos);
                });
            }
            Geste::Prendre { ou, part } if ou != po::FOYER => {
                let Some(f) = self.world.furnaces.get_mut(&pos) else { return };
                let case = if ou == po::SORTI { &mut f.output } else { &mut f.input };
                let Some(st) = *case else { return };
                let n = st.n.min(part.objets());
                *case = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                if ou == po::SORTI {
                    self.pop_furnace_xp(id, pos);
                }
                self.give(id, Stack { n, ..st });
                self.cont_dirty.insert(pos);
            }
            Geste::Prendre { part, .. } => {
                // Le charbon qui n'a pas brule se reprend a la pelle.
                let Some(e) = self.world.science.marches.get_mut(&pos) else { return };
                let kg = e.kg.min(part.kilos());
                if let Some(st) = lots::objet(substances::de("carbone") as u64 + 1, kg) {
                    e.kg -= kg;
                    self.donner_lot(id, st);
                } else {
                    self.info(id, &dit("Il n'y a rien à sortir du foyer.", &[]));
                }
            }
            Geste::Regler { quoi, v } if v.is_finite() => {
                let e = self.world.science.marches.entry(pos).or_default();
                let v = v.clamp(0.0, 1.0) as f64;
                if quoi == po::POIDS { e.poids = v } else { e.air = Some(v) }
            }
            Geste::Agir { quoi: po::ALLUMER, .. } if foyer.is_some() => {
                let Some(flamme) = self.une_flamme(id) else {
                    return self.info(id, &dit("Il faut une flamme : un briquet, un silex ou une torche.", &[]));
                };
                let e = self.world.science.marches.entry(pos).or_default();
                if e.kg <= 0.0 {
                    return self.info(id, &dit("Rien n'y brûle : mets du charbon ou du bois dans son foyer.", &[]));
                }
                e.feu = true;
                if let Some(k) = flamme {
                    self.main_a(id, k, |srv, st| if st.id == items::LIGHTER { srv.wear_held(id) });
                }
                if b != blocks::YAKUEN {
                    self.world.furnaces.entry(pos).or_default();
                }
                self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
            }
            Geste::Agir { quoi: po::TOURNER, force, .. } if force.is_finite() && ma::a_bras(b) => {
                let tour = ma::tour(b);
                let e = self.world.science.marches.entry(pos).or_default();
                // Un bras ne donne pas plus : au-dela, la manivelle tourne a vide.
                let j = (force.clamp(0.0, 2.0) as f64 * tour).min((FORT * 0.35 - e.bras).max(0.0));
                e.bras += j;
                e.tours += j / tour;
                self.world.furnaces.entry(pos).or_default();
                if let Some(c) = self.clients.get_mut(&id) {
                    // Un muscle rend le quart de ce qu'il mange.
                    c.exhaustion += j / 26_000.0;
                }
            }
            _ => {}
        }
    }
    /// Ote de la main ce qui vient d'en partir (kg), et lui laisse le reste, au grain pres.
    fn oter_de_la_main(&mut self, id: u32, st: Stack, kg: f64, pris: f64, compo: &shared::lots::Compo) {
        let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) else { return };
        let cle = if st.id == ap::LOT { lots::cle_de(st.art) } else { lots::apprendre(compo.clone()) };
        let garde = lots::objet(cle, kg - pris);
        c.inv_dirty = true;
        if st.n > 1 {
            c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            if let Some(g) = garde {
                self.donner_lot(id, g);
            }
        } else {
            c.inv[c.sel] = garde;
        }
    }

    pub(crate) fn save_marches(&self) {
        let Some(dir) = &self.world.dir else { return };
        let f = dir.join(FICHIER);
        if self.world.science.marches.is_empty() && !f.exists() {
            return;
        }
        if let Ok(b) = bincode::serialize(&self.world.science.marches) {
            crate::disque::ecrire_en_gardant_plus_tard(f, b);
        }
    }
    pub(crate) fn load_marches(&mut self) {
        let lu: Option<std::collections::BTreeMap<P3, Marche>> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(FICHIER))).and_then(|b| bincode::deserialize(&b).ok());
        self.world.science.marches.extend(lu.unwrap_or_default());
    }
}

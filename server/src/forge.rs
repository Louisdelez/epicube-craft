//! L'enclume, la meule et le bac de trempe (`shared::forge`) : la piece reste dans le sac de qui la travaille, ce qu'on lui fait se fait
//! la. Elle chauffe dans le feu d'a cote, refroidit a l'air, prend les coups ou ils tombent ; le metal qu'on lui rend vient d'un vrai
//! morceau, au gramme pres.
use super::*;
use shared::blocks::B;
use shared::forge as fo;
use shared::postes::{self as po, Geste};
use shared::usa::dits::dit;
use shared::{apport as ap, ench, lots};

type P3 = [i32; 3];

/// Ce que l'on fait a une forge, le temps que l'on y est.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tache {
    piece: Option<(u8, items::Id, u64)>,
    apport: Option<u8>,
    motif: Option<u8>,
    t: f64,
    place: u8,
    coups: u32,
    vaut: f64,
    grave: f64,
    /// Du metal deja pris a l'apport et pas encore soude (kg, sa substance), ou des gestes deja payes d'une autre matiere.
    pret: f64,
    metal: usize,
    /// Ce que la trempe lui a fait, avant et apres son revenu.
    brut: Option<fo::Corps>,
    corps: Option<fo::Corps>,
    fendue: bool,
    angle: f64,
    appui: f64,
    filet: bool,
    fil: f64,
    /// Sa vie quand la meule l'a prise, et si ce passage est deja compte.
    depart: u16,
    compte: bool,
    dernier: u64,
}
/// Les gestes froids qu'il faut par morceau de matiere : quatre par quart de vie.
const PAR_MORCEAU: f64 = 4.0;
/// Les coups d'une gravure.
const GRAVURE: f64 = 8.0;
/// Entre deux coups de marteau (ticks).
const REPRISE: u64 = 4;

pub(crate) fn est(b: B) -> bool {
    matches!(b, blocks::ANVIL | blocks::TOISHI | blocks::ENCHANT_TABLE)
}

impl Tache {
    pub(crate) fn neuve() -> Tache {
        Tache { t: 20.0, angle: 30.0, appui: 0.6, filet: true, ..Default::default() }
    }
}

impl Server {
    /// La piece que ce joueur travaille, si elle est toujours dans son sac.
    fn piece_de(&self, id: u32) -> Option<(u8, Stack)> {
        let (k, quoi, art) = self.devant.get(&id)?.tache.as_ref()?.piece?;
        let st = self.clients.get(&id)?.inv.get(k as usize).copied().flatten()?;
        (st.id == quoi && st.art == art).then_some((k, st))
    }
    fn apport_de(&self, id: u32) -> Option<(u8, Stack)> {
        let k = self.devant.get(&id)?.tache.as_ref()?.apport?;
        Some((k, self.clients.get(&id)?.inv.get(k as usize).copied().flatten()?))
    }
    /// Le gabarit pose sur la piece, s'il est toujours dans le sac.
    fn motif_de(&self, id: u32) -> Option<(u8, Stack)> {
        let k = self.devant.get(&id)?.tache.as_ref()?.motif?;
        Some((k, self.clients.get(&id)?.inv.get(k as usize).copied().flatten().filter(|s| shared::kajiba::accepts(0, s.id))?))
    }
    fn tache(&mut self, id: u32) -> Option<&mut Tache> {
        self.devant.get_mut(&id)?.tache.as_mut()
    }
    fn mettre_dans_la_case(&mut self, id: u32, k: u8, st: Slot) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[k as usize] = st;
            c.inv_dirty = true;
        }
    }

    pub(crate) fn etat_de_la_forge(&self, id: u32, pos: P3) -> Option<po::Forge> {
        let b = self.world.get(pos).map(|x| x.0).filter(|b| est(*b))?;
        let t = self.devant.get(&id).and_then(|o| o.tache.clone()).unwrap_or_else(Tache::neuve);
        let piece = self.piece_de(id);
        let dehors = (self.air_ici(pos).temperature - 273.15) as f32;
        let feu = if b == blocks::TOISHI { 0.0 } else { self.feu_pres(pos) as f32 };
        let manque = piece.and_then(|(_, st)| Some(fo::manque(&st, &fo::metal(&st)?))).unwrap_or(0.0) as f32;
        Some(po::Forge {
            pos, bloc: b, dehors, piece, apport: self.apport_de(id), motif: self.motif_de(id),
            // (Au degre pres : le reste ferait redire la meme chose sans cesse.)
            t: (t.t as f32).round(), place: t.place, feu: feu.round(),
            coups: t.coups, vaut: t.vaut as f32, grave: (t.grave / GRAVURE) as f32, manque, pret: t.pret as f32,
            corps: t.corps, fendue: t.fendue, angle: t.angle as f32, appui: t.appui as f32, filet: t.filet, fil: t.fil as f32,
        })
    }

    /// La piece chauffe, refroidit ou revient, a l'heure de la main : c'est elle qui la tient.
    pub(crate) fn vivre_a_la_forge(&mut self, id: u32, pos: P3, dt: f64) {
        let Some((k, st)) = self.piece_de(id) else {
            if let Some(t) = self.tache(id).filter(|t| t.piece.is_some()) {
                *t = Tache { apport: t.apport, motif: t.motif, pret: t.pret, metal: t.metal, angle: t.angle, appui: t.appui, filet: t.filet, ..Tache::neuve() };
            }
            return;
        };
        let Some(m) = fo::metal(&st) else { return };
        let (feu, dehors) = (self.feu_pres(pos), self.air_ici(pos).temperature - 273.15);
        let Some(t) = self.tache(id) else { return };
        let dans = match t.place {
            po::COEUR => Some(feu * 0.97),
            po::BORD => Some(dehors + (feu - dehors) * po::AU_BORD),
            _ => None,
        };
        t.t = fo::chauffer(t.t, dans, dehors, m.kg, dt);
        if t.t > m.fond {
            // Oubliee dans un feu trop vif : elle coule entre les braises.
            let kg = m.kg;
            *t = Tache { angle: t.angle, appui: t.appui, filet: t.filet, ..Tache::neuve() };
            self.mettre_dans_la_case(id, k, None);
            if let Some(l) = lots::objet(m.quoi as u64 + 1, 0.8 * kg) {
                self.donner_lot(id, l);
            }
            return self.info(id, &dit("Trop chaud : elle a fondu dans les braises.", &[]));
        }
        if !m.acier {
            return;
        }
        // L'acier trempe revient ; au rouge, il redevient doux.
        if t.t > fo::ROUGE.0 {
            let porte = fo::sert(st.id).is_some_and(|q| st.ench.level(q) > 0) || st.ench.level(ench::UNBREAKING) > 0;
            let etait = t.corps.is_some();
            (t.brut, t.corps, t.fendue) = (None, None, false);
            if etait || porte {
                self.mettre_dans_la_case(id, k, Some(Stack { ench: fo::qualites(st.id, st.ench, &fo::DOUX), ..st }));
            }
        } else if let (Some(b), Some(c)) = (t.brut, t.corps) {
            if t.t > (c.revenu as f64).max(120.0) + 1.0 {
                let c = fo::revenir(&c, &b, t.t);
                t.corps = Some(c);
                let e = fo::qualites(st.id, st.ench, &c);
                if e != st.ench {
                    // Dure et tenace : la voila trempee pour de bon.
                    if st.ench.is_empty() {
                        self.stat(id, shared::kiroku::ENCHANT_ITEM, 1);
                        self.emaki_event(id, shared::emaki::ev::ENCHANT);
                    }
                    self.mettre_dans_la_case(id, k, Some(Stack { ench: e, ..st }));
                }
            }
        }
    }

    pub(crate) fn geste_a_la_forge(&mut self, id: u32, pos: P3, g: Geste) {
        let Some(b) = self.world.get(pos).map(|x| x.0).filter(|b| est(*b)) else { return };
        let Some(c) = self.clients.get(&id) else { return };
        let case = |k: u8| c.inv.get(k as usize).copied().flatten();
        match g {
            Geste::Mettre { case: k, ou: po::PIECE, .. } => {
                let Some(st) = case(k) else { return };
                let (metal, va) = (fo::metal(&st), items::max_dur(st.id) > 0);
                let bon = match b {
                    blocks::TOISHI => fo::s_affute(&st),
                    blocks::ENCHANT_TABLE => metal.is_some_and(|m| m.acier) && va,
                    _ => true,
                };
                if !bon {
                    let nom = items::name(po::montre(&st));
                    return self.info(id, &if b == blocks::TOISHI { dit("{} : la meule n'y ferait rien.", &[&nom]) } else { dit("{} : seul l'acier d'un outil, d'une arme ou d'une armure se trempe.", &[&nom]) });
                }
                let depart = st.dur;
                self.rendre_le_pret(id);
                if let Some(t) = self.tache(id) {
                    let (apport, motif) = (t.apport.filter(|a| *a != k), t.motif.filter(|a| *a != k));
                    *t = Tache { piece: Some((k, st.id, st.art)), apport, motif, depart, angle: t.angle, appui: t.appui, filet: t.filet, ..Tache::neuve() };
                }
            }
            Geste::Mettre { case: k, ou: po::APPORT, .. } if case(k).is_some() && b == blocks::ANVIL => {
                if self.piece_de(id).is_some_and(|p| p.0 == k) {
                    return;
                }
                self.rendre_le_pret(id);
                if let Some(t) = self.tache(id) {
                    (t.apport, t.grave) = (Some(k), 0.0);
                }
            }
            Geste::Mettre { case: k, ou: po::MOTIF, .. } if case(k).is_some_and(|s| shared::kajiba::accepts(0, s.id)) && b == blocks::ANVIL => {
                if let Some(t) = self.tache(id) {
                    (t.motif, t.grave) = (Some(k), 0.0);
                }
            }
            Geste::Prendre { ou: po::MOTIF, .. } => {
                if let Some(t) = self.tache(id) {
                    (t.motif, t.grave) = (None, 0.0);
                }
            }
            Geste::Prendre { ou, .. } => {
                self.rendre_le_pret(id);
                if let Some(t) = self.tache(id) {
                    if ou == po::APPORT { t.apport = None } else { *t = Tache { apport: t.apport, motif: t.motif, angle: t.angle, appui: t.appui, filet: t.filet, ..Tache::neuve() } }
                }
            }
            Geste::Regler { quoi, v } if v.is_finite() => {
                let v = v.clamp(0.0, 1.0) as f64;
                let feu = if b == blocks::TOISHI { 0.0 } else { self.feu_pres(pos) };
                if quoi == po::OU && v > 0.2 && feu < 250.0 {
                    return self.info(id, &dit("Pas de feu à portée : allume un four à trois pas d'ici.", &[]));
                }
                let Some(t) = self.tache(id) else { return };
                match quoi {
                    po::OU => t.place = if v < 0.2 { po::DEHORS } else if v < 0.8 { po::BORD } else { po::COEUR },
                    po::ANGLE => t.angle = po::ANGLES.0 as f64 + (po::ANGLES.1 - po::ANGLES.0) as f64 * v,
                    po::APPUI => t.appui = v,
                    po::FILET => t.filet = v > 0.5,
                    _ => {}
                }
            }
            Geste::Agir { quoi: po::FRAPPER, force, x, .. } if force.is_finite() && x.is_finite() && b == blocks::ANVIL => self.frapper(id, pos, force as f64, x),
            Geste::Agir { quoi: po::PLONGER, x, .. } if x.is_finite() && b == blocks::ENCHANT_TABLE => self.plonger(id, pos, x.clamp(0.0, 3.0) as usize),
            Geste::Agir { quoi: po::TOURNER, force, .. } if force.is_finite() && b == blocks::TOISHI => self.meuler(id, force.clamp(0.0, 1.0) as f64),
            Geste::Agir { quoi: po::GRAVER, .. } if b == blocks::ANVIL => {
                let Some((k, st)) = self.piece_de(id) else { return };
                let Some(nom) = self.anvil_rename(id, &st) else { return };
                self.keep_anvil_name(id);
                self.mettre_dans_la_case(id, k, Some(Stack { name: nom, ..st }));
                self.sound(pos, shared::proto::sound::ANVIL, 0);
            }
            _ => {}
        }
    }

    /// Ce que l'on avait pris a l'apport et qui n'a pas servi revient au sac.
    pub(crate) fn rendre_le_pret(&mut self, id: u32) {
        let Some(t) = self.tache(id) else { return };
        let (kg, quoi) = (std::mem::take(&mut t.pret), std::mem::take(&mut t.metal));
        if let Some(l) = (quoi > 0).then(|| lots::objet(quoi as u64 + 1, kg)).flatten() {
            self.donner_lot(id, l);
        }
    }

    /// De quoi souder : un lingot, un lot, une chute, un autre outil du meme metal. Il en fait passer un morceau au pret.
    fn entamer(&mut self, id: u32, piece: &Stack, m: Option<&fo::Metal>) -> bool {
        let Some((k, st)) = self.apport_de(id) else { return false };
        let creatif = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        let un = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        let matiere = || items::repair_item(piece.id).is_some_and(|q| shared::craft::fits(q, st.id));
        let (pret, quoi) = match (m, fo::metal(&st)) {
            (Some(m), Some(a)) if a.quoi == m.quoi => (a.kg * (1.0 - fo::PERTE * fo::usure(&st)), a.quoi),
            // Le poste a souder fond sa propre baguette, a froid.
            _ if st.id == ap::SOUDURE && items::lame(piece.id) || matiere() => (PAR_MORCEAU, 0),
            _ => return false,
        };
        if !creatif {
            self.mettre_dans_la_case(id, k, un);
        }
        if let Some(t) = self.tache(id) {
            (t.pret, t.metal) = (t.pret + pret, quoi);
        }
        true
    }

    fn frapper(&mut self, id: u32, pos: P3, force: f64, x: f32) {
        let tick = self.tick;
        let Some((k, mut st)) = self.piece_de(id) else { return };
        let m = fo::metal(&st);
        let Some(t) = self.tache(id).filter(|t| t.dernier + REPRISE <= tick && t.place == po::DEHORS) else { return };
        t.dernier = tick;
        let (chaud, loin) = (t.t, (x - fo::creux(t.coups)) as f64);
        self.sound(pos, shared::proto::sound::ANVIL, 0);
        if let Some(c) = self.clients.get_mut(&id) {
            c.exhaustion += 0.01;
        }
        // Un gabarit : son motif s'incruste, dans le metal ou la pierre que l'on pose a cote.
        if let Some((g, gabarit)) = self.motif_de(id) {
            let v = fo::coup(None, 0.0, force, loin);
            let Some((a, matiere)) = self.apport_de(id).filter(|a| shared::kajiba::accepts(2, a.1.id)) else {
                return self.info(id, &dit("Pose à côté le métal ou la pierre à y incruster.", &[]));
            };
            let Some(neuve) = shared::kajiba::result(Some(gabarit), Some(st), Some(matiere)) else {
                return self.info(id, &dit("Ce motif ne s'y incruste pas.", &[]));
            };
            let Some(t) = self.tache(id) else { return };
            t.vaut = v;
            t.coups += (v > 0.3) as u32;
            t.grave += v;
            if t.grave >= GRAVURE {
                (t.grave, t.piece) = (0.0, Some((k, neuve.id, neuve.art)));
                self.mettre_dans_la_case(id, k, Some(neuve));
                for (case, s) in [(g, gabarit), (a, matiere)] {
                    self.mettre_dans_la_case(id, case, (s.n > 1).then_some(Stack { n: s.n - 1, ..s }));
                }
                self.stat(id, shared::kiroku::SMITHING, 1);
                if let Some(p) = shared::makie::pattern_of(gabarit.id) {
                    // L'emaki : une armure ornee d'un maki-e, et les huit rares.
                    self.emaki_event(id, shared::emaki::ev::ARMOR_TRIM);
                    if let Some(bit) = shared::emaki::set::RARE_TRIMS.iter().position(|r| *r == p) {
                        self.emaki_set(id, shared::emaki::set::TRIMS, bit);
                    }
                }
            }
            return;
        }
        // Un rouleau de l'Astral : son texte se grave a petits coups, a froid.
        if let Some((a, livre)) = self.apport_de(id).filter(|a| a.1.id == items::MAKIMONO && !a.1.ench.is_empty()) {
            let v = fo::coup(None, 0.0, force, loin);
            let Some(f) = ench::anvil_named(Some(st), Some(livre), true, None).filter(|f| f.out.ench != st.ench && livre.ench.list().iter().any(|(e, _)| ench::fits(*e, st.id) || st.id == items::MAKIMONO)) else {
                return self.info(id, &dit("Ce rouleau ne dit rien de cet objet.", &[]));
            };
            let Some(t) = self.tache(id) else { return };
            t.vaut = v;
            t.coups += (v > 0.3) as u32;
            t.grave += v;
            if t.grave >= GRAVURE {
                t.grave = 0.0;
                self.mettre_dans_la_case(id, k, Some(f.out));
                self.mettre_dans_la_case(id, a, (livre.n > 1).then_some(Stack { n: livre.n - 1, ..livre }));
            }
            return;
        }
        if fo::usure(&st) <= 0.0 {
            if let Some(t) = self.tache(id) {
                t.vaut = 0.0;
            }
            return;
        }
        let max = items::max_dur(st.id) as f64;
        // Ce qui est pret, ou ce que l'apport peut donner, dit s'il se soude a chaud ou se repare a froid.
        if self.tache(id).is_some_and(|t| t.pret <= 1e-9) && !self.entamer(id, &st, m.as_ref()) {
            if let Some(t) = self.tache(id) {
                t.vaut = 0.0;
            }
            return self.info(id, &match &m {
                Some(m) => dit("Il lui faut du métal : du {}, posé à côté.", &[&shared::science::substances::SUBSTANCES[m.quoi].nom.to_lowercase()]),
                None => dit("Il lui faut de sa matière, posée à côté.", &[]),
            });
        }
        let Some(t) = self.tache(id) else { return };
        let a_chaud = m.as_ref().filter(|_| t.metal > 0);
        let v = fo::coup(a_chaud, chaud, force, loin);
        t.vaut = v;
        let gain = match a_chaud {
            Some(m) => {
                let kg = (v * fo::PERTE * m.kg / fo::COUPS).min(t.pret).min(fo::manque(&st, m));
                t.pret -= kg;
                kg / (fo::PERTE * m.kg).max(1e-9)
            }
            None => {
                let g = v.min(t.pret);
                t.pret -= g;
                g / (4.0 * PAR_MORCEAU)
            }
        };
        t.coups += (v > 0.3) as u32;
        let brule = a_chaud.is_some_and(|m| fo::brule(m, chaud));
        if brule {
            t.vaut = -1.0;
        }
        let neuf = (st.dur as f64 + (gain - if brule { 0.03 } else { 0.0 }) * max).round().clamp(1.0, max) as u16;
        // Refaite a neuf, elle repart de zero devant la meule.
        st.dur = if neuf as f64 >= 0.985 * max { max as u16 } else { neuf };
        if st.dur as f64 >= max {
            st.ench = st.ench.with_work(0);
        }
        self.mettre_dans_la_case(id, k, Some(st));
    }

    fn plonger(&mut self, id: u32, pos: P3, bain: usize) {
        let Some((k, st)) = self.piece_de(id) else { return };
        let hasard = self.rng.d();
        let Some(t) = self.tache(id) else { return };
        let (c, fend) = fo::tremper(t.t, bain);
        let etait = t.t;
        (t.place, t.t) = (po::DEHORS, if bain == 3 { etait.min(60.0) } else { 25.0 });
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_FEU_ETEINT);
        if etait <= fo::ROUGE.0 {
            // Elle n'etait pas rouge : l'eau la refroidit, et c'est tout.
            return if etait > 150.0 { self.info(id, &dit("Pas assez chaude : rien n'a durci. Il faut le rouge cerise.", &[])) };
        }
        let fendue = hasard < fend;
        if let Some(t) = self.tache(id) {
            (t.brut, t.corps, t.fendue) = (Some(c), Some(c), fendue);
        }
        let dur = if fendue { (st.dur as f64 * 0.35).max(1.0) as u16 } else { st.dur };
        self.mettre_dans_la_case(id, k, Some(Stack { dur, ench: fo::qualites(st.id, st.ench, &c), ..st }));
        if fendue {
            self.info(id, &dit("Un claquement sec : elle s'est fendue dans le bain.", &[]));
        }
    }

    fn meuler(&mut self, id: u32, tours: f64) {
        let Some((k, mut st)) = self.piece_de(id) else { return };
        let (ideal, max) = (fo::angle(st.id), items::max_dur(st.id) as f64);
        let Some(t) = self.tache(id) else { return };
        // (Ce passage-ci ne compte pas contre lui-meme.)
        let haut = (fo::plafond((st.ench.work() as u32).saturating_sub(t.compte as u32)) * max).max(0.0);
        let (d, chauffe) = fo::passer(t.angle - ideal, t.appui, t.filet);
        t.t += chauffe * tours;
        let depart = t.depart as f64;
        if depart >= haut {
            t.vaut = 0.0;
            return;
        }
        t.vaut = d / 0.022;
        t.fil = (t.fil + d * tours).min(1.0);
        let dur = (depart + (haut - depart) * t.fil) as u16;
        let bleuit = t.t > fo::BLEUIT;
        // Un passage compte des qu'il a rendu un vingtieme de sa vie.
        let compte = !t.compte && (dur as f64 - depart) > 0.05 * max || t.fil >= 1.0 && !t.compte;
        t.compte |= compte;
        if bleuit {
            t.t = 150.0;
            t.vaut = -1.0;
        }
        st.dur = st.dur.max(dur);
        if compte {
            st.ench = st.ench.with_work(st.ench.work() + 1);
        }
        if bleuit {
            if let Some(q) = fo::sert(st.id).filter(|q| st.ench.level(*q) > 0) {
                st.ench = st.ench.with(q, st.ench.level(q) - 1);
            }
            self.info(id, &dit("Elle a bleui sur la pierre : elle perd de sa trempe. De l'eau, ou moins d'appui.", &[]));
        }
        if self.clients.get(&id).is_some_and(|c| c.inv[k as usize] != Some(st)) {
            self.mettre_dans_la_case(id, k, Some(st));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::postes::Part;
    use std::sync::mpsc;

    const ICI: P3 = [9, 200, 2];

    /// Une forge : ce bloc, un feu de lave a cote (onze cents degres), et ces choses dans le sac.
    fn forge(b: B, sac: &[Stack]) -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.world.set(ICI, b, 0);
        srv.world.set([ICI[0], ICI[1], ICI[2] + 2], blocks::LAVA, 0);
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 2.5]);
        c.ready = true;
        for (k, st) in sac.iter().enumerate() {
            c.inv[k] = Some(*st);
        }
        srv.clients.insert(1, c);
        assert!(srv.ouvrir_poste(1, ICI));
        (srv, rx)
    }
    fn fais(srv: &mut Server, geste: Geste) {
        srv.on_msg(1, ClientMsg::Poste { pos: ICI, geste });
    }
    fn pose(srv: &mut Server, case: u8, ou: u16) {
        fais(srv, Geste::Mettre { case, part: Part::Tout, ou });
    }
    fn attends(srv: &mut Server, s: f64) {
        for _ in 0..(s * 4.0) as usize {
            srv.vivre_a_la_forge(1, ICI, 0.25);
            srv.tick += 5;
        }
    }
    fn vu(srv: &Server) -> po::Forge {
        srv.etat_de_la_forge(1, ICI).unwrap()
    }
    fn tient(srv: &Server) -> Stack {
        srv.clients[&1].inv[0].unwrap()
    }
    fn frappe(srv: &mut Server, x: f32) {
        srv.tick += 5;
        fais(srv, Geste::Agir { quoi: po::FRAPPER, force: 1.0, x, y: 0.5 });
    }

    /// Une epee usee : rougie au feu, elle reprend du fer sous le marteau. Froide, a cote, ou sans fer, rien ne bouge.
    #[test]
    fn l_enclume_rend_son_fer_a_l_outil() {
        let epee = items::tool_id(items::SWORD, 2);
        let max = items::max_dur(epee);
        let (mut srv, _rx) = forge(blocks::ANVIL, &[Stack { dur: max / 4, ench: ench::Ench::NONE.with_work(4), ..Stack::new(epee, 1) }, Stack::new(items::IRON_INGOT, 3)]);
        pose(&mut srv, 0, po::PIECE);
        let manque = vu(&srv).manque;
        assert!(manque > 0.0);
        pose(&mut srv, 1, po::APPORT);
        // Froide, elle sonne.
        frappe(&mut srv, fo::creux(0));
        assert_eq!(tient(&srv).dur, max / 4);
        // Au coeur du feu, elle rougit ; on la sort, et l'on frappe la ou il en manque.
        for _ in 0..12 {
            fais(&mut srv, Geste::Regler { quoi: po::OU, v: 1.0 });
            attends(&mut srv, 90.0);
            assert!(vu(&srv).t > 900.0, "{}", vu(&srv).t);
            fais(&mut srv, Geste::Regler { quoi: po::OU, v: 0.0 });
            for _ in 0..6 {
                let x = fo::creux(vu(&srv).coups);
                frappe(&mut srv, x);
            }
        }
        let e = tient(&srv);
        assert_eq!((e.dur, e.ench.work()), (max, 0), "a neuf, et la meule peut recommencer");
        assert!(srv.clients[&1].inv[1].is_some_and(|s| s.n == 2), "un seul lingot entame");
        // Le fer chaud qui n'a pas servi revient, au poids.
        let rendu: f64 = {
            srv.fermer_poste(1);
            srv.clients[&1].inv.iter().flatten().filter(|s| s.id == ap::LOT).map(|s| lots::masse(s.art)).sum()
        };
        let lingot = fo::metal(&Stack::new(items::IRON_INGOT, 1)).unwrap().kg;
        assert!((rendu + manque as f64 - lingot).abs() < 0.03, "{rendu} + {manque} = {lingot}");
    }

    /// L'acier trempe au rouge, puis revenu au jaune, tranche ; remis au rouge, il redevient doux.
    #[test]
    fn la_trempe_donne_le_tranchant() {
        let epee = items::tool_id(items::SWORD, 2);
        let (mut srv, _rx) = forge(blocks::ENCHANT_TABLE, &[Stack::new(epee, 1), Stack::new(items::STICK, 1)]);
        pose(&mut srv, 1, po::PIECE);
        assert!(vu(&srv).piece.is_none(), "un baton ne se trempe pas");
        pose(&mut srv, 0, po::PIECE);
        let huile = Geste::Agir { quoi: po::PLONGER, force: 1.0, x: 2.0, y: 0.0 };
        fais(&mut srv, huile);
        assert!(vu(&srv).corps.is_none(), "froide, rien ne durcit");
        let mut fendue = true;
        while fendue {
            fais(&mut srv, Geste::Regler { quoi: po::OU, v: 1.0 });
            while vu(&srv).t < 820.0 {
                attends(&mut srv, 0.25);
            }
            fais(&mut srv, huile);
            fendue = vu(&srv).fendue;
        }
        let c = vu(&srv).corps.unwrap();
        assert!(c.hrc > 58.0 && c.tenace < 0.2 && tient(&srv).ench.is_empty(), "dure et cassante : {c:?}");
        // Au-dessus des braises, elle revient doucement : on la sort au jaune.
        fais(&mut srv, Geste::Regler { quoi: po::OU, v: 0.5 });
        while vu(&srv).t < 215.0 {
            attends(&mut srv, 0.25);
        }
        fais(&mut srv, Geste::Regler { quoi: po::OU, v: 0.0 });
        let e = tient(&srv).ench;
        assert!(e.level(ench::SHARPNESS) >= 3 && e.level(ench::UNBREAKING) >= 1, "{:?}", e.list());
        fais(&mut srv, Geste::Regler { quoi: po::OU, v: 1.0 });
        attends(&mut srv, 90.0);
        assert!(tient(&srv).ench.is_empty(), "remise au rouge, elle redevient douce");
    }

    /// Un gabarit pose sur une armure : huit bons coups, a froid, et son or y est incruste.
    #[test]
    fn le_motif_s_incruste_sous_le_marteau() {
        use shared::makie as mz;
        let casque = items::armor_id(items::HEAD, 4);
        let (mut srv, _rx) = forge(blocks::ANVIL, &[Stack::new(casque, 1), Stack::new(mz::base(0), 1), Stack::new(items::GOLD_INGOT, 3)]);
        let gabarit = (1..200_000).find(|id| mz::pattern_of(*id) == Some(mz::BOLT)).unwrap();
        srv.clients.get_mut(&1).unwrap().inv[1] = Some(Stack::new(gabarit, 2));
        for (k, ou) in [(0, po::PIECE), (1, po::MOTIF), (2, po::APPORT)] {
            pose(&mut srv, k, ou);
        }
        for _ in 0..12 {
            let x = fo::creux(vu(&srv).coups);
            srv.tick += REPRISE;
            fais(&mut srv, Geste::Agir { quoi: po::FRAPPER, force: 1.0, x, y: 0.0 });
            if mz::unpack(tient(&srv).art).is_some() {
                break;
            }
        }
        assert_eq!((tient(&srv).id, mz::unpack(tient(&srv).art)), (casque, Some((mz::BOLT, 5))));
        let c = &srv.clients[&1];
        assert_eq!((c.inv[1].map(|s| s.n), c.inv[2].map(|s| s.n)), (Some(1), Some(2)));
    }

    /// La meule refait un fil a son angle, sous un filet d'eau ; a sec et appuyee, elle le brule.
    #[test]
    fn la_meule_refait_le_fil() {
        let hache = items::tool_id(items::AXE, 2);
        let max = items::max_dur(hache);
        let st = Stack { dur: max / 5, ench: ench::Ench::NONE.with(ench::SHARPNESS, 3), ..Stack::new(hache, 1) };
        let (mut srv, _rx) = forge(blocks::TOISHI, &[st]);
        pose(&mut srv, 0, po::PIECE);
        let ideal = (fo::angle(hache) as f32 - po::ANGLES.0) / (po::ANGLES.1 - po::ANGLES.0);
        let tours = |srv: &mut Server, n: usize| for _ in 0..n {
            fais(srv, Geste::Agir { quoi: po::TOURNER, force: 1.0, x: 0.0, y: 0.0 });
            attends(srv, 0.5);
        };
        // De travers, rien ne prend.
        fais(&mut srv, Geste::Regler { quoi: po::ANGLE, v: 1.0 });
        tours(&mut srv, 20);
        assert_eq!(tient(&srv).dur, max / 5);
        fais(&mut srv, Geste::Regler { quoi: po::ANGLE, v: ideal });
        tours(&mut srv, 90);
        let e = tient(&srv);
        assert!((e.dur as f64 - fo::plafond(0) * max as f64).abs() < 2.0 && e.ench.work() == 1 && e.ench.level(ench::SHARPNESS) == 3, "{e:?}");
        // A sec, a fond : elle bleuit.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(st);
        pose(&mut srv, 0, po::PIECE);
        fais(&mut srv, Geste::Regler { quoi: po::FILET, v: 0.0 });
        fais(&mut srv, Geste::Regler { quoi: po::APPUI, v: 1.0 });
        tours(&mut srv, 30);
        assert!(tient(&srv).ench.level(ench::SHARPNESS) < 3, "sa trempe s'en va");
    }
}

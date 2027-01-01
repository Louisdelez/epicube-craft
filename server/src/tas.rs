//! Les tas (docs/plan-portage.md) : ce qui est trop lourd pour un corps attend par terre, dans sa case, et ne disparait jamais. On en prend
//! ce que l'on peut porter, on le verse ailleurs, et le bloc se forme quand tout son poids y est.
use super::*;
use serde::{Deserialize, Serialize};
use shared::portage as pt;
use shared::usa::dits::dit;
use std::collections::{BTreeMap, VecDeque};

type P3 = [i32; 3];

/// De quoi est ce tas (une unite), et combien il pese.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tas {
    pub de: Stack,
    pub kg: f64,
}
/// Ceux d'une dimension.
#[derive(Default)]
pub struct LesTas {
    pub lu: bool,
    pub l: BTreeMap<P3, Tas>,
    sale: bool,
}
const FICHIER: &str = "tas.bin";
/// Les choses a leur facon dont on porte des morceaux : pour tout le monde.
const FACONS: &str = "facons.bin";
/// Le plus de tas qu'un monde garde par dimension.
const MAX: usize = 40_000;
/// Jusqu'ou l'on voit un tas (blocs).
const VUE: f64 = 72.0;
/// Ce que l'on tient pour rien (kg).
const RIEN: f64 = 5e-4;

impl Client {
    /// Ce qu'il porte : les neuf passants, le sac, la main gauche.
    pub(crate) fn corps(&self) -> Vec<Slot> {
        self.inv.iter().copied().chain([self.offhand]).collect()
    }
    pub(crate) fn vetir(&mut self, l: &[Slot]) {
        for (k, s) in l.iter().enumerate().take(pt::CASES) {
            self.inv[k] = *s;
        }
        self.offhand = l.get(pt::GAUCHE).copied().flatten();
        self.inv_dirty = true;
    }
    /// Le corps compte-t-il ? Pas en creatif, ni la ou la regle est eteinte.
    pub(crate) fn charge_reelle(&self) -> bool {
        self.mode != shared::rules::CREATIVE && !self.sac_libre
    }
    /// Met sur lui ce qu'il peut porter ; rend le reste.
    pub(crate) fn recevoir(&mut self, st: Stack) -> Option<Stack> {
        if !self.charge_reelle() {
            self.inv_dirty = true;
            return add_to(&mut self.inv, st);
        }
        let mut l = self.corps();
        let reste = pt::ranger(&mut l, self.sel, st);
        if reste != Some(st) {
            self.vetir(&l);
        }
        reste
    }
}

/// D'ou vient une matiere que l'atelier emploie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Source {
    Corps(usize),
    Tas(P3),
    Coffre(P3, usize),
    Charge(u32, usize),
}
/// Jusqu'ou l'on tend la main, a l'ouvrage (blocs).
const PORTEE: f64 = 5.0;

impl Server {
    /// La regle `vrai_sac` ; un mini-jeu, dont le monde ne se garde pas, s'en passe.
    fn sac_libre(&self) -> bool {
        !self.game.on(shared::gamerules::VRAI_SAC) || self.mods.as_ref().is_some_and(|m| m.mini_jeu())
    }
    /// La regle `vrais_gestes` ; un mini-jeu s'en passe aussi.
    pub(crate) fn vrais_gestes(&self) -> bool {
        self.game.on(shared::gamerules::VRAIS_GESTES) && self.mods.as_ref().is_none_or(|m| !m.mini_jeu())
    }
    /// Les chocs suivent-ils les poids ? Sur la Terre, oui ; dans l'Astral, les creatures de legende gardent leurs coups de legende.
    pub(crate) fn vrais_chocs(&self) -> bool {
        self.vrais_gestes() && shared::terre::globe(self.dim)
    }
    /// Ce joueur (ou chacun) sait si son sac est un vrai sac.
    pub(crate) fn regler_les_sacs(&mut self, qui: Option<u32>) {
        let libre = self.sac_libre();
        for (_, c) in self.clients.iter_mut().filter(|(id, c)| c.sac_libre != libre && qui.is_none_or(|q| q == **id)) {
            c.sac_libre = libre;
            c.send(ServerMsg::SacLibre { on: libre });
        }
        let vrais = self.vrais_gestes();
        for (_, c) in self.clients.iter_mut().filter(|(id, c)| c.vrais_gestes != vrais && qui.is_none_or(|q| q == **id)) {
            c.vrais_gestes = vrais;
            c.send(ServerMsg::VraisGestes { on: vrais });
        }
    }
    /// Tout ce que l'on peut employer en travaillant la : ce que l'on porte, puis les tas, les coffres et les charrettes alentour.
    pub(crate) fn a_portee(&self, id: u32, pos: P3) -> Vec<(Source, Stack)> {
        let Some(c) = self.clients.get(&id) else { return Vec::new() };
        let mut l: Vec<(Source, Stack)> = c.inv.iter().enumerate().filter_map(|(k, s)| Some((Source::Corps(k), (*s)?))).collect();
        let milieu = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        let pres = |p: P3| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5).distance(milieu) <= PORTEE;
        l.extend(self.world.tas.l.iter().filter(|(p, _)| pres(**p)).filter_map(|(p, t)| Some((Source::Tas(*p), pt::morceau(&t.de, t.kg)?))));
        let mut coffres: Vec<P3> = self.world.chests.keys().copied().filter(|p| pres(*p) && shared::rangement::du_bloc(self.world.bloc_de(*p), false).is_some()).collect();
        coffres.sort_unstable();
        for p in coffres {
            l.extend(self.world.chests[&p].iter().enumerate().filter_map(|(k, s)| Some((Source::Coffre(p, k), (*s)?))));
        }
        for m in self.mobs.iter().filter(|m| shared::mobs::vehicle(m.kind) && m.pos.distance(milieu) <= PORTEE) {
            l.extend(self.world.cargo.get(&m.id).into_iter().flatten().enumerate().filter_map(|(k, s)| Some((Source::Charge(m.id, k), (*s)?))));
        }
        l.retain(|x| x.1.id != items::LOCKED_SLOT);
        l
    }
    /// Ce qui reste la, une fois l'atelier servi.
    pub(crate) fn laisser_la(&mut self, id: u32, d_ou: Source, reste: Slot) {
        match d_ou {
            Source::Corps(k) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.inv[k] = reste;
                    c.inv_dirty = true;
                }
            }
            Source::Tas(p) => {
                let kg = reste.map_or(0.0, |s| pt::matiere(&s).1);
                if let Some(t) = self.world.tas.l.get(&p).copied() {
                    self.oter_du_tas(p, t.kg - kg);
                }
            }
            Source::Coffre(p, k) => {
                if let Some(s) = self.world.chests.get_mut(&p).and_then(|l| l.get_mut(k)) {
                    *s = reste;
                }
                self.cont_dirty.insert(p);
            }
            Source::Charge(m, k) => {
                if let Some(s) = self.world.cargo.get_mut(&m).and_then(|l| l.get_mut(k)) {
                    *s = reste;
                }
            }
        }
    }
    /// Paie tant de choses de ce genre : ce que l'on porte d'abord, puis les tas et les charrettes alentour (jamais les coffres des autres).
    /// Faux : il n'y a pas de quoi, et rien n'a bouge.
    pub(crate) fn payer_autour(&mut self, id: u32, pos: P3, voulu: &[(items::Id, u32)]) -> bool {
        let l: Vec<(Source, Stack)> = self.a_portee(id, pos).into_iter().filter(|x| !matches!(x.0, Source::Coffre(..))).collect();
        if voulu.iter().any(|(q, n)| pt::compte(l.iter().map(|x| &x.1), *q) < *n) {
            return false;
        }
        for (q, n) in voulu {
            let un = shared::pesee::kilos(&Stack::new(*q, 1));
            let mut reste = *n as f64;
            // Les choses entieres d'abord ; des morceaux font l'appoint.
            for entieres in [true, false] {
                for (d_ou, st) in l.iter().filter(|x| (x.1.id == *q) == entieres) {
                    if reste < 2e-4 {
                        break;
                    }
                    if entieres {
                        let x = (reste as u32).min(st.n as u32) as u8;
                        reste -= x as f64;
                        self.laisser_la(id, *d_ou, (st.n > x).then_some(Stack { n: st.n - x, ..*st }));
                    } else if pt::unites_de([st], *q) > 0.0 {
                        let (de, kg) = pt::matiere(st);
                        let x = kg.min(reste * un);
                        reste -= x / un;
                        self.laisser_la(id, *d_ou, (kg - x > RIEN).then(|| pt::morceau(&de, kg - x)).flatten());
                    }
                }
            }
        }
        true
    }
    /// Un geste qui veut la chose entiere (une malle sur un ane, un bloc au chantier), quand on n'en tient qu'un morceau : si le reste attend en
    /// tas ou dans une charrette a cote, c'est comme si on l'avait en main ; le geste fait, ses kilos s'en vont.
    pub(crate) fn avec_l_entier<R>(&mut self, id: u32, geste: impl FnOnce(&mut Self) -> R) -> R {
        let vu = self.clients.get(&id).filter(|c| c.charge_reelle()).and_then(|c| Some((c.sel, c.inv[c.sel]?, c.pos.map(|v| v.floor() as i32))));
        let Some((sel, tenu, pieds, de)) = vu.and_then(|(sel, st, p)| Some((sel, st, p, pt::divise(&st).map(|x| x.0).filter(|d| pt::lourd(d) && d.id != shared::apport::LOT)?))) else { return geste(self) };
        let l: Vec<(Source, f64)> = self.a_portee(id, pieds).into_iter().filter(|x| !matches!(x.0, Source::Coffre(..))).filter_map(|(d, s)| pt::divise(&s).filter(|x| pt::pareil(&x.0, &de)).map(|x| (d, x.1))).collect();
        let un = shared::pesee::kilos(&de);
        if l.iter().map(|x| x.1).sum::<f64>() + 0.02 < un {
            return geste(self);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[sel] = Some(de);
        }
        let r = geste(self);
        let Some(c) = self.clients.get_mut(&id) else { return r };
        let apres = c.inv[sel].replace(tenu);
        c.inv_dirty = true;
        if apres != Some(de) {
            let mut reste = un;
            for (d_ou, kg) in l {
                let x = kg.min(reste);
                reste -= x;
                if x > 0.0 {
                    self.laisser_la(id, d_ou, (kg - x > RIEN).then(|| pt::morceau(&de, kg - x)).flatten());
                }
            }
            // (Ce que le geste a mis dans la main a la place.)
            if let Some(st) = apres {
                self.give(id, st);
            }
        }
        r
    }
    /// Dit a qui travaille la ce qu'il a sous la main, en plus de son sac.
    pub(crate) fn dire_autour(&self, id: u32, pos: P3, coffres: bool) {
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Autour { list: self.a_portee(id, pos).into_iter().filter(|x| !matches!(x.0, Source::Corps(_)) && (coffres || !matches!(x.0, Source::Coffre(..)))).map(|x| x.1).take(400).collect() });
        }
    }
    pub(crate) fn load_tas(&mut self) {
        if std::mem::replace(&mut self.world.tas.lu, true) {
            return;
        }
        let lu: Option<BTreeMap<P3, Tas>> = self.world.dir.as_ref().and_then(|d| disque::lire_seulement(&d.join(FICHIER))).and_then(|b| bincode::deserialize(&b).ok());
        self.world.tas.l.extend(lu.unwrap_or_default());
    }
    pub(crate) fn save_tas(&mut self) {
        if !std::mem::take(&mut self.world.tas.sale) {
            return;
        }
        if let (Some(dir), Ok(b)) = (&self.world.dir, bincode::serialize(&self.world.tas.l)) {
            disque::ecrire_en_gardant_plus_tard(dir.join(FICHIER), b);
        }
        self.save_facons();
    }
    pub(crate) fn save_facons(&self) {
        let l = pt::facons();
        if let (Some(dir), false, Ok(b)) = (&self.save_dir, l.is_empty(), bincode::serialize(&l)) {
            disque::ecrire_en_gardant_plus_tard(dir.join(FACONS), b);
        }
    }
    pub(crate) fn load_facons(dir: &std::path::Path) {
        if let Some(l) = disque::lire_seulement(&dir.join(FACONS)).and_then(|b| bincode::deserialize::<Vec<Stack>>(&b).ok()) {
            pt::recevoir(l);
        }
    }

    /// Un tas peut-il etre dans cette case ? Rien : elle n'est pas chargee.
    fn case_libre(&self, p: P3) -> Option<bool> {
        self.world.get(p).map(|(b, m)| b != blocks::LAVA && !blocks::solid(b, m))
    }
    /// La case ou il tombe, depuis celle-ci : jusqu'a un sol, ou un autre tas.
    fn sol_du_tas(&self, mut p: P3) -> P3 {
        for _ in 0..512 {
            let q = [p[0], p[1] - 1, p[2]];
            if self.world.tas.l.contains_key(&q) || self.case_libre(q) != Some(true) {
                break;
            }
            p = q;
        }
        p
    }
    /// Met tant de kilos par terre, la ou il y a de la place : sur ses pareils d'abord, puis a cote.
    pub(crate) fn mettre_en_tas(&mut self, p: P3, de: Stack, kg: f64) {
        self.load_tas();
        let de = Stack { n: 1, ..de };
        let plein = pt::capacite(&de);
        let mut reste = kg;
        let (mut vus, mut file) = (HashSet::from([p]), VecDeque::from([p]));
        while let Some(c) = file.pop_front().filter(|_| reste > RIEN && vus.len() < 700) {
            if self.case_libre(c) != Some(false) {
                let la = self.sol_du_tas(c);
                let deja = self.world.tas.l.get(&la).copied();
                let place = match deja {
                    None if self.world.tas.l.len() < MAX => plein,
                    Some(t) if pt::pareil(&t.de, &de) => plein - t.kg,
                    _ => 0.0,
                };
                if place > RIEN {
                    let x = reste.min(place);
                    self.world.tas.l.insert(la, Tas { de: deja.map_or(de, |t| t.de), kg: deja.map_or(0.0, |t| t.kg) + x });
                    reste -= x;
                }
                file.extend([[1, 0], [-1, 0], [0, 1], [0, -1]].map(|d| [la[0] + d[0], la[1], la[2] + d[1]]).into_iter().filter(|q| vus.insert(*q)));
            }
            let haut = [c[0], c[1] + 1, c[2]];
            if vus.insert(haut) {
                file.push_back(haut);
            }
        }
        self.world.tas.sale = true;
        // (Nulle part ou le mettre : il reste au moins un objet a ramasser.)
        if let Some(st) = (reste > RIEN).then(|| pt::morceau(&de, reste)).flatten() {
            self.lacher_objet(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.4, p[2] as f64 + 0.5), Vec3::ZERO, st, 0.5);
        }
    }
    /// Ce qui tombe et qu'aucun corps ne porte fait un tas. Vrai : c'en est un.
    pub(crate) fn en_tas(&mut self, pos: Vec3, st: &Stack) -> bool {
        if !pt::lourd(st) || shared::terre::fige(self.dim) {
            return false;
        }
        let (de, kg) = pt::matiere(st);
        self.mettre_en_tas([pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32], de, kg);
        true
    }
    pub(crate) fn oter_du_tas(&mut self, p: P3, kg: f64) {
        if let Some(t) = self.world.tas.l.get_mut(&p) {
            t.kg -= kg;
            if t.kg < RIEN {
                self.world.tas.l.remove(&p);
            }
            self.world.tas.sale = true;
        }
    }

    /// Un geste sur un tas : en prendre, en verser, le dresser. `contre` : le bloc vise ; `p` : la case du tas.
    pub(crate) fn geste_tas(&mut self, id: u32, contre: P3, p: P3, geste: u8) {
        self.load_tas();
        if !self.in_reach(id, p) || self.clients.get(&id).is_none_or(|c| c.dead || c.window != Win::None) || shared::terre::fige(self.dim) {
            return;
        }
        match geste {
            pt::PRENDRE => self.prendre_au_tas(id, p),
            pt::VERSER => self.verser_au_tas(id, contre, p),
            pt::CHARGER => self.pelleter(id, p),
            pt::BASCULER => self.basculer(id, contre, p),
            pt::DRESSER => {
                let Some(t) = self.world.tas.l.get(&p).copied() else { return };
                let un = shared::pesee::kilos(&t.de);
                if t.kg + 0.02 < un {
                    return self.info(id, &dit("Il en manque {}.", &[&kg_dits(un - t.kg)]));
                }
                self.former_du_tas(id, contre, p);
            }
            _ => {}
        }
    }
    fn prendre_au_tas(&mut self, id: u32, p: P3) {
        let Some(t) = self.world.tas.l.get(&p).copied() else { return };
        let Some(c) = self.clients.get_mut(&id) else { return };
        let un = shared::pesee::kilos(&t.de);
        let pris = if !c.charge_reelle() {
            // En creatif, tout d'un coup, et d'un bloc.
            match add_to(&mut c.inv, t.de) {
                None => t.kg.min(un),
                Some(_) => 0.0,
            }
        } else if let (false, true) = (pt::lourd(&t.de), t.kg + 0.002 >= un) {
            // Une chose entiere que l'on porte d'un bloc.
            let mut l = c.corps();
            match pt::ranger(&mut l, c.sel, t.de) {
                None => {
                    c.vetir(&l);
                    un.min(t.kg)
                }
                Some(_) => 0.0,
            }
        } else {
            let mut l = c.corps();
            let x = pt::prendre(&mut l, c.sel, &t.de, t.kg);
            if x > 0.0 {
                c.vetir(&l);
            }
            x
        };
        if pris <= 0.0 {
            let texte = self.trop_charge(id);
            return self.info(id, &texte);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv_dirty = true;
            c.exhaustion += pris * 0.002;
        }
        self.oter_du_tas(p, pris);
        self.bruit_du_tas(p);
    }
    /// Pourquoi il ne prend rien de plus.
    pub(crate) fn trop_charge(&self, id: u32) -> String {
        let kg = self.clients.get(&id).map_or(0.0, |c| pt::kilos(&c.corps()));
        if kg > pt::TOTAL - 0.5 { dit("Tu portes déjà {} : c'est le plus que tu puisses.", &[&kg_dits(kg)]) } else { dit("Tu n'as plus de place : ni dans les bras, ni dans le sac.", &[]) }
    }
    fn verser_au_tas(&mut self, id: u32, contre: P3, p: P3) {
        let Some(c) = self.clients.get(&id) else { return };
        let Some((de, _)) = c.inv[c.sel].as_ref().and_then(pt::divise) else { return };
        if !shared::rules::builds(c.mode) || !self.may_build(id, p) || self.case_libre(p) != Some(true) {
            return;
        }
        if self.avec_l_entier(id, |s| s.aider_le_chantier(id, p)) {
            return;
        }
        let deja = self.world.tas.l.get(&p).copied();
        let un = if de.id == shared::apport::LOT { pt::capacite(&de) } else { shared::pesee::kilos(&de).max(pt::capacite(&de)) };
        // Une chose lourde se fait une a la fois ; du menu vrac remplit sa case.
        let place = match deja {
            None => un,
            Some(t) if pt::pareil(&t.de, &de) => un - t.kg,
            Some(_) => return self.info(id, &dit("Il y a déjà un tas d'autre chose ici.", &[])),
        };
        if place > RIEN {
            let Some(c) = self.clients.get_mut(&id) else { return };
            let mut l = c.corps();
            let x = pt::oter(&mut l, &de, place);
            if x <= 0.0 {
                return;
            }
            c.vetir(&l);
            let q = self.sol_du_tas(p);
            if q == p {
                self.world.tas.l.insert(p, Tas { de: deja.map_or(de, |t| t.de), kg: deja.map_or(0.0, |t| t.kg) + x });
                self.world.tas.sale = true;
            } else {
                self.mettre_en_tas(p, de, x);
            }
            self.bruit_du_tas(p);
        }
        // Tout son poids est la : la chose se forme.
        self.former_si_plein(id, contre, p);
    }
    pub(crate) fn former_si_plein(&mut self, id: u32, contre: P3, p: P3) {
        if self.world.tas.l.get(&p).is_some_and(|t| pt::lourd(&t.de) && se_dresse(&t.de) && t.kg + 0.02 >= shared::pesee::kilos(&t.de)) {
            self.former_du_tas(id, contre, p);
        }
    }
    pub(crate) fn tas_possible(&self, p: P3) -> bool {
        self.case_libre(p) == Some(true)
    }
    /// Fait d'un tas la chose entiere, posee comme de la main.
    fn former_du_tas(&mut self, id: u32, contre: P3, p: P3) {
        let Some(t) = self.world.tas.l.get(&p).copied() else { return };
        let un = shared::pesee::kilos(&t.de);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let (sel, mode) = (c.sel, c.mode);
        let tenait = c.inv[sel].replace(t.de);
        self.world.tas.l.remove(&p);
        if t.de.id == shared::apport::OUVRAGE {
            self.ouvrage_use(id, Some((contre, p)));
        } else if !self.use_tool(id, contre, p) {
            self.place(id, contre, p);
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let fait = c.inv[sel] != Some(t.de) || mode == shared::rules::CREATIVE;
        c.inv[sel] = tenait;
        c.inv_dirty = true;
        let reste = if fait { t.kg - un } else { t.kg };
        if reste > 0.02 {
            if fait {
                self.mettre_en_tas([p[0], p[1] + 1, p[2]], t.de, reste);
            } else {
                self.world.tas.l.insert(p, Tas { kg: reste, ..t });
            }
        }
        self.world.tas.sale = true;
        if !fait && se_dresse(&t.de) {
            self.info(id, &dit("Il n'y a pas la place de le poser ici.", &[]));
        }
        if fait {
            self.stat_item(id, t.de.id, shared::kiroku::USED, 1);
            self.vibrate_at(p, shared::sasayaki::PLACE, Some(sasayaki::Who::Player(id)));
        }
    }
    pub(crate) fn bruit_du_tas(&mut self, p: P3) {
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
    }

    /// Ce que l'on porte a change : le corps ne garde que ce qu'il peut, le reste tombe a ses pieds. Et chacun voit les tas autour de lui.
    pub(crate) fn tick_tas(&mut self) {
        self.load_tas();
        self.reposer_les_tas();
        self.regler_les_sacs(None);
        if self.tick % 4 != 1 {
            return;
        }
        let tas = &self.world.tas.l;
        for c in self.clients.values_mut().filter(|c| c.ready && c.dim == self.dim) {
            let mut neufs: Vec<(P3, Option<(Stack, f32)>)> = Vec::new();
            let globe = shared::terre::globe(c.dim);
            let mut la: HashMap<P3, (Stack, f32)> = HashMap::new();
            for (p, t) in tas {
                let q = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                let pres = |q: Vec3| (q.x - c.pos[0]).abs() < VUE && (q.z - c.pos[2]).abs() < VUE && (q.y - c.pos[1]).abs() < VUE;
                let q = if pres(q) || !globe { q } else { c.chez_lui(q) };
                if pres(q) {
                    la.insert([q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32], (t.de, t.kg as f32));
                }
            }
            neufs.extend(c.tas_vus.keys().filter(|p| !la.contains_key(*p)).map(|p| (*p, None)));
            neufs.extend(la.iter().filter(|(p, t)| c.tas_vus.get(*p) != Some(*t)).map(|(p, t)| (*p, Some(*t))));
            if !neufs.is_empty() {
                c.tas_vus = la;
                for l in neufs.chunks(512) {
                    c.send(ServerMsg::Tas { list: l.to_vec() });
                }
            }
        }
    }
    /// Ce que ce joueur porte vient de changer : son corps n'en garde que ce qu'il peut, le reste tombe a ses pieds.
    pub(crate) fn regler_le_corps(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let mut tombe = Vec::new();
        if c.charge_reelle() && !c.dead && !c.porte_avant.is_empty() {
            let mut l = c.corps();
            tombe = pt::regler(&c.porte_avant, &mut l, c.sel);
            if l != c.corps() {
                c.vetir(&l);
            }
        }
        c.porte_avant = c.corps().into_iter().chain([c.cursor]).chain(c.craft.iter().copied()).collect();
        if tombe.is_empty() {
            return;
        }
        let (pos, pieds, dim) = (c.eye() - Vec3::Y * 0.4, Vec3::from(c.pos) + Vec3::Y * 0.2, c.dim);
        if tombe.iter().all(|s| !pt::lourd(s)) {
            let texte = self.trop_charge(id);
            self.info(id, &texte);
        }
        let ici = self.dim;
        self.enter(dim);
        for st in tombe {
            self.spawn_drop(if pt::lourd(&st) { pieds } else { pos }, Vec3::ZERO, st, 1.0);
        }
        self.enter(ici);
    }
    /// Un deplacement qui touche au corps, en survie : jamais plus qu'il ne porte. Rien : c'est fait, ou cela ne se peut pas. Sinon, combien
    /// en deplacer comme d'habitude.
    pub(crate) fn porter_reel(&mut self, id: u32, de: SlotRef, vers: Option<SlotRef>, n: u8) -> Option<u8> {
        let au_corps = |s: SlotRef| match s {
            SlotRef::Inv(k) if (k as usize) < pt::CASES => Some(k as usize),
            SlotRef::Offhand => Some(pt::GAUCHE),
            _ => None,
        };
        let st = self.read_slot(id, de).flatten()?;
        let c = self.clients.get(&id)?;
        if !c.charge_reelle() {
            return Some(n);
        }
        let (mut l, n) = (c.corps(), n.min(st.n));
        let part = Stack { n, ..st };
        let mut refus = None;
        match (au_corps(de), vers.map(au_corps)) {
            (Some(a), Some(Some(b))) => {
                if l[b].is_some_and(|x| shared::kinchaku::is(x.id)) || shared::kinchaku::is(st.id) && l[b].is_some() {
                    return Some(n);
                }
                let avant = l.clone();
                l[a] = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                match pt::poser_la(&mut l, b, &part) {
                    Ok(None) => {}
                    Ok(Some(reste)) => l[a] = Some(l[a].map_or(reste, |x| Stack { n: x.n + reste.n, ..x })),
                    // Deux choses differentes changent de place, si le corps les porte encore ainsi.
                    Err(r) => {
                        l = avant.clone();
                        if avant[b].is_some() && n == st.n {
                            l.swap(a, b);
                            if pt::va(&avant) && !pt::va(&l) {
                                l = avant;
                                refus = Some(r);
                            }
                        } else {
                            refus = Some(r);
                        }
                    }
                }
                self.clients.get_mut(&id)?.vetir(&l);
            }
            // D'un geste, de la ceinture au sac et du sac a la ceinture ; une piece d'armure s'enfile, un rangement ouvert passe d'abord.
            (Some(a), None) => {
                if self.creux_ouvert(id).is_some() || c.window != Win::Inventory || items::armor_slot_of(st.id).is_some() {
                    return Some(n);
                }
                let vers = if a < pt::PASSANTS || a == pt::GAUCHE { pt::PASSANTS..pt::CASES } else { 0..pt::PASSANTS };
                l[a] = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                let mut reste = Some(part);
                for vide in [false, true] {
                    for k in vers.clone() {
                        let Some(r) = reste.filter(|_| l[k].is_none() == vide) else { continue };
                        match pt::poser_la(&mut l, k, &r) {
                            Ok(x) => reste = x,
                            Err(r) if vide => {
                                refus = Some(r);
                                break;
                            }
                            Err(_) => {}
                        }
                    }
                }
                if let Some(r) = reste {
                    l[a] = Some(l[a].map_or(r, |x| Stack { n: x.n + r.n, ..x }));
                }
                if reste == Some(part) { refus = refus.or(Some(pt::Refus::Passant)) } else { refus = None }
                self.clients.get_mut(&id)?.vetir(&l);
            }
            // Vers le corps : on le prend, on en garde ce qui se porte, le reste retourne d'ou il vient.
            (None, v) if v.is_none_or(|v| v.is_some()) => {
                if v.flatten().is_some_and(|b| l[b].is_some_and(|x| shared::kinchaku::is(x.id) || !items::same(&x, &st) && !pt::meme_vrac(&x, &st))) {
                    return Some(n);
                }
                if matches!(de, SlotRef::Armor(_)) && v.is_none() {
                    return Some(n);
                }
                let (reste, r) = match v.flatten() {
                    Some(b) => match pt::poser_la(&mut l, b, &part) {
                        Ok(x) => (x, None),
                        Err(r) => (Some(part), Some(r)),
                    },
                    None => {
                        let sel = c.sel;
                        let r = pt::ranger(&mut l, sel, part);
                        (r, (r == Some(part)).then(|| pt::pourquoi(&l, &part)))
                    }
                };
                refus = r;
                if reste != Some(part) {
                    // (Le geste ordinaire dit au rangement ce qu'on lui prend, et refuse ce qu'il refuse.)
                    self.click(id, de, false, false);
                    let c = self.clients.get_mut(&id)?;
                    if c.cursor != Some(st) {
                        return None;
                    }
                    c.cursor = match reste {
                        Some(r) if st.n > n || items::same(&r, &st) => Some(Stack { n: st.n - n + r.n, ..r }),
                        Some(r) => Some(r),
                        None => (st.n > n).then_some(Stack { n: st.n - n, ..st }),
                    };
                    c.vetir(&l);
                    if c.cursor.is_some() {
                        self.click(id, de, false, false);
                        if let Some(r) = self.clients.get_mut(&id)?.cursor.take() {
                            self.give(id, r);
                        }
                    }
                }
            }
            _ => return Some(n),
        }
        if let Some(r) = refus {
            let texte = match r {
                pt::Refus::Lourd => dit("Trop lourd à porter d'un bloc : {}. Prends-en des morceaux.", &[&kg_dits(shared::pesee::kilos(&Stack { n: 1, ..st }))]),
                pt::Refus::Total => self.trop_charge(id),
                pt::Refus::Bras => dit("Tu as déjà les bras pris.", &[]),
                pt::Refus::Passant => dit("Cela ne tient pas à la ceinture.", &[]),
                pt::Refus::Sac(_) => dit("Cela ne tient pas dans ton sac.", &[]),
            };
            self.info(id, &texte);
        }
        None
    }

    /// Tout ce qui est par terre, en objets et en tas ; ce qui est pareil se compte ensemble.
    #[cfg(test)]
    pub(crate) fn par_terre(&self) -> Vec<Stack> {
        let mut l: Vec<(Stack, f64)> = Vec::new();
        let tas = self.world.tas.l.values().map(|t| (t.de, t.kg / shared::pesee::kilos(&t.de).max(1e-9)));
        for (de, n) in self.drops.iter().map(|d| (Stack { n: 1, ..d.stack }, d.stack.n as f64)).chain(tas) {
            match l.iter_mut().find(|x| x.0 == de) {
                Some(x) => x.1 += n,
                None => l.push((de, n)),
            }
        }
        l.into_iter().filter(|x| x.1 > 0.999).map(|(de, n)| Stack { n: (n + 1e-3).min(255.0) as u8, ..de }).collect()
    }
    /// Combien de cette chose sont par terre.
    #[cfg(test)]
    pub(crate) fn tombes(&self, id: items::Id) -> u32 {
        self.par_terre().iter().filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }
    /// Un tas dont le sol s'en va tombe ; celui ou l'on batit s'ecarte ; la lave le mange.
    fn reposer_les_tas(&mut self) {
        let (n, tour) = (20, (self.tick % 20) as usize);
        let mut bouge: Vec<(P3, bool)> = Vec::new();
        for (p, _) in self.world.tas.l.iter().skip(tour).step_by(n) {
            let Some((b, _)) = self.world.get(*p) else { continue };
            if b == blocks::LAVA {
                bouge.push((*p, true));
            } else if self.case_libre(*p) == Some(false) || self.sol_du_tas(*p) != *p {
                bouge.push((*p, false));
            }
        }
        for (p, brule) in bouge {
            let Some(t) = self.world.tas.l.remove(&p) else { continue };
            self.world.tas.sale = true;
            if !brule || items::fireproof(t.de.id) {
                self.mettre_en_tas(p, t.de, t.kg);
            }
        }
    }
    /// Les morceaux de choses a leur facon : chacun apprend ce qu'ils sont, avant de les voir.
    pub(crate) fn dire_les_facons(&mut self) {
        let l = pt::facons();
        for c in self.clients.values_mut().filter(|c| c.ready && c.facons_connues != l.len()) {
            c.facons_connues = l.len();
            c.send(ServerMsg::Facons { list: l.clone() });
        }
    }
}
/// Cette chose se met-elle debout quelque part ?
fn se_dresse(de: &Stack) -> bool {
    items::place_block(de.id).is_some() || de.id == shared::apport::OUVRAGE || shared::mobs::vehicle_of_item(de.id).is_some()
}
/// Des kilos, comme on les dit : « 1,9 t », « 25 kg », « 1,2 kg ».
pub(crate) fn kg_dits(kg: f64) -> String {
    let v = |x: f64, n: usize| format!("{x:.n$}").replace('.', ",");
    if kg >= 1000.0 { format!("{} t", v(kg / 1000.0, 2)) } else if kg >= 10.0 { format!("{} kg", v(kg, 0)) } else { format!("{} kg", v(kg, 1)) }
}

#[cfg(test)]
#[path = "tas_essais.rs"]
mod essais;

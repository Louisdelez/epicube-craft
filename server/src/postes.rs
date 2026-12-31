//! Les postes ouverts (`shared::postes`) : qui travaille devant quelle machine, ce qu'il en voit, ce que font ses gestes. Rien ne s'y
//! calcule d'avance : un four dit l'air, les braises et les courants que la physique vient de trouver.
use super::*;
use shared::apport as ap;
use shared::postes::{self as po, Geste, Poste};
use shared::science::{self as sc, chimie, geometrie, substances};
use shared::usa::dits::dit;

type P3 = [i32; 3];

/// Ce que montre un poste ouvert, et la derniere fois qu'on l'a dit.
pub(crate) struct Ouvert {
    pub pos: P3,
    dit: Option<Poste>,
    /// Ce que l'on y tient a la pince, a une forge.
    pub tache: Option<forge::Tache>,
}
/// Le plus petit creux que l'on ouvre comme un four ou une cuve (m3).
const CREUX: f64 = 0.02;
/// La plus petite sole ou l'on pose quelque chose (m) : le passage d'un tuyau en fait vingt-cinq centimetres.
const SOLE: f64 = 0.30;
/// Autant de creux, au plus, dans un meme four.
const MONTRES: usize = 48;
const CADENCE: u64 = 5;

impl Server {
    /// Ouvre ce poste a ce joueur ; faux s'il n'y en a pas la.
    pub(crate) fn ouvrir_poste(&mut self, id: u32, pos: P3) -> bool {
        let Some(e) = self.etat_poste(id, pos) else { return false };
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Poste(Some(e.clone())));
        }
        let b = self.world.bloc_de(pos);
        // (Ce qu'il tenait a la forge d'avant, s'il en restait, lui revient.)
        self.rendre_le_pret(id);
        self.devant.insert(id, Ouvert { pos, dit: Some(e), tache: forge::est(b).then(forge::Tache::neuve) });
        self.stat(id, match b {
            blocks::ANVIL => shared::kiroku::ANVIL,
            blocks::TOISHI => shared::kiroku::GRINDSTONE,
            blocks::YAKUEN => shared::kiroku::BREWING,
            _ => shared::kiroku::FURNACE,
        }, 1);
        true
    }
    pub(crate) fn fermer_poste(&mut self, id: u32) {
        self.rendre_le_pret(id);
        if self.devant.remove(&id).is_some() {
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Poste(None));
            }
        }
    }
    fn etat_poste(&self, id: u32, pos: P3) -> Option<Poste> {
        if let Some(f) = self.etat_de_la_forge(id, pos) {
            return Some(Poste::Forge(Box::new(f)));
        }
        if let Some(m) = self.etat_de_la_machine(pos) {
            return Some(Poste::Machine(Box::new(m)));
        }
        Some(Poste::Four(Box::new(self.etat_four(pos)?)))
    }

    pub(crate) fn poste_msg(&mut self, id: u32, pos: P3, g: Geste) {
        if g == Geste::Quitter {
            self.rendre_le_pret(id);
            self.devant.remove(&id);
            return;
        }
        if self.devant.get(&id).is_none_or(|o| o.pos != pos) || self.clients.get(&id).is_none_or(|c| c.dead) {
            return;
        }
        if self.loin_du_poste(id, pos) {
            return self.fermer_poste(id);
        }
        if forge::est(self.world.bloc_de(pos)) {
            self.geste_a_la_forge(id, pos, g);
        } else if ap::machine_de(self.world.bloc_de(pos)) || self.world.bloc_de(pos) == blocks::YAKUEN {
            self.geste_a_la_machine(id, pos, g);
            // Une manivelle qui tourne le dit d'elle-meme, a sa cadence.
            if matches!(g, Geste::Agir { quoi: po::TOURNER, .. }) {
                return;
            }
        } else {
            self.geste_au_four(id, pos, g);
        }
        self.dire_poste(id);
    }
    fn loin_du_poste(&self, id: u32, pos: P3) -> bool {
        self.clients.get(&id).is_none_or(|c| self.loin_de_la_case(c, pos) > 8.0)
    }
    /// Redit a ce joueur ou en est son poste, s'il a change.
    fn dire_poste(&mut self, id: u32) {
        let Some(pos) = self.devant.get(&id).map(|o| o.pos) else { return };
        match self.etat_poste(id, pos) {
            None => self.fermer_poste(id),
            e => {
                let (Some(o), Some(c)) = (self.devant.get_mut(&id), self.clients.get(&id)) else { return };
                if o.dit != e {
                    c.send(ServerMsg::Poste(e.clone()));
                    o.dit = e;
                }
            }
        }
    }
    pub(crate) fn tick_postes(&mut self) {
        if self.devant.is_empty() || self.tick % CADENCE != 2 {
            return;
        }
        let ici: Vec<(u32, P3)> = self.devant.iter().filter(|(id, _)| self.clients.get(id).is_none_or(|c| c.dim == self.dim)).map(|(id, o)| (*id, o.pos)).collect();
        for (id, pos) in ici {
            if self.clients.get(&id).is_none_or(|c| !c.ready || c.dead) {
                self.devant.remove(&id);
            } else if self.loin_du_poste(id, pos) {
                self.fermer_poste(id);
            } else {
                self.vivre_a_la_forge(id, pos, CADENCE as f64 / 20.0);
                self.dire_poste(id);
            }
        }
    }

    // ---------------------------------------------------------------- le sac

    /// Agit comme si la main tenait cette case du sac.
    pub(crate) fn main_a<T>(&mut self, id: u32, case: u8, f: impl FnOnce(&mut Server, Stack) -> T) -> Option<T> {
        let c = self.clients.get_mut(&id)?;
        let st = c.inv.get(case as usize).copied().flatten()?;
        let avant = std::mem::replace(&mut c.sel, case as usize);
        let r = f(self, st);
        if let Some(c) = self.clients.get_mut(&id) {
            c.sel = avant;
        }
        Some(r)
    }
    /// La case du sac ou se trouve de quoi allumer un feu ; un createur n'en a pas besoin.
    pub(crate) fn une_flamme(&self, id: u32) -> Option<Option<u8>> {
        let c = self.clients.get(&id)?;
        let k = c.inv.iter().position(|s| s.is_some_and(|s| po::donne_du_feu(s.id)));
        if k.is_none() && c.mode != shared::rules::CREATIVE { None } else { Some(k.map(|k| k as u8)) }
    }

    // ---------------------------------------------------------------- le four

    /// Est-ce un four, un foyer, une cuve : un creux ou l'on peut mettre la main ?
    pub(crate) fn est_un_four(&mut self, pos: P3) -> bool {
        self.avec_machine(pos, |m, p, _, dehors| {
            m.rotor(p).is_none() && m.pieces.get(&p).is_some_and(|x| x.analyse.puces.is_empty()) && m.eveiller(p, dehors) && {
                let grand = m.fluides.volumes_de(p).iter().any(|v| v.cases as f64 * shared::science::plan::metres(m.pas()).powi(3) >= CREUX);
                // Un tuyau, un robinet sont trop etroits pour y poser quoi que ce soit.
                let sole = m.fluides.sole(p) as f64 * shared::science::plan::metres(m.pas());
                // Un piston, un clapet, un aimant, une coque trop legere (une aile) : c'est une machine, pas un creux ou l'on met quelque chose.
                let machine = m.fluides.coulisseaux.iter().any(|c| !c.se_mene() && c.pieces.contains(&p)) || !m.pieces[&p].analyse.dipoles.is_empty() || m.pieces[&p].analyse.masse < 5.0;
                grand && !machine && sole >= SOLE && (m.fluides.libre(p).is_some() || m.fluides.s_ouvrirait(p))
            }
        }).unwrap_or(false)
    }

    /// Tout ce qui communique avec ce creux : ses blocs, son air, ses braises, ses courants, ses registres, ce qui y cuit.
    pub(crate) fn etat_four(&self, pos: P3) -> Option<po::Four> {
        let t = self.tenue(pos)?;
        let f = &t.m.fluides;
        let tous = &f.volumes;
        // De creux en creux, par les ouvertures.
        let ouvertures: Vec<sc::fluides::Ouverture> = f.ouvertures().collect();
        let mut pris: Vec<usize> = (0..tous.len()).filter(|v| tous[*v].ou == t.p).collect();
        let mut k = 0;
        while k < pris.len() && pris.len() < MONTRES {
            let v = pris[k];
            k += 1;
            for o in &ouvertures {
                let autre = if o.a == Some(v) { o.b } else if o.b == Some(v) { o.a } else { None };
                if let Some(a) = autre.filter(|a| !pris.contains(a)) {
                    pris.push(a);
                }
            }
        }
        if pris.is_empty() {
            return None;
        }
        let mut blocs: Vec<P3> = pris.iter().map(|v| tous[*v].ou).collect();
        blocs.sort_by_key(|p| (*p != t.p, *p));
        blocs.dedup();
        let bloc = |p: P3| blocs.iter().position(|b| *b == p).unwrap_or(0) as u8;
        let rel = |v: [f64; 3]| [0, 1, 2].map(|k| (v[k] - t.p[k] as f64) as f32);
        let art = |p: P3| {
            let x = &t.m.pieces[&p];
            if t.p == pos { self.world.art(p) } else { sc::parure(sc::cle(&x.analyse.plan), x.tour) }
        };
        let vus = super::science::vues(t.m, t.vite, true, |p| p, |p| blocs.contains(p));
        let mut e = po::Four { pos, vite: self.echelle() as f32, ..Default::default() };
        for p in &blocs {
            let mut v = vus.iter().find(|v| v.pos == *p)?.clone();
            v.mets = self.mets_vus(if t.p == pos { *p } else { pos });
            e.blocs.push(([0, 1, 2].map(|k| p[k] - t.p[k]), art(*p), v));
        }
        let (mut watts, mut joules) = (0.0, 0.0);
        for rang in &pris {
            let v = &tous[*rang];
            let moles: Vec<f64> = (0..substances::NG).map(|k| v.gaz[k] / substances::molaire(k)).chain([v.etat.vapeur / substances::molaire(substances::H2O)]).collect();
            let n = moles.iter().sum::<f64>().max(1e-12);
            let vide = v.air() + v.etat.vapeur < 1e-9;
            let dehors = f.dehors_de(v);
            let part = |k: usize| if vide { if k == substances::O2 && dehors.oxygene { 0.21 } else { 0.0 } } else { (moles[k] / n) as f32 };
            // Un creux que rien n'anime ne se calcule plus : son air est celui du dehors.
            let dort = !v.vif && v.charge.is_none();
            let tk = if vide || dort { dehors.temperature } else { v.etat.t };
            let tas = v.charge.as_deref().filter(|c| c.masse() > 1e-6).map(|c| {
                for (r, debit) in &c.vives {
                    watts -= chimie::reactions()[*r].h(c.t) * debit;
                }
                joules += c.kg[substances::de("carbone")] * 32.8e6 + c.kg[substances::de("bois")] * 15e6;
                po::Tas { t: (c.t - 273.15) as f32, braise: c.braise as f32, kg: c.present().filter(|x| x.1 > 1e-4).map(|(k, x)| (k as u8, x as f32, c.fondu(k) as f32)).collect() }
            });
            e.creux.push(po::Creux {
                bloc: bloc(v.ou),
                t: (tk - 273.15) as f32,
                recu: if dort { (tk - 273.15) as f32 } else { super::cuisson::recu(v) as f32 },
                gaz: [part(substances::O2), part(substances::CO2), part(substances::CO), part(substances::H2O)],
                eau: v.eau as f32,
                ouvert: v.ouverte,
                cases: f.cases(*rang),
                tas,
            });
            e.dehors = (dehors.temperature - 273.15) as f32;
        }
        e.watts = watts.max(0.0) as f32;
        e.reste = if watts > 1.0 { (joules / watts) as f32 } else { 0.0 };
        // Ce qui y passe ; de la plus basse entree a la plus haute sortie, la cheminee tire.
        let (mut bas, mut haut) = (f64::MAX, f64::MIN);
        for o in ouvertures.iter().filter(|o| o.a.is_some_and(|v| pris.contains(&v)) || o.b.is_some_and(|v| pris.contains(&v))) {
            let rang = |v: Option<usize>| v.and_then(|v| pris.iter().position(|p| *p == v)).map_or(255, |k| k as u8);
            let (a, b) = (rang(o.a), rang(o.b));
            let mut c = po::Courant { a, b, ou: rel(o.milieu), vers: o.vers.map(|x| x as f32), aire: o.aire as f32, debit: (1e3 * o.gaz) as f32, vite: o.vite as f32 };
            if o.mele[0].min(o.mele[1]) > 0.05 * o.gaz.abs() && o.vers[1] == 0.0 {
                // Deux courants dans la meme ouverture : le froid passe dessous, le chaud dessus.
                let demi = 0.2 * o.aire.sqrt() as f32;
                let vite = |kg: f64| (kg / 0.6 / o.aire.max(1e-4)) as f32;
                let froid = if a == 255 { 1.0 } else { -1.0 };
                c.ou[1] -= demi;
                let (dedans, dehors) = if a == 255 { (o.mele[0] + o.gaz.max(0.0), o.mele[1] + (-o.gaz).max(0.0)) } else { (o.mele[1] + (-o.gaz).max(0.0), o.mele[0] + o.gaz.max(0.0)) };
                e.courants.push(po::Courant { debit: froid * (1e3 * dedans) as f32, vite: vite(dedans), aire: 0.5 * c.aire, ..c });
                c.ou[1] += 2.0 * demi;
                (c.debit, c.vite, c.aire) = (-froid * (1e3 * dehors) as f32, vite(dehors), 0.5 * c.aire);
            }
            e.courants.push(c);
            if (a == 255) != (b == 255) {
                // (Par une porte ouverte, l'air entre en bas pendant que les gaz sortent en haut.)
                let (entre, sort) = if a == 255 { (o.gaz.max(0.0) + o.mele[0], (-o.gaz).max(0.0) + o.mele[1]) } else { ((-o.gaz).max(0.0) + o.mele[1], o.gaz.max(0.0) + o.mele[0]) };
                if entre > 1e-6 {
                    bas = bas.min(o.milieu[1]);
                }
                if sort > 1e-6 {
                    haut = haut.max(o.milieu[1]);
                }
            }
        }
        if haut > bas {
            let (mut kg, mut m3, mut autour) = (0.0, 0.0, 1.2);
            for v in &pris {
                let v = &tous[*v];
                (kg, m3, autour) = (kg + v.air() + v.etat.vapeur, m3 + v.place(), f.dehors_de(v).densite);
            }
            e.tirage = ((autour - kg / m3.max(1e-9)) * 9.81 * (haut - bas)).max(0.0) as f32;
        }
        let ordre: Vec<P3> = t.m.pieces.keys().copied().collect();
        for (n, c) in f.coulisseaux.iter().enumerate().filter(|(_, c)| c.se_mene() && c.pieces.iter().any(|p| blocs.contains(p))) {
            let (rang, morceau) = c.membres[0];
            let p = ordre[rang];
            let (mut a, mut b) = ([f64::MAX; 3], [f64::MIN; 3]);
            for (r, m) in &c.membres {
                let (q, x) = (ordre[*r], &t.m.pieces[&ordre[*r]]);
                let tour = geometrie::tour(x.tour);
                for i in &x.analyse.morceaux[*m].cases {
                    let l = shared::science::plan::milieu(*i as usize).map(|v| v - 0.5);
                    for k in 0..3 {
                        let v = q[k] as f64 + 0.5 + (0..3).map(|j| tour[k][j] as f64 * l[j]).sum::<f64>();
                        (a[k], b[k]) = (a[k].min(v - 1.0 / 32.0), b[k].max(v + 1.0 / 32.0));
                    }
                }
            }
            e.reglages.push(po::Reglage { quoi: n as u16, bloc: bloc(p), morceau: morceau as u16, axe: c.axe as u8, s: c.s as f32, bornes: (c.bornes.0 as f32, c.bornes.1 as f32), ou: rel([0, 1, 2].map(|k| (a[k] + b[k]) / 2.0)), taille: [0, 1, 2].map(|k| (b[k] - a[k]) as f32) });
        }
        for (k, p) in blocs.iter().enumerate() {
            for m in self.world.science.mets.get(if t.p == pos { p } else { &pos }).into_iter().flatten() {
                e.mets.push(po::Met { bloc: k as u8, st: m.st, fait: m.fait as f32, trop: (m.trop / super::cuisson::NOIR) as f32 });
            }
        }
        let charbon = &substances::SUBSTANCES[substances::de("carbone")];
        let libre = blocs.iter().filter_map(|p| f.libre(*p)).fold(0.0, f64::max);
        let sole = blocs.iter().map(|p| self.place_au_four(if t.p == pos { *p } else { pos })).fold(0.0, f64::max);
        e.place = ((libre * (1.0 - chimie::VIDES) * charbon.densite) as f32, sole as f32);
        Some(e)
    }

    /// Ou va ce que l'on jette dans ce four : la ou il brule deja, sinon le plus bas de ses creux ouverts.
    pub(crate) fn foyer_de(&self, e: &po::Four) -> P3 {
        let monde = |b: &(P3, u64, shared::proto::PieceVue)| [0, 1, 2].map(|k| e.pos[k] + b.0[k]);
        let feu = e.creux.iter().filter(|c| c.tas.as_ref().is_some_and(|t| !t.kg.is_empty())).max_by(|a, b| { let k = |c: &po::Creux| c.tas.as_ref().map_or(0.0, |t| t.braise + 0.01); k(a).total_cmp(&k(b)) }).map(|c| c.bloc as usize);
        let libre = |p: P3| self.tenue(p).and_then(|t| t.m.fluides.libre(t.p)).unwrap_or(0.0);
        feu.map(|k| monde(&e.blocs[k])).unwrap_or_else(|| {
            let mut l: Vec<P3> = e.blocs.iter().map(monde).filter(|p| libre(*p) > 1e-3).collect();
            l.sort_by_key(|p| p[1]);
            l.first().copied().unwrap_or(e.pos)
        })
    }

    pub(crate) fn geste_au_four(&mut self, id: u32, pos: P3, g: Geste) {
        let Some(e) = self.etat_four(pos) else { return };
        // Un engin n'a qu'une piece a son nom : on y travaille au bloc touche.
        let seul = sc::engin_de(pos).is_some();
        let foyer = if seul { pos } else { self.foyer_de(&e) };
        let ferme = e.porte().is_some_and(|r| e.ouverte(r) < 0.3);
        match g {
            Geste::Mettre { case, part, ou } => {
                if ferme {
                    return self.info(id, &dit("La porte est fermée : ouvre-la d'abord.", &[]));
                }
                self.main_a(id, case, |srv, st| {
                    if st.id == items::WATER_BUCKET {
                        srv.verser_au_seau(id, foyer);
                    } else if ou == po::SOLE {
                        // La sole : le bloc ou il reste le plus de place.
                        let la = if seul { pos } else { e.blocs.iter().map(|b| [0, 1, 2].map(|k| pos[k] + b.0[k])).max_by(|a, b| { let k = |p: &P3| (srv.place_au_four(*p), -p[1]); k(a).partial_cmp(&k(b)).unwrap() }).unwrap_or(pos) };
                        if !srv.enfourner(id, la, st, part.objets()) {
                            srv.info(id, &dit("{} : la chaleur n'y ferait rien de bon.", &[&items::name(po::montre(&st))]));
                        }
                    } else if !srv.charger_piece(id, foyer, st, part.kilos(), true) {
                        srv.info(id, &dit("{} : cela ne brûle pas, et ne fond pas.", &[&items::name(po::montre(&st))]));
                    }
                });
            }
            Geste::Prendre { ou, part } if ou >= po::SOLE => {
                if ferme {
                    return self.info(id, &dit("La porte est fermée : ouvre-la d'abord.", &[]));
                }
                let k = (ou - po::SOLE) as usize;
                let Some(m) = e.mets.get(k) else { return };
                let la = if seul { pos } else { let b = e.blocs[m.bloc as usize].0; [0, 1, 2].map(|k| pos[k] + b[k]) };
                let rang = k - e.mets.iter().take_while(|x| x.bloc != m.bloc).count();
                self.sortir_du_four(id, la, rang, m.st, part.objets());
            }
            Geste::Prendre { part, .. } => {
                if ferme {
                    return self.info(id, &dit("La porte est fermée : ouvre-la d'abord.", &[]));
                }
                if !self.ramasser_piece(id, foyer, part.kilos()) {
                    self.info(id, &dit("Il n'y a rien à sortir du foyer.", &[]));
                }
            }
            Geste::Regler { quoi, v } => {
                let Some(r) = e.reglages.iter().find(|r| r.quoi == quoi).filter(|_| v.is_finite()) else { return };
                let (a, b) = (r.bornes.0 as f64, r.bornes.1 as f64);
                let fait = self.avec_machine(pos, |m, _, _, _| m.mener(quoi as usize, a + (b - a) * v.clamp(0.0, 1.0) as f64)).unwrap_or(false);
                if fait {
                    self.sound(self.lieu_de(pos), shared::proto::sound::LEVER, 0);
                }
            }
            Geste::Agir { quoi: po::ALLUMER, .. } => {
                let Some(flamme) = self.une_flamme(id) else {
                    return self.info(id, &dit("Il faut une flamme : un briquet, un silex ou une torche.", &[]));
                };
                if self.avec_machine(foyer, |m, p, _, _| m.allumer(p)).unwrap_or(false) {
                    if let Some(k) = flamme {
                        self.main_a(id, k, |srv, st| if st.id == items::LIGHTER { srv.wear_held(id) });
                    }
                    self.puffs("flamme", self.lieu_de(foyer).map(|x| x as f64 + 0.5), [0.3, 0.3, 0.3], 0.01, 8);
                    self.sound(self.lieu_de(foyer), shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                } else {
                    self.info(id, &dit("Rien n'y brûle : mets du charbon ou du bois dans son foyer.", &[]));
                }
            }
            Geste::Agir { quoi: po::SOUFFLER, force, .. } if force.is_finite() => {
                // Un bras qui pompe va aussi vite que la montre du monde, jusqu'a vingt coups a la fois.
                let kg = po::SOUFFLET * force.clamp(0.0, 1.0) as f64 * self.echelle().clamp(1.0, 20.0);
                self.avec_machine(foyer, |m, p, _, _| m.souffler(p, kg));
                if let Some(c) = self.clients.get_mut(&id) {
                    c.exhaustion += 0.02;
                }
            }
            _ => {}
        }
    }
    /// Reprend un, un panier ou tout de ce qui cuit la.
    fn sortir_du_four(&mut self, id: u32, pos: P3, rang: usize, st: Stack, n: u8) {
        let Some(l) = self.world.science.mets.get_mut(&pos) else { return };
        // (Il a pu cuire depuis que ce joueur l'a vu.)
        let Some(m) = l.get_mut(rang).filter(|m| m.st.art == st.art || m.st.id == st.id || shared::cuisson::du(&m.st).is_none()) else { return };
        let pris = Stack { n: m.st.n.min(n), ..m.st };
        m.st.n -= pris.n;
        let cuit = shared::cuisson::du(&pris).is_none();
        l.retain(|m| m.st.n > 0);
        if l.is_empty() {
            self.world.science.mets.remove(&pos);
        }
        if cuit {
            // Ce qui est cuit fait l'experience du cuisinier.
            self.give_xp(id, (0.3 * pris.n as f64).ceil() as u32);
        }
        if pris.id == ap::CHUTE { self.donner_chute(id, pris) } else { self.give(id, pris) }
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.redire_mets(pos);
    }
}


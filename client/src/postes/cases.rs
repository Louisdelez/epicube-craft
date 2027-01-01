//! Ce que partagent les ecrans ou l'on range, echange, harnache, tisse : ce que tient la chose ouverte et ce que l'on porte, tel que le
//! jeu vient de le dire ; la main qui prend une vraie chose ici et la porte la ; la besace, en bas ; l'etalage, ou tout est pose en volume.
use super::chose::{longueur, poser, Pose};
use super::dire::{lignes, Lecture};
use super::meca::{self, Meca};
use super::tas::{self, Charge, Tas};
use super::{anneau, etiquette, Regard};
use crate::bureau::Commun;
use crate::fenetres::{dedans, mot, num, Genre, Gui, Rect};
use crate::theme::*;
use crate::vues::{Demande, Lot};
use glam::{Mat4, Vec3};
use shared::blocks::B;
use shared::items::{self, Slot, Stack};
use shared::postes::Part;
use shared::proto::{ClientMsg, SlotRef, WindowKind};
use std::collections::HashMap;

/// La bete, la personne ou le vehicule devant qui l'on est : son corps, et ce qu'il porte deja (en blocs).
#[cfg_attr(test, derive(Clone))]
pub struct Bete {
    pub modele: usize,
    pub parures: Vec<([f32; 3], [f32; 3], [u8; 3])>,
    pub nom: String,
}

/// Ce que l'ecran demande au jeu lui-meme : aller a l'atelier ou a la bibliotheque, finir une chose, garder ou reprendre une ceinture.
#[cfg_attr(test, derive(Clone))]
pub enum Voeu {
    Atelier(Option<Option<items::Id>>),
    Finir(shared::finitions::Finition),
    Garder(usize),
    Reprendre(usize),
}
/// Ce que montre l'ecran ouvert, relu a chaque image.
#[cfg_attr(test, derive(Clone))]
pub struct Cases {
    pub kind: WindowKind,
    pub bloc: B,
    pub mob: u32,
    /// Le vehicule que l'on a ouvert (0 : aucun).
    pub engin: shared::mobs::Espece,
    pub bete: Option<Bete>,
    pub cont: Vec<Slot>,
    /// La place et la charge de ce qui range.
    pub creux: Option<shared::rangement::Dedans>,
    pub craft: Vec<Slot>,
    pub sort: Slot,
    pub armure: Vec<Slot>,
    pub gauche: Slot,
    pub sel: usize,
    pub offres: Vec<shared::trade::Shown>,
    pub titre: String,
    pub niveau: u8,
    pub xp: [u32; 3],
    pub toro: (u8, u8),
    pub motif: Option<u8>,
    /// Les places qu'une extension verrouille.
    pub verrous: Vec<String>,
    pub touches: crate::controls::Controls,
    pub titres: HashMap<u64, (String, String)>,
    pub avance: bool,
    pub plus: Vec<String>,
    /// Les barres gardees, l'onglet des operateurs, et si l'on est sur la Terre : pour le catalogue du creatif.
    pub barres: Vec<[Slot; 9]>,
    pub creatif: bool,
    /// Le vrai sac ne compte pas ici.
    pub libre: bool,
    /// Le rayon du catalogue, ce que l'on y cherche, ce qu'il montre.
    pub onglet: u8,
    pub recherche: String,
    pub catalogue: Vec<items::Id>,
    /// Ce que l'on peut finir de ses mains, et ce que l'on a de quoi construire.
    pub finis: Vec<shared::finitions::Finition>,
    pub faisables: Vec<items::Id>,
    pub voeu: Option<Voeu>,
    pub op: bool,
    pub terre: bool,
    /// Ce que l'on a dessine a cette image, pour les extensions ; et ce qui est sous la souris.
    pub places: Vec<(SlotRef, Rect)>,
    pub survol: Option<SlotRef>,
}
impl Cases {
    pub fn neuves(kind: WindowKind, bloc: B, mob: u32) -> Cases {
        Cases {
            kind, bloc, mob, engin: 0, bete: None, cont: Vec::new(), creux: None, craft: Vec::new(), sort: None, armure: vec![None; 4], gauche: None, sel: 0, offres: Vec::new(), titre: String::new(), niveau: 0, xp: [0; 3], toro: (0, 0), motif: None,
            verrous: Vec::new(), touches: Default::default(), titres: HashMap::new(), avance: false, plus: Vec::new(), barres: Vec::new(), creatif: false, libre: false, onglet: shared::creatif::SEARCH, recherche: String::new(), catalogue: Vec::new(), finis: Vec::new(), faisables: Vec::new(), voeu: None, op: false, terre: false, places: Vec::new(), survol: None,
        }
    }
    pub fn verrou(&self, r: SlotRef) -> bool {
        !self.verrous.is_empty() && self.verrous.contains(&crate::ext_contenu::slot_word(r))
    }
    fn lecture(&self) -> Lecture<'_> {
        Lecture { titres: &self.titres, avance: self.avance, plus: &self.plus }
    }
}

/// Demande au serveur de porter `n` choses.
pub fn porter(b: &mut Commun, de: SlotRef, vers: Option<SlotRef>, n: u8) {
    b.envois.push(ClientMsg::Porter { de, vers, n });
}
/// Ce qu'elle pese (kg), toute la pile.
pub fn kilos(st: &Stack) -> f64 {
    shared::pesee::kilos(st) * st.n as f64
}
/// Des kilos, comme on les lit.
pub fn poids(kg: f64) -> String {
    if kg <= 0.0 { "—".into() } else if kg < 1.0 { format!("{:.0} g", (kg * 1000.0).max(1.0)) } else if kg < 10.0 { format!("{kg:.1} kg").replace('.', ",") } else if kg < 1_000.0 { format!("{kg:.0} kg") } else if kg >= 100_000.0 { format!("{:.0} t", kg / 1000.0) } else { format!("{:.1} t", kg / 1000.0).replace('.', ",") }
}

// ---- La main ----

/// Une chose que la main a prise : on la voit bouger avec la souris.
#[derive(Default)]
pub struct Portee {
    pris: Option<(SlotRef, Stack, bool)>,
    loin: bool,
}
/// Elle vient de la lacher. `clic` : sans l'avoir menee nulle part ; `un` : du bouton droit, une seule.
pub struct Depot {
    pub de: SlotRef,
    pub st: Stack,
    pub clic: bool,
    pub un: bool,
}
impl Portee {
    pub fn libre(&self) -> bool {
        self.pris.is_none()
    }
    /// Ce qu'elle porte, une fois en route.
    pub fn tient(&self) -> Option<(SlotRef, &Stack)> {
        self.pris.as_ref().filter(|_| self.loin).map(|p| (p.0, &p.1))
    }
    fn prendre(&mut self, g: &mut Gui, de: SlotRef, st: &Stack) {
        (g.mem.tenu, g.mem.pris) = (num("portee", 0), g.inp.mouse);
        (self.pris, self.loin) = (Some((de, *st, !g.inp.lmb_click)), false);
    }
    /// Une chose du catalogue, que l'on peut prendre : elle vient de `CraftOut`.
    pub fn offrir(&mut self, g: &mut Gui, q: Rect, st: &Stack, c: &Cases) {
        let l = lignes(&Stack { n: 1, ..*st }, c.lecture());
        g.aide(num("offre", st.id as usize), q, &l.join("\n"));
        if (g.inp.lmb_click || g.inp.rmb_click) && g.mem.tenu == 0 {
            self.prendre(g, SlotRef::CraftOut, st);
        }
    }
    /// A la fin de l'image : elle suit la souris, et dit quand on la lache.
    pub fn suivre(&mut self, g: &mut Gui) -> Option<Depot> {
        let (de, st, un) = self.pris?;
        let m = g.inp.mouse;
        self.loin |= (m.0 - g.mem.pris.0).abs() + (m.1 - g.mem.pris.1).abs() > 5.0 * g.k;
        if if un { g.inp.rmb } else { g.inp.lmb } {
            if self.loin {
                let c = g.p(24.0);
                g.ui.item(m.0 - c / 2.0, m.1 - c / 2.0, c, &if un { Stack { n: 1, ..st } } else { st });
            }
            return None;
        }
        self.pris = None;
        Some(Depot { de, st, clic: !self.loin, un })
    }
}

/// Une chose que l'on a sous la souris : on lit tout d'elle, un clic la prend ; les touches de la ceinture, de la main gauche et de quoi
/// jeter servent dessus. `sur` : elle y est.
pub fn toucher(g: &mut Gui, sur: bool, q: Rect, de: SlotRef, st: &Stack, c: &mut Cases, b: &mut Commun, main: &mut Portee) {
    use crate::controls::Act;
    c.places.push((de, q));
    if !sur {
        return;
    }
    c.survol = Some(de);
    let l = lignes(st, c.lecture());
    if !l.is_empty() {
        g.aide(num("chose", q[0] as usize * 7919 + q[1] as usize), q, &l.join("\n"));
    }
    if c.verrou(de) {
        return;
    }
    if (g.inp.lmb_click || g.inp.rmb_click) && g.mem.tenu == 0 {
        main.prendre(g, de, st);
    }
    if g.mem.focus != 0 || !main.libre() {
        return;
    }
    for k in &g.inp.pressed {
        let m = if let Some(i) = c.touches.slot_of(*k).filter(|i| !c.verrou(SlotRef::Inv(*i as u8))) {
            ClientMsg::SlotKey { slot: de, key: i as u8 }
        } else if *k == c.touches.key(Act::SwapHands) {
            ClientMsg::SlotKey { slot: de, key: shared::proto::KEY_OFFHAND }
        } else if *k == c.touches.key(Act::Drop) {
            ClientMsg::ThrowSlot { slot: de, all: g.inp.ctrl() }
        } else {
            continue;
        };
        b.envois.push(m);
    }
}
/// Une chose dans un petit cadre.
pub fn tuile(g: &mut Gui, q: Rect, de: SlotRef, st: &Stack, c: &mut Cases, b: &mut Commun, main: &mut Portee) {
    let sur = g.sur(q);
    let tenu = main.pris.is_some_and(|p| p.0 == de);
    g.rond(q, 5.0, if tenu { NUANCE } else if sur { SURVOL } else { PANNEAU });
    chose(g, [q[0], q[1], q[2], q[3]], st);
    if c.verrou(de) {
        g.anneau(q, 5.0, ORANGE);
    }
    toucher(g, sur, q, de, st, c, b, main);
}
/// Son dessin seul, au milieu du cadre.
pub fn chose(g: &mut Gui, q: Rect, st: &Stack) {
    let e = (q[2].min(q[3]) * 0.74).floor();
    let (x, y) = ((q[0] + (q[2] - e) / 2.0).floor(), (q[1] + (q[3] - e) / 2.0).floor());
    g.ui.item(x, y, e, st);
}

// ---- La besace ----

/// Ce que l'on porte, en bas de l'ecran : rien que les choses, et combien l'on en prend a la fois.
pub struct Besace {
    pub part: Part,
    pub main: Portee,
    /// La place qui reste devant soi : ce qui n'y entrera pas s'efface.
    pub reste: Option<shared::rangement::Reste>,
}
impl Default for Besace {
    fn default() -> Self {
        Besace { part: Part::Tout, main: Portee::default(), reste: None }
    }
}
impl Besace {
    /// Devant un rangement, une chose a la fois.
    pub fn a_l_unite() -> Besace {
        Besace { part: Part::Un, ..Besace::default() }
    }
    pub const HAUT: f32 = 62.0;
    /// Combien l'on en porte d'un geste.
    pub fn combien(&self, g: &Gui, d: &Depot) -> u8 {
        if d.un { 1 } else if g.inp.shift() { u8::MAX } else { self.part.objets() }
    }
    /// `utile` : ce qui sert ici ; le reste ne se montre pas. La ceinture vient d'abord, chaque chose avec sa touche.
    pub fn image(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun, utile: &dyn Fn(&Stack) -> bool, vide: &str) {
        g.plein(r, NUIT);
        g.plein([r[0], r[1], r[2], (g.k * 0.5).max(1.0)], FILET);
        let (l, h) = (g.p(56.0), g.p(16.0));
        for (k, (p, n)) in [(Part::Un, "Un seul"), (Part::Panier, "Un panier"), (Part::Tout, "Tout")].into_iter().enumerate() {
            let q = [r[0] + g.p(4.0), r[1] + g.p(4.0) + k as f32 * (h + g.p(2.0)), l, h];
            if g.bouton(q, &mot(n), if self.part == p { Genre::Choisi } else { Genre::Simple }) {
                self.part = p;
            }
        }
        let zone = [r[0] + l + g.p(10.0), r[1], r[2] - l - g.p(14.0), r[3]];
        let mut l: Vec<(u8, Stack)> = b.inv.iter().enumerate().filter_map(|(k, s)| Some((k as u8, (*s)?))).filter(|x| utile(&x.1)).collect();
        l.sort_by_key(|x| (x.0 >= 9, if x.0 < 9 { x.0 as u32 } else { x.1.id }, x.0));
        if l.is_empty() {
            g.dans(zone, &mot(vide), PALE, true);
            return;
        }
        g.debut(zone);
        let (e, i) = (g.p(25.0), g.p(3.0));
        let place = (((zone[2] + i) / (e + i)) as usize).max(1);
        let rang = place.max(l.len().div_ceil(2));
        let pas = if rang > place { (zone[2] - e) / (rang - 1).max(1) as f32 } else { e + i };
        let haut = if l.len() > rang { g.p(4.0) } else { ((r[3] - e) / 2.0).floor() };
        for (k, (case, st)) in l.iter().enumerate() {
            let q = [(zone[0] + (k % rang) as f32 * pas).floor(), r[1] + haut + (k / rang) as f32 * (e + i), e, e];
            tuile(g, q, SlotRef::Inv(*case), st, c, b, &mut self.main);
            if self.reste.is_some_and(|r| r.refuse(st)) {
                g.rond(q, 5.0, voile(NUIT, 0.62));
            }
            if *case < 9 {
                g.txt(q[0] + g.p(1.5), q[1] + g.k * 0.5, &(case + 1).to_string(), DOUX);
            }
        }
        g.fin();
    }
}

// ---- L'etalage ----

/// Une place de l'etalage : ce qu'elle tient, son milieu, la taille de ce que l'on y pose.
pub struct Place {
    pub de: Option<SlotRef>,
    pub st: Slot,
    pub ou: Vec3,
    pub taille: f32,
    pub pose: Pose,
    /// Ce que l'on y lit quand la main porte quelque chose ; vide : rien.
    pub nom: &'static str,
}
impl Place {
    pub fn neuve(de: SlotRef, st: Slot, ou: Vec3, taille: f32) -> Place {
        Place { de: Some(de), st, ou, taille, pose: Pose::Couchee, nom: "" }
    }
}
/// D'ou l'on regarde : autour de quoi, sur quelle hauteur, d'ou.
pub type Cadre = (Vec3, f32, f32, f32);
/// Une scene, et des choses posees dedans que l'on peut prendre.
#[derive(Default)]
pub struct Etalage {
    /// Un chargement, montre a sa vraie taille ; `un` : c'est une unite que l'on prend, et non tout ce qui lui ressemble.
    pub charge: Option<Charge>,
    pub tas: Tas,
    pub un: bool,
    /// On le regarde seulement : ce que l'on vise se rend, sans rien porter d'ici.
    pub muet: bool,
    /// Ce chargement est celui de son propre sac : ses cases sont celles que l'on porte.
    pub sur_soi: bool,
    regard: Option<Regard>,
    garde: Option<(Vec<(Slot, Vec3)>, usize, u64, Lot)>,
}
/// Ce qui se passe dessus : la place sous la souris, et le point de vue.
pub struct Vu {
    pub place: Option<usize>,
    /// La case de l'unite que l'on vise dans le chargement.
    pub case: Option<u8>,
    pub vp: Mat4,
}
impl Etalage {
    /// De quel cote l'on regarde.
    pub fn lacet(&self, cadre: &Cadre) -> f32 {
        self.regard.as_ref().map_or(cadre.2, |r| r.oeil.lacet)
    }
    /// `cle` change quand le decor change ; `vif` : ce qui bouge a chaque image. `occupe` : la souris sert deja a autre chose.
    #[allow(clippy::too_many_arguments)]
    pub fn image(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun, main: &mut Portee, places: &[Place], cadre: Cadre, cle: u64, decor: &dyn Fn(&mut Meca, &mut Meca, &mut Commun), (mut vif, mut clair): (Meca, Meca), occupe: bool) -> Vu {
        let mut regard = self.regard.take().unwrap_or_else(|| Regard::autour(cadre.0, cadre.1, cadre.2, cadre.3));
        let (vp, vers) = (regard.oeil.vp(r[2], r[3]), -regard.oeil.regard());
        // Le decor et les choses ne se refont que s'ils changent.
        let ici: Vec<(Slot, Vec3)> = places.iter().map(|p| (p.st, p.ou)).collect();
        if self.garde.as_ref().is_none_or(|x| x.0 != ici || x.1 != b.vitrine.tours || x.2 != cle) {
            let (mut d, mut t) = (Meca::default(), Meca::default());
            meca::sol(&mut d.v, &mut t.v, cadre.1 * 1.7, (cadre.1 * 0.62, cadre.1 * 0.42));
            decor(&mut d, &mut t, b);
            for p in places {
                if let Some(st) = &p.st {
                    empiler(&mut d, b, st, p);
                }
            }
            self.garde = Some((ici, b.vitrine.tours, cle, crate::scene::lot((d.v, t.v))));
        }
        let mut lots: Vec<Lot> = self.garde.iter().map(|x| x.3.clone()).collect();
        let charge = self.charge.take();
        let sur_soi = self.sur_soi;
        let case_de = |k: u8| if sur_soi { SlotRef::Inv(k) } else { SlotRef::Cont(k) };
        if let Some(ch) = &charge {
            self.tas.suivre(ch, &mut b.vitrine);
            lots.extend(self.tas.lot.clone());
        }
        let ou = |p: Vec3| crate::scene::a_l_ecran(&vp, r, p);
        let m = g.inp.mouse;
        // Ce qui est sous la souris : le plus pres, a sa taille.
        let mut pres: Option<(f32, usize)> = None;
        let mut points = Vec::with_capacity(places.len());
        for (k, p) in places.iter().enumerate() {
            let q = ou(p.ou + Vec3::Y * p.taille * 0.2);
            let d = q.map_or(0.0, |q| {
                let h = vers.cross(Vec3::Y).normalize_or(Vec3::X);
                ou(p.ou + Vec3::Y * p.taille * 0.2 + h * p.taille * 0.5).map_or(0.0, |a| (a.0 - q.0).hypot(a.1 - q.1)).max(g.p(7.0))
            });
            points.push(q.map(|q| (q, d)));
            if let Some(q) = q {
                let loin = (q.0 - m.0).hypot(q.1 - m.1) / d;
                if loin < 1.25 && pres.is_none_or(|x| loin < x.0) {
                    pres = Some((loin, k));
                }
            }
        }
        let dessus = g.sur(r) && !occupe;
        let vise = pres.map(|x| x.1).filter(|_| dessus);
        let porte = main.tient().is_some();
        // L'unite que l'on vise, et sa place a l'ecran ; celle que l'on apporte, et ou elle ira.
        let mut unite: Option<(u8, Stack, Rect)> = None;
        let mut refus = None;
        if let Some(ch) = &charge {
            let boite = |p: &shared::rangement::Pose| {
                let (h, o) = (Vec3::from(p.boite) * tas::METRE, ch.ou + Vec3::from(p.ou) * tas::METRE);
                let l: Vec<(f32, f32)> = (0..8).filter_map(|k| ou(o + glam::Quat::from_rotation_y(p.tour) * (h * Vec3::new((k & 1) as f32 - 0.5, (k >> 1 & 1) as f32, (k >> 2) as f32 - 0.5)))).collect();
                let (x0, y0) = l.iter().fold((f32::MAX, f32::MAX), |a, q| (a.0.min(q.0), a.1.min(q.1)));
                let (x1, y1) = l.iter().fold((f32::MIN, f32::MIN), |a, q| (a.0.max(q.0), a.1.max(q.1)));
                [x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0)]
            };
            let mut vues = [false; 256];
            for p in self.tas.poses.iter().filter(|p| p.vue && !self.muet) {
                if !std::mem::replace(&mut vues[p.case as usize], true) {
                    c.places.push((case_de(p.case), boite(p)));
                }
            }
            let apporte = main.tient().filter(|x| !matches!(x.0, SlotRef::Cont(k) | SlotRef::Inv(k) if x.0 == case_de(k) && ch.l.get(k as usize).is_some_and(|s| s.is_some_and(|s| s.id != items::LOCKED_SLOT)))).map(|x| *x.1);
            if dessus && vise.is_none() {
                let k = self.tas.viser(ch.ou, regard.oeil.ou, crate::scene::rayon(&regard.oeil, r, m));
                if let Some((p, st)) = k.and_then(|k| self.tas.poses.get(k).copied()).and_then(|p| Some((p, ch.l.get(p.case as usize).copied().flatten()?))) {
                    unite = Some((p.case, if self.un { Stack { n: 1, ..st } } else { st }, boite(&p)));
                    if (!porte || shared::kinchaku::is(st.id)) && !tas::coule(&st) {
                        tas::aretes(&mut vif, ch.ou, &p, meca::uni(BLEU[0], BLEU[1], BLEU[2]).luit(1.0));
                    }
                }
                let sac = unite.is_some_and(|u| shared::kinchaku::is(u.1.id));
                if let Some(st) = apporte.filter(|_| !sac) {
                    match self.tas.essayer(ch, &st) {
                        Ok(p) => {
                            tas::ombre(&mut clair, ch.ou, &p);
                            tas::aretes(&mut vif, ch.ou, &p, meca::uni(JAUNE[0], JAUNE[1], JAUNE[2]).luit(1.0));
                        }
                        Err(x) => refus = Some(tas::dire_le_refus(x, &st, &ch.d)),
                    }
                }
            }
        }
        if let Some((k, p)) = vise.and_then(|k| Some((k, points[k]?))) {
            let pl = &places[k];
            if pl.st.is_some() || porte {
                // Un cerne au sol, sous ce que l'on montre.
                let e = pl.taille * 0.62;
                vif.tour(pl.ou + Vec3::Y * 0.03, Vec3::Y, &[(e, 0.0), (e + 0.22, 0.0)], meca::uni(BLEU[0], BLEU[1], BLEU[2]).luit(1.0));
            }
            if porte && !pl.nom.is_empty() {
                etiquette(g, r, (p.0 .0, p.0 .1 + p.1 + g.p(7.0)), &mot(pl.nom), true);
            }
        }
        crate::scene::vue(g, r, Demande { rect: [0; 4], vp, fond: meca::FOND, lots, vif: std::mem::take(&mut vif.v), vif_clair: std::mem::take(&mut clair.v), dessus: Vec::new() });
        for (k, p) in places.iter().enumerate() {
            let (Some(st), Some((q, d))) = (&p.st, points[k]) else { continue };
            if st.n > 1 {
                let t = st.n.to_string();
                g.txt(q.0 + d * 0.35, q.1 + d * 0.25, &t, TEXTE);
            }
            if let Some(de) = p.de {
                let q = [q.0 - d, q.1 - d, 2.0 * d, 2.0 * d];
                toucher(g, vise == Some(k) && !porte, q, de, st, c, b, main);
            }
        }
        if let Some((case, st, q)) = unite.filter(|_| !porte && !self.muet) {
            toucher(g, true, q, case_de(case), &st, c, b, main);
            c.places.pop();
        }
        if let Some(t) = refus {
            super::etiquette_de(g, r, (m.0, m.1 - g.p(22.0)), &t, voile(ROUGE, 0.92));
        }
        // Une chose portee : ou elle peut aller.
        if porte {
            for (k, _) in places.iter().enumerate().filter(|x| !x.1.nom.is_empty() && x.1.st.is_none()) {
                if let Some((q, d)) = points[k] {
                    anneau(g, q, d * 0.8 + (g.t * 5.0).sin() * g.p(1.0), 1.0, if vise == Some(k) { JAUNE } else { BLEU });
                }
            }
        }
        regard.suivre(g, r, main.libre() && !occupe && unite.is_none() && vise.is_none_or(|k| places[k].st.is_none()));
        (self.regard, self.charge) = (Some(regard), charge);
        Vu { place: vise, case: unite.map(|u| u.0), vp }
    }
}
/// Pose une chose a sa place, en petit tas si l'on en a beaucoup.
fn empiler(d: &mut Meca, b: &mut Commun, st: &Stack, p: &Place) {
    let bloc = shared::blocks::is_block_item(st.id);
    let n = match st.n { 0..=1 => 1, 2..=12 => 2, 13..=40 => 3, _ => 4 };
    let long = if p.taille > 6.0 { longueur(st).min(p.taille) } else { p.taille * if super::chose::longue(st) { 1.15 } else if bloc { 0.62 } else { 0.86 } };
    let un = Stack { n: 1, ..*st };
    let e = long * if bloc { 0.46 } else { 0.24 };
    let ecarts: &[(f32, f32, f32)] = match n {
        1 => &[(0.0, 0.0, 0.0)],
        2 => &[(-0.6, 0.0, 0.15), (0.6, 0.0, -0.1)],
        3 => &[(-0.65, 0.0, 0.3), (0.65, 0.0, 0.2), (0.0, 0.0, -0.75)],
        _ => &[(-0.65, 0.0, 0.3), (0.65, 0.0, 0.2), (0.0, 0.0, -0.75), (0.0, 1.0, -0.05)],
    };
    for (k, (x, y, z)) in ecarts.iter().enumerate() {
        let haut = if bloc { long } else { 0.45 };
        let o = p.ou + Vec3::new(x * e, y * haut, z * e);
        let tour = ((p.ou.x * 3.7 + p.ou.z * 1.9 + k as f32 * 2.1).sin()) * 0.22;
        d.dans(Mat4::from_translation(o) * Mat4::from_rotation_y(if p.taille > 6.0 { 0.0 } else { tour }), |d| poser(&mut b.vitrine, d, &un, p.pose, long, 20.0));
    }
}
/// Ce que l'on vient de lacher va de soi : du sac a la chose, de la chose au sac, d'une place a l'autre ; hors de tout, on le jette.
/// `vue` : le cadre de l'etalage ; `fenetre` : tout l'ecran ouvert.
pub fn deposer(g: &Gui, d: &Depot, n: u8, vue: Rect, fenetre: Rect, vise: Option<&Place>, b: &mut Commun) {
    let m = g.inp.mouse;
    let du_sac = matches!(d.de, SlotRef::Inv(_));
    let vers = vise.and_then(|p| p.de).filter(|v| *v != d.de);
    if d.clic {
        porter(b, d.de, None, n);
    } else if !dedans(m, fenetre) {
        b.envois.push(ClientMsg::ThrowSlot { slot: d.de, all: n > 1 });
    } else if dedans(m, vue) {
        match vers {
            Some(v) => porter(b, d.de, Some(v), n),
            None if du_sac => porter(b, d.de, None, n),
            None => {}
        }
    } else if !du_sac {
        porter(b, d.de, None, n);
    }
}

/// Ce qui se lit d'une chose.
pub fn lignes_de(st: &Stack, c: &Cases) -> Vec<String> {
    lignes(st, c.lecture())
}

impl crate::App {
    /// Donne a l'ecran ouvert tout ce qu'il montre.
    pub(crate) fn montrer_les_cases(&mut self) {
        let Some(mut c) = self.bureau.commun.cases.take() else { return };
        c.cont.clone_from(&self.cont);
        c.creux = self.creux;
        c.craft.clone_from(&self.craft);
        c.armure.clone_from(&self.armor);
        (c.sort, c.gauche, c.sel) = (self.craft_out, self.offhand, self.sel);
        if c.kind == WindowKind::Crafter {
            let modele = self.cont.get(4).copied().flatten().filter(|s| s.id != items::LOCKED_SLOT);
            c.sort = modele.and_then(|m| shared::modeles::de(m.id)).map(|m| Stack::new(m.id, m.n));
        }
        c.offres.clone_from(&self.trades);
        c.titre.clone_from(&self.trade_title);
        (c.niveau, c.xp, c.toro, c.motif) = (self.trade_level, self.trade_xp, self.toro, self.loom_sel);
        c.verrous = self.ext.try_borrow().map(|rt| rt.layout.locked.iter().cloned().collect()).unwrap_or_default();
        c.touches = self.keys.clone();
        if c.titres.len() != self.book_titles.len() {
            c.titres.clone_from(&self.book_titles);
        }
        c.avance = self.adv_tips;
        c.plus = c.survol.map_or(Vec::new(), |r| self.ext_tooltip(r));
        if c.barres.is_empty() && self.mode == shared::rules::CREATIVE {
            c.barres = self.saved_bars();
        }
        (c.op, c.terre) = (self.op_tab(), self.dim == shared::terre::GLOBE);
        c.engin = self.mobs.get(&c.mob).map(|m| m.kind).filter(|k| shared::mobs::vehicle(*k)).unwrap_or(c.engin);
        c.bete = self.mobs.get(&c.mob).map(|m| self.bete_de_l_ecran(m, &c.cont));
        if c.kind == WindowKind::Inventory {
            c.creatif = self.mode == shared::rules::CREATIVE;
            c.libre = self.sac_libre;
            (self.creative_tab, self.creative_search) = (c.onglet, c.recherche.clone());
            if c.creatif {
                c.catalogue = self.creative_items();
            } else {
                (c.finis, c.faisables) = self.a_fabriquer();
            }
        }
        c.places.clear();
        c.survol = None;
        self.bureau.commun.cases = Some(c);
    }
    /// Ce que l'ecran a demande au jeu lui-meme ; et ce qu'il a dessine, pour les extensions.
    pub(crate) fn exaucer(&mut self) {
        let Some(c) = self.bureau.commun.cases.as_mut() else { return };
        *self.ext_slots.borrow_mut() = c.places.iter().map(|(r, q)| (*r, q[0], q[1], q[2].min(q[3]))).collect();
        self.ext_hover.set(self.ext_slots.borrow().iter().copied().find(|x| Some(x.0) == c.survol));
        match c.voeu.take() {
            Some(Voeu::Atelier(ou)) => self.vers_l_atelier(ou),
            Some(Voeu::Finir(f)) => {
                // Le serveur la refait avec les memes places, et la rend si elle tient toujours.
                let pos = [self.pos.x, self.pos.y, self.pos.z].map(|x| x.floor() as i32);
                if let Some(sort) = f.rend.first().map(|s| s.id) {
                    self.net.send(ClientMsg::Ouvrage { pos: self.abs_cell(pos), ordre: shared::ateliers::Ordre::Finir { prend: f.prend, sort } });
                }
            }
            Some(Voeu::Garder(k)) => {
                self.save_bar(k);
                let l = self.saved_bars();
                if let Some(c) = &mut self.bureau.commun.cases {
                    c.barres = l;
                }
            }
            Some(Voeu::Reprendre(k)) => self.load_bar(k),
            None => {}
        }
    }
    fn bete_de_l_ecran(&self, m: &crate::MobView, cont: &[Slot]) -> Bete {
        use shared::mobs as mk;
        let etat = m.state.max(0.0) as i16;
        let mut parures = Vec::new();
        if m.kind == mk::VILLAGER {
            let habitant = shared::betes::habitant(m.skin);
            parures.extend(crate::betes_pays::atours(m.metier, (etat >> 4 & 7) as u8, !habitant));
            if !habitant {
                parures.extend(crate::models::folk_boxes(etat));
            }
        } else if cont.len() >= 2 {
            let la = |k: usize| cont.get(k).copied().flatten();
            let armure = la(1).map_or(0, |_| mk::steed::armor(etat as _));
            parures.extend(crate::models::gear_boxes(m.kind, la(0).is_some(), armure, cont.len() > 2, shared::somekawa::rgb_of(m.tints[1])));
        }
        Bete { modele: crate::models::model_index(m.kind, etat), parures, nom: String::new() }
    }
}

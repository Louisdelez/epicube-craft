//! Ce que l'on a sur soi. On se voit, vetu de ce que l'on porte et tenant ce que l'on tient ; le sac est vide sur une toile, range par
//! familles et pese ; la ceinture a ses neuf passants, un par touche. Tout se prend et se pose a la main. A cote : ce que l'on peut finir
//! de ses mains, l'atelier et la bibliotheque ; en creatif, le catalogue du monde.
use super::cases::{chose, kilos, poids, porter, toucher, tuile, Cases, Depot, Etalage, Place, Portee, Voeu};
use super::chose::{poser, Pose};
use super::meca::{mat, uni, Meca};
use super::{etiquette, Banc, Colonne, Lien};
use crate::bureau::Commun;
use crate::fenetres::{dedans, mot, num, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use glam::{Mat4, Vec3};
use shared::creatif as cr;
use shared::items::{self, Slot, Stack};
use shared::proto::{ClientMsg, SlotRef};

const SAC: Dessin = ["...###...", "..#...#..", ".#######.", "#########", "#########", "###...###", "#########", "#########", ".#######."];

/// Les familles, dans l'ordre ou la main les cherche.
const FAMILLES: [(&str, &[u8]); 6] = [
    ("Outils", &[cr::TOOLS]),
    ("Armes et armures", &[cr::COMBAT]),
    ("Vivres", &[cr::FOOD]),
    ("Matières", &[cr::INGREDIENTS, cr::ELEMENTS, cr::MINERAUX]),
    ("Machines et meubles", &[cr::KARAKURI, cr::FUNCTIONAL, cr::OPERATOR]),
    ("Blocs et nature", &[cr::BUILDING, cr::COLORED, cr::NATURAL, cr::EMA]),
];
fn famille(id: items::Id) -> usize {
    let t = cr::tab_of(id);
    FAMILLES.iter().position(|f| f.1.contains(&t)).unwrap_or(3)
}
/// Les places du corps : ce que c'est, ou c'est, de quel cote en est l'etiquette.
const CORPS: [(SlotRef, &str, Vec3, f32); 6] = [
    (SlotRef::Armor(0), "La tête", Vec3::new(0.0, 33.0, 0.0), -1.0),
    (SlotRef::Armor(1), "Le corps", Vec3::new(0.0, 24.0, 0.0), -1.0),
    (SlotRef::Armor(2), "Les jambes", Vec3::new(0.0, 11.0, 0.0), -1.0),
    (SlotRef::Armor(3), "Les pieds", Vec3::new(0.0, 2.0, 0.0), -1.0),
    (SlotRef::Offhand, "La main gauche", Vec3::new(7.0, 15.0, 1.0), 1.0),
    (SlotRef::Inv(255), "La main droite", Vec3::new(-7.0, 15.0, 1.0), 1.0),
];

#[derive(Default)]
pub struct Ecran {
    etal: Etalage,
    main: Portee,
    cherche: String,
    /// La bourse que l'on a ouverte, et sa vue.
    bourse: Option<u8>,
    sac: Etalage,
    dos: Etalage,
}
/// La premiere place du sac qui prend cette chose : a cote de ses pareilles, ou vide.
fn place(b: &Commun, st: &Stack) -> Option<u8> {
    let libre = |f: &dyn Fn(&Option<Stack>) -> bool| (9..36u8).chain(0..9).find(|k| b.inv.get(*k as usize).is_some_and(f));
    libre(&|s| s.is_some_and(|s| items::same(&s, st) && s.n < items::max_stack(s.id))).or_else(|| libre(&|s| s.is_none()))
}
fn dans_le_sac(b: &Commun) -> Option<u8> {
    (9..36u8).find(|k| b.inv.get(*k as usize).is_some_and(|s| s.is_none()))
}
/// En creatif : une chose du catalogue, posee la.
fn donner(b: &mut Commun, st: Stack, ou: SlotRef) {
    b.envois.push(ClientMsg::CreativeCursor { stack: Some(st) });
    b.envois.push(ClientMsg::Click { slot: ou, right: false, shift: false });
    b.envois.push(ClientMsg::CreativeCursor { stack: None });
}
fn effacer(b: &mut Commun, de: SlotRef) {
    b.envois.push(ClientMsg::Click { slot: de, right: false, shift: false });
    b.envois.push(ClientMsg::CreativeCursor { stack: None });
}

impl Banc for Ecran {
    fn nom(&self) -> String {
        mot("Mes affaires")
    }
    fn icone(&self) -> &'static Dessin {
        &SAC
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        let hc = g.p(48.0);
        let large = if c.creatif { g.p(214.0) } else { g.p(Colonne::LARGE) }.min(r[2] * 0.40);
        let droite = [r[0] + r[2] - large, r[1], large, r[3] - hc];
        let gauche = [r[0], r[1], ((r[2] - large) * 0.44).floor(), r[3] - hc];
        let sac = [gauche[0] + gauche[2], r[1], r[2] - large - gauche[2], r[3] - hc];
        let ceinture = [r[0], r[1] + r[3] - hc, r[2], hc];

        let sol = self.soi(g, gauche, &mut c, b);
        let bourse = if c.creatif || c.libre { self.sac(g, sac, &mut c, b) } else { self.dos(g, sac, &mut c, b) };
        let passant = self.ceinture(g, ceinture, &mut c, b);
        g.plein(droite, FOND);
        g.plein([droite[0], droite[1], (g.k * 0.5).max(1.0), droite[3]], FILET);
        if c.creatif { self.catalogue(g, droite, &mut c, b) } else { faire(g, droite, &mut c) }

        // Ce que la main vient de lacher.
        if let Some(d) = self.main.suivre(g) {
            let m = g.inp.mouse;
            let neuf = d.de == SlotRef::CraftOut;
            let n = if d.un { 1 } else { u8::MAX };
            let st = if d.un { Stack { n: 1, ..d.st } } else { d.st };
            let vers = if dedans(m, ceinture) { passant.map(SlotRef::Inv) } else if dedans(m, gauche) { corps(&d, &sol) } else if dedans(m, sac) { bourse.map(SlotRef::Inv) } else { None };
            let vers = vers.filter(|v| *v != d.de && !c.verrou(*v));
            match vers {
                _ if d.clic && d.un && shared::kinchaku::is(d.st.id) => {
                    if let SlotRef::Inv(k) = d.de {
                        self.bourse = if self.bourse == Some(k) { None } else { Some(k) };
                    }
                }
                _ if neuf => {
                    let ou = match vers {
                        Some(v) => Some(v),
                        None if d.clic || dedans(m, sac) || dedans(m, gauche) || dedans(m, ceinture) => place(b, &st).map(SlotRef::Inv),
                        None => None,
                    };
                    if let Some(v) = ou {
                        donner(b, st, v);
                    }
                }
                Some(v) => porter(b, d.de, Some(v), n),
                None if d.clic => porter(b, d.de, None, n),
                None if dedans(m, gauche) && sol.1 || !dedans(m, r) => b.envois.push(ClientMsg::ThrowSlot { slot: d.de, all: !d.un }),
                None if dedans(m, droite) && c.creatif => effacer(b, d.de),
                // De la ceinture ou du corps, au sac.
                None if dedans(m, sac) && matches!(d.de, SlotRef::Inv(0..=8)) && !c.creatif => porter(b, d.de, None, n),
                None if dedans(m, sac) && !matches!(d.de, SlotRef::Inv(9..=35)) => match dans_le_sac(b) {
                    Some(k) => porter(b, d.de, Some(SlotRef::Inv(k)), n),
                    None => porter(b, d.de, None, n),
                },
                None => {}
            }
        }
        b.cases = Some(c);
    }
}
/// Ou va ce que l'on lache sur soi : a la place que l'on vise, sinon la ou cela se porte.
fn corps(d: &Depot, sol: &(Option<usize>, bool)) -> Option<SlotRef> {
    if sol.1 {
        return None;
    }
    let va = items::armor_slot_of(d.st.id);
    match (sol.0, va) {
        (_, Some(k)) => Some(SlotRef::Armor(k)),
        (Some(4), None) => Some(SlotRef::Offhand),
        _ => None,
    }
}

impl Ecran {
    /// Soi. Rend la place visee, et si c'est le sol.
    fn soi(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun) -> (Option<usize>, bool) {
        let porte = self.main.tient().map(|(de, st)| (de, *st));
        let va = porte.map(|(_, st)| items::armor_slot_of(st.id));
        let mut places: Vec<Place> = CORPS.iter().enumerate().take(5).map(|(k, (de, nom, ou, _))| {
            let ici = match va { Some(Some(a)) => *de == SlotRef::Armor(a), Some(None) => k == 4, None => false };
            Place { de: Some(*de), st: None, ou: *ou, taille: if k < 4 { 10.0 } else { 6.0 }, pose: Pose::Couchee, nom: if ici { nom } else { "" } }
        }).collect();
        places.push(Place { de: None, st: None, ou: Vec3::new(13.0, 0.2, 8.0), taille: 8.0, pose: Pose::Couchee, nom: if porte.is_some_and(|p| p.0 != SlotRef::CraftOut) { "Par terre" } else { "" } });
        let mut vif = Meca::default();
        if let Some(m) = b.vitrine.bete(crate::models::PLAYER) {
            // Il respire, et ses bras se balancent a peine.
            let pas = (g.t * 1.7).sin() * 0.14;
            vif.dans(Mat4::from_scale(Vec3::splat(20.0)), |d| {
                d.corps(&m, pas);
                let porte = [0, 1, 2, 3].map(|k| c.armure.get(k).copied().flatten());
                crate::gear_boxes(pas, false, porte.map(|s| s.map_or(0, |s| s.id)), porte.map(shared::makie::code), porte.map(shared::somekawa::code), &mut |o, q, h, rgb| {
                    let c = rgb.map(|v| v as f32 / 255.0);
                    d.pave(o, q, h, None, uni(c[0], c[1], c[2]));
                });
            });
            let droite = b.inv.get(c.sel).copied().flatten();
            for (st, x) in [(droite, -1.0), (c.gauche, 1.0)] {
                if let Some(st) = st {
                    let long = if super::chose::longue(&st) { 15.0 } else { 5.5 };
                    vif.dans(Mat4::from_translation(Vec3::new(x * 7.4, 14.6, 3.0)) * Mat4::from_rotation_x(-0.5 + pas * x * 0.3), |d| {
                        poser(&mut b.vitrine, d, &Stack { n: 1, ..st }, Pose::Debout, long, 20.0);
                    });
                }
            }
        }
        g.debut(r);
        let vu = self.etal.image(g, r, c, b, &mut self.main, &places, (Vec3::new(-2.6, 18.0, 0.0), 60.0, 0.30, -0.13), 0, &|d, _, _| {
            // Un tapis de sol.
            d.boite([-12.0, 0.0, -9.0], [12.0, 0.35, 9.0], mat("laine").teinte(0.42, 0.48, 0.60));
            d.boite([-12.0, 0.35, -9.0], [12.0, 0.42, -8.2], mat("laine").teinte(0.80, 0.68, 0.36));
            d.boite([-12.0, 0.35, 8.2], [12.0, 0.42, 9.0], mat("laine").teinte(0.80, 0.68, 0.36));
        }, (vif, Meca::default()), false);
        // Ce que l'on porte se lit a cote, et s'ote d'un clic.
        let mut tenu = Vec::new();
        for (k, (de, nom, ou, cote)) in CORPS.iter().enumerate() {
            let (de, st) = match de {
                SlotRef::Armor(i) => (*de, c.armure.get(*i as usize).copied().flatten()),
                SlotRef::Offhand => (*de, c.gauche),
                _ => (SlotRef::Inv(c.sel as u8), b.inv.get(c.sel).copied().flatten()),
            };
            if let (Some(st), Some(p)) = (st, crate::scene::a_l_ecran(&vu.vp, r, *ou)) {
                tenu.push((k, de, *nom, st, p, *cote));
            }
        }
        for (k, de, nom, st, p, cote) in tenu {
            let (l, h) = ((r[2] * 0.36).min(g.p(if cote < 0.0 { 122.0 } else { 96.0 })), g.p(22.0));
            let x = if cote < 0.0 { r[0] + g.p(5.0) } else { r[0] + r[2] - l - g.p(5.0) };
            let y = (p.1 - h / 2.0 + if k == 5 { g.p(26.0) } else { 0.0 }).min(r[1] + r[3] - h - g.p(4.0)).max(r[1] + g.p(4.0));
            let q = [x.floor(), y.floor(), l, h];
            let bord = if cote < 0.0 { q[0] + l } else { q[0] };
            let e = (g.k * 0.5).max(1.0);
            g.ui.quad4([[bord, y + h / 2.0 - e], [p.0, p.1 - e], [p.0, p.1 + e], [bord, y + h / 2.0 + e]], [crate::ui::Ui::white(); 4], [voile(DOUX, 0.5); 4]);
            let sur = g.sur(q);
            g.rond(q, 5.0, if sur { SURVOL } else { voile(PANNEAU, 0.92) });
            chose(g, [q[0], q[1], h, h], &st);
            g.dans([q[0] + h, q[1] + g.k, l - h - g.p(2.0), h / 2.0], &mot(nom), PALE, false);
            g.dans([q[0] + h, q[1] + h / 2.0 - g.k, l - h - g.p(2.0), h / 2.0], &crate::kinchaku::label(&st), TEXTE, false);
            let max = items::max_dur(st.id);
            if max > 0 && st.dur < max {
                let part = st.dur as f32 / max as f32;
                g.plein([q[0] + h, q[1] + h - g.p(2.0), (l - h - g.p(5.0)) * part, g.k], if part > 0.3 { VERT } else { ORANGE });
            }
            toucher(g, sur, q, de, &st, c, b, &mut self.main);
        }
        g.fin();
        (vu.place, vu.place == Some(5))
    }

    /// Son sac a dos, ouvert, a sa vraie taille ; dessous, ce qu'il tient, du plus lourd au plus leger. Rend la bourse que l'on vise.
    fn dos(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun) -> Option<u8> {
        use shared::{portage as pt, rangement as rg};
        g.plein(r, FOND);
        g.plein([r[0], r[1], (g.k * 0.5).max(1.0), r[3]], FILET);
        let (x, l) = (r[0] + g.p(8.0), r[2] - g.p(15.0));
        let mut y = r[1] + g.p(6.0);
        // Ce que pese le tout, et ce que pese le sac.
        let mut l_: Vec<Slot> = b.inv.iter().copied().take(pt::CASES).collect();
        let tout = pt::kilos(&l_) + pt::kilos(&[c.gauche]);
        l_.iter_mut().take(pt::PASSANTS).for_each(|s| *s = None);
        let (kg, v) = (rg::kilos(&l_), rg::litres(&l_));
        let d = rg::SAC_A_DOS;
        let demi = (l - g.p(10.0)) / 2.0;
        let sur = |a: f64, b: f64| format!("{} / {}", poids(a).replace('—', "0"), poids(b));
        super::coffre::jauge(g, [x, y, demi, g.p(14.0)], "Sur toi", &sur(tout, pt::TOTAL), tout / pt::TOTAL);
        super::coffre::jauge(g, [x + demi + g.p(10.0), y, demi, g.p(14.0)], "Dans le sac", &sur(kg, d.charge), (kg / d.charge).max(v / d.litres()));
        y += g.p(19.0);
        let reste = r[1] + r[3] - y;
        let ouverte = self.bourse.and_then(|k| b.inv.get(k as usize).copied().flatten().filter(|s| shared::kinchaku::is(s.id)).map(|s| (k, s)));
        if ouverte.is_none() {
            self.bourse = None;
        }
        let vue = [r[0] + g.k, y, r[2] - g.k, (reste * if ouverte.is_some() { 0.46 } else { 0.62 }).floor()];
        g.debut(vue);
        let vise = super::coffre::sac_a_dos(g, vue, &mut self.dos, l_.clone(), c, b, &mut self.main);
        if l_.iter().all(|s| s.is_none()) && self.main.libre() {
            super::conseiller(g, vue, &mot("Ton sac est vide."), DOUX);
        }
        g.fin();
        y = vue[1] + vue[3] + g.p(3.0);
        let mut sur_bourse = vise.filter(|k| b.inv.get(*k as usize).is_some_and(|s| s.is_some_and(|s| shared::kinchaku::is(s.id))));
        if let Some((k, s)) = ouverte {
            // La bourse que l'on a ouverte, a cote du sac d'ou elle vient.
            let q = [x - g.p(3.0), y, l + g.p(6.0), (reste * 0.28).floor()];
            g.rond(q, 5.0, CREUX);
            self.bourse(g, q, k, s, c, b);
            y += q[3] + g.p(3.0);
        }
        // La liste : on y prend aussi.
        let liste = super::coffre::inventaire(&l_);
        let zone = [x, y, l + g.p(5.0), (r[1] + r[3] - y).max(0.0)];
        let h = g.p(15.0);
        g.debut(zone);
        let defile = g.defiler(num("sac a dos", 1), zone, liste.len() as f32 * h);
        for (k, (case, st, n, kg)) in liste.iter().enumerate() {
            let q = [zone[0], zone[1] + k as f32 * h - defile, zone[2] - g.p(5.0), h - g.p(1.0)];
            if q[1] + q[3] < zone[1] || q[1] > zone[1] + zone[3] {
                continue;
            }
            let sur = g.sur(q);
            if sur {
                g.rond(q, 3.0, SURVOL);
            }
            if shared::kinchaku::is(st.id) && dedans(g.inp.mouse, q) {
                sur_bourse = Some(*case);
            }
            super::coffre::ligne(g, q, st, *n, *kg);
            toucher(g, sur, q, SlotRef::Inv(*case), st, c, b, &mut self.main);
        }
        g.fin();
        sur_bourse
    }
    /// Une bourse ouverte, a sa vraie taille, et dedans chaque chose a la sienne : un clic en sort une.
    fn bourse(&mut self, g: &mut Gui, q: Rect, k: u8, sac: Stack, c: &mut Cases, b: &mut Commun) {
        let dedans_ = crate::kinchaku::bag(&sac);
        let slots: Vec<Slot> = dedans_.iter().map(|s| Some(*s)).collect();
        let vu = super::coffre::sac_ouvert(g, q, &mut self.sac, sac.id, slots, c, b, &mut self.main);
        if let Some(n) = vu {
            g.aide(num("bourse", n as usize), q, &crate::kinchaku::label(&dedans_[n as usize]));
            if g.inp.lmb_click {
                if let Some(v) = dans_le_sac(b) {
                    let slot = SlotRef::Inv(k);
                    b.envois.push(ClientMsg::BagPick { slot, index: n as i16 });
                    b.envois.push(ClientMsg::Click { slot, right: true, shift: false });
                    b.envois.push(ClientMsg::Click { slot: SlotRef::Inv(v), right: false, shift: false });
                }
            }
        }
    }

    /// Le sac du createur, sans fond : par familles. Rend la bourse sur laquelle est la souris.
    fn sac(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun) -> Option<u8> {
        g.plein(r, FOND);
        g.plein([r[0], r[1], (g.k * 0.5).max(1.0), r[3]], FILET);
        let (x, l) = (r[0] + g.p(8.0), r[2] - g.p(14.0));
        let mut y = r[1] + g.p(6.0);
        let tout: f64 = b.inv.iter().flatten().chain(c.armure.iter().flatten()).chain(&c.gauche).map(kilos).sum();
        g.ui.plat(x, y, 2.0 * g.k, 1, &poids(tout), TEXTE);
        let q = [x + l - (l * 0.5).min(g.p(96.0)), y + g.k, (l * 0.5).min(g.p(96.0)), g.p(13.0)];
        g.champ(num("chercher dans le sac", 0), q, &mut self.cherche, &mot("Chercher"), 40);
        y += g.p(21.0);
        let cle = shared::commands::plain(&self.cherche).to_lowercase();
        let va = |st: &Stack| cle.is_empty() || shared::commands::plain(&crate::kinchaku::label(st)).to_lowercase().contains(&cle);
        let mut l_: Vec<(usize, u8, Stack)> = b.inv.iter().enumerate().skip(9).take(27).filter_map(|(k, s)| Some((k as u8, (*s)?))).filter(|x| va(&x.1)).map(|(k, s)| (famille(s.id), k, s)).collect();
        l_.sort_by_key(|x| (x.0, x.2.id, x.1));
        let zone = [x, y, l, r[1] + r[3] - y];
        let (i, titre) = (g.p(3.0), g.p(12.0));
        // Une bourse ouverte montre ce qu'elle tient, juste sous elle.
        let ouverte = self.bourse.and_then(|k| b.inv.get(k as usize).copied().flatten().filter(|s| shared::kinchaku::is(s.id)).map(|s| (k, s)));
        if ouverte.is_none() {
            self.bourse = None;
        }
        let vue_sac = g.p(118.0).min(zone[3] * 0.62);
        // Les choses se montrent aussi grandes que le sac le permet.
        let mesure = |e: f32| {
            let col = (((l - g.p(5.0) + i) / (e + i)) as usize).max(1);
            let haut: f32 = (0..FAMILLES.len()).map(|f| l_.iter().filter(|x| x.0 == f).count()).filter(|n| *n > 0).map(|n| titre + n.div_ceil(col) as f32 * (e + i) + g.p(4.0)).sum::<f32>()
                + if ouverte.is_some() { titre + vue_sac + g.p(6.0) } else { 0.0 };
            (e, col, haut)
        };
        let (e, col, haut) = [44.0, 38.0, 32.0].into_iter().map(|e| mesure(g.p(e))).find(|m| m.2 < zone[3] - g.p(4.0)).unwrap_or_else(|| mesure(g.p(26.0)));
        g.debut(zone);
        let mut y = zone[1] - g.defiler(num("sac", 0), zone, haut);
        let mut sur_bourse = None;
        if let Some((k, sac)) = &ouverte {
            // Son sac ouvert, a sa vraie taille, et dedans chaque chose a la sienne.
            let q = [x - g.p(3.0), y + titre, l - g.p(2.0), vue_sac];
            g.rond([q[0], y, q[2], titre + vue_sac + g.p(3.0)], 5.0, CREUX);
            g.dans([x, y, l, titre], &mot("Dans la bourse"), DOUX, false);
            self.bourse(g, q, *k, *sac, c, b);
            y += titre + vue_sac + g.p(6.0);
        }
        for (f, (nom, _)) in FAMILLES.iter().enumerate() {
            let ici: Vec<(u8, Stack)> = l_.iter().filter(|x| x.0 == f).map(|x| (x.1, x.2)).collect();
            if ici.is_empty() {
                continue;
            }
            let t = poids(ici.iter().map(|x| kilos(&x.1)).sum());
            g.dans([x, y, l, titre], &mot(nom), DOUX, false);
            let lt = g.large(&t);
            g.dans([x + l - lt - g.p(6.0), y, lt + g.k, titre], &t, PALE, false);
            y += titre;
            for (n, (k, st)) in ici.iter().enumerate() {
                let q = [(x + (n % col) as f32 * (e + i)).floor(), y + (n / col) as f32 * (e + i), e, e];
                if shared::kinchaku::is(st.id) && dedans(g.inp.mouse, q) {
                    sur_bourse = Some(*k);
                }
                tuile(g, q, SlotRef::Inv(*k), st, c, b, &mut self.main);
            }
            y += ici.len().div_ceil(col) as f32 * (e + i) + g.p(4.0);
        }
        if l_.is_empty() {
            g.dans([zone[0], zone[1], zone[2], g.p(40.0)], &mot(if cle.is_empty() { "Ton sac est vide." } else { "Rien de ce nom." }), PALE, true);
        }
        g.fin();
        sur_bourse
    }

    /// La ceinture et ses neuf passants. Rend celui sur lequel est la souris.
    fn ceinture(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun) -> Option<u8> {
        const CUIR: [f32; 4] = [0.29, 0.18, 0.11, 1.0];
        const OMBRE: [f32; 4] = [0.20, 0.12, 0.07, 1.0];
        const FIL: [f32; 4] = [0.72, 0.56, 0.34, 0.65];
        g.plein(r, NUIT);
        let (h, y) = (g.p(24.0), r[1] + (r[3] - g.p(24.0)) / 2.0);
        g.plein([r[0], y, r[2], h], CUIR);
        g.plein([r[0], y + h - g.p(1.5), r[2], g.p(1.5)], OMBRE);
        // Ses deux piqures.
        let pas = g.p(6.0);
        for k in 0..(r[2] / pas) as usize {
            for yy in [y + g.p(2.0), y + h - g.p(4.0)] {
                g.plein([r[0] + k as f32 * pas, yy, pas * 0.55, g.k.max(1.0)], FIL);
            }
        }
        let e = g.p(34.0);
        let i = ((r[2] - g.p(24.0) - 9.0 * e) / 8.0).clamp(g.p(2.0), g.p(12.0));
        let e = e.min((r[2] - 8.0 * i - g.p(8.0)) / 9.0).floor();
        let x0 = r[0] + ((r[2] - 9.0 * e - 8.0 * i) / 2.0).floor();
        let mut ici = None;
        for k in 0..9u8 {
            let q = [(x0 + k as f32 * (e + i)).floor(), (r[1] + (r[3] - e) / 2.0).floor(), e, e];
            let devant = k as usize == c.sel;
            g.rond([q[0] - g.k, q[1] - g.k, e + 2.0 * g.k, e + 2.0 * g.k], 6.0, if devant { JAUNE } else { OMBRE });
            if dedans(g.inp.mouse, q) {
                ici = Some(k);
            }
            match b.inv.get(k as usize).copied().flatten() {
                Some(st) => tuile(g, q, SlotRef::Inv(k), &st, c, b, &mut self.main),
                None => {
                    let vise = self.main.tient().is_some() && dedans(g.inp.mouse, q);
                    g.rond(q, 5.0, if vise { NUANCE } else { [0.16, 0.10, 0.06, 1.0] });
                }
            }
            g.txt(q[0] + g.p(2.0), q[1] + g.k, &(k + 1).to_string(), if devant { JAUNE } else { DOUX });
        }
        ici
    }

    /// Le catalogue du monde, en creatif : on y prend ce que l'on veut, ce que l'on y rapporte disparait.
    fn catalogue(&mut self, g: &mut Gui, r: Rect, c: &mut Cases, b: &mut Commun) {
        let (x, l) = (r[0] + g.p(7.0), r[2] - g.p(12.0));
        let mut y = r[1] + g.p(6.0);
        let q = [x, y, l, g.p(14.0)];
        let avant = c.recherche.clone();
        g.champ(num("catalogue", 0), q, &mut c.recherche, &mot("Chercher dans tout le jeu"), 50);
        if c.recherche != avant {
            c.onglet = cr::SEARCH;
        }
        y += g.p(18.0);
        // Les rayons.
        let n = if c.op { cr::TABS.len() } else { cr::TABS.len() - 1 };
        let (e, i) = (g.p(18.0), g.p(2.0));
        let col = (((l + i) / (e + i)) as usize).max(1);
        for (k, t) in (0..cr::TABS.len() as u8).filter(|t| c.op || *t != cr::OPERATOR).enumerate() {
            let q = [x + (k % col) as f32 * (e + i), y + (k / col) as f32 * (e + i), e, e];
            g.rond(q, 4.0, if t == c.onglet { NUANCE } else if g.sur(q) { SURVOL } else { PANNEAU });
            chose(g, q, &Stack::new(cr::icon(t), 1));
            g.aide(num("rayon", k), q, &crate::redire(cr::TABS[t as usize].to_string()));
            if g.clic(q) {
                c.onglet = t;
                g.mem.focus = 0;
            }
        }
        y += n.div_ceil(col) as f32 * (e + i) + g.p(2.0);
        g.dans([x, y, l, g.p(11.0)], &crate::redire(cr::TABS[c.onglet as usize % cr::TABS.len()].to_string()), DOUX, false);
        y += g.p(12.0);
        let zone = [x, y, l + g.p(3.0), r[1] + r[3] - y - g.p(3.0)];
        let porte = self.main.tient().is_some_and(|p| p.0 != SlotRef::CraftOut);
        g.debut(zone);
        if c.onglet == cr::BARS {
            // Les ceintures gardees : chacune se reprend, ou se remplace par celle que l'on a.
            let h = g.p(36.0);
            let barres = std::mem::take(&mut c.barres);
            let d = g.defiler(num("barres", 0), zone, barres.len() as f32 * h);
            for (k, barre) in barres.iter().enumerate() {
                let q = [x, y + k as f32 * h - d, l - g.p(4.0), h - g.p(3.0)];
                g.rond(q, 5.0, PANNEAU);
                let e = (q[2] - g.p(6.0)) / 9.0;
                for (j, st) in barre.iter().enumerate() {
                    if let Some(st) = st {
                        g.ui.item(q[0] + g.p(3.0) + j as f32 * e, q[1] + g.p(2.0), e.min(g.p(15.0)), st);
                    }
                }
                let m = (q[2] - g.p(9.0)) / 2.0;
                let yb = q[1] + g.p(18.0);
                let vide = barre.iter().all(|s| s.is_none());
                if g.bouton([q[0] + g.p(3.0), yb, m, g.p(13.0)], &mot("Reprendre"), if vide { Genre::Eteint } else { Genre::Simple }) {
                    c.voeu = Some(Voeu::Reprendre(k));
                }
                if g.bouton([q[0] + g.p(6.0) + m, yb, m, g.p(13.0)], &mot("Garder la mienne"), Genre::Simple) {
                    c.voeu = Some(Voeu::Garder(k));
                }
            }
            c.barres = barres;
        } else {
            let (e, i) = (g.p(23.0), g.p(2.0));
            let col = (((l - g.p(5.0) + i) / (e + i)) as usize).max(1);
            let d = g.defiler(num("catalogue", 1 + c.onglet as usize), zone, c.catalogue.len().div_ceil(col) as f32 * (e + i));
            let de = (d / (e + i)) as usize * col;
            let rangs = (zone[3] / (e + i)) as usize + 2;
            let l_: Vec<(usize, items::Id)> = c.catalogue.iter().copied().enumerate().skip(de).take(rangs * col).collect();
            for (k, id) in l_ {
                let q = [(x + (k % col) as f32 * (e + i)).floor(), y + (k / col) as f32 * (e + i) - d, e, e];
                let st = Stack::new(id, items::max_stack(id));
                let sur = g.sur(q);
                if sur {
                    g.rond(q, 4.0, SURVOL);
                }
                chose(g, q, &Stack::new(id, 1));
                if sur {
                    self.main.offrir(g, q, &st, c);
                    if g.inp.mmb_click {
                        donner(b, st, SlotRef::Inv(c.sel as u8));
                    }
                }
            }
            if c.catalogue.is_empty() {
                g.dans([zone[0], zone[1], zone[2], g.p(30.0)], &mot("Rien de ce nom."), PALE, true);
            }
        }
        g.fin();
        if porte && g.sur(r) {
            etiquette(g, r, (g.inp.mouse.0, g.inp.mouse.1 - g.p(20.0)), &mot("Faire disparaître"), true);
        }
    }
}
/// Ce que l'on peut faire de ses mains, et par ou l'on va fabriquer.
fn faire(g: &mut Gui, r: Rect, c: &mut Cases) {
    let mut o = Colonne { x: r[0] + g.p(8.0), y: r[1] + g.p(6.0), w: r[2] - g.p(16.0), bas: r[1] + r[3] - g.p(6.0) };
    if o.pied(g, "Atelier", Genre::Fort) {
        c.voeu = Some(Voeu::Atelier(None));
    }
    if o.pied(g, "Bibliothèque", Genre::Simple) {
        c.voeu = Some(Voeu::Atelier(Some(None)));
    }
    let (e, i) = (g.p(24.0), g.p(3.0));
    let col = (((o.w + i) / (e + i)) as usize).max(1);
    let titre = g.p(12.0);
    if !c.finis.is_empty() {
        g.dans([o.x, o.y, o.w, titre], &mot("À finir de tes mains"), DOUX, false);
        o.y += titre;
        let n = c.finis.len().min(3 * col);
        for k in 0..n {
            let q = [(o.x + (k % col) as f32 * (e + i)).floor(), o.y + (k / col) as f32 * (e + i), e, e];
            let Some(st) = c.finis[k].rend.first().copied() else { continue };
            g.rond(q, 5.0, if g.sur(q) { SURVOL } else { PANNEAU });
            chose(g, q, &st);
            g.aide(num("finir", k), q, &format!("{} : {}", mot(c.finis[k].geste), crate::kinchaku::label(&st)));
            if g.clic(q) {
                c.voeu = Some(Voeu::Finir(c.finis[k].clone()));
            }
        }
        o.y += n.div_ceil(col) as f32 * (e + i) + g.p(6.0);
    }
    if c.faisables.is_empty() {
        for l in crate::atelier::couper(&mot("Rien à construire avec ce que tu portes : ramasse, creuse, coupe."), o.w, g.k) {
            g.txt(o.x, o.y, &l, PALE);
            o.y += g.p(10.0);
        }
        return;
    }
    g.dans([o.x, o.y, o.w, titre], &mot("Tu as de quoi construire"), DOUX, false);
    o.y += titre;
    let zone = [o.x, o.y, o.w + g.p(4.0), (o.bas - o.y - g.p(3.0)).max(0.0)];
    g.debut(zone);
    let d = g.defiler(num("faisables", 0), zone, c.faisables.len().div_ceil(col) as f32 * (e + i));
    let de = (d / (e + i)) as usize * col;
    let mut choisi = None;
    for (k, id) in c.faisables.iter().enumerate().skip(de).take(((zone[3] / (e + i)) as usize + 2) * col) {
        let q = [(o.x + (k % col) as f32 * (e + i)).floor(), o.y + (k / col) as f32 * (e + i) - d, e, e];
        g.rond(q, 5.0, if g.sur(q) { SURVOL } else { PANNEAU });
        chose(g, q, &Stack::new(*id, 1));
        g.aide(num("faisable", k), q, &items::name(*id));
        if g.clic(q) {
            choisi = Some(*id);
        }
    }
    g.fin();
    if let Some(id) = choisi {
        c.voeu = Some(Voeu::Atelier(Some(Some(id))));
    }
}
#[cfg(test)]
pub fn essais() -> Vec<Cases> {
    use shared::proto::WindowKind;
    [false, true].into_iter().map(|creatif| {
        let mut c = Cases::neuves(WindowKind::Inventory, 0, 0);
        c.creatif = creatif;
        c.armure = (0..4).map(|k| Some(Stack::new(items::armor_id(k, 2), 1))).collect();
        c.gauche = Some(Stack::new(items::SHIELD, 1));
        c.catalogue = cr::catalogue().iter().filter(|o| o.onglet == cr::TOOLS).map(|o| o.id).collect();
        c.barres = vec![[Some(Stack::new(items::APPLE, 3)); 9], [None; 9]];
        c.faisables = c.catalogue.iter().take(60).copied().collect();
        c.finis = vec![shared::finitions::Finition { geste: "Réparer", prend: vec![(3, 1)], rend: vec![Stack::new(items::SHIELD, 1)] }];
        c.op = true;
        c
    }).collect()
}

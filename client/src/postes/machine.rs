//! Les machines d'atelier : on voit la vraie, avec ce qu'elle tient et ce qu'elle rend (`scenes`). Une manivelle se tourne a la souris,
//! en rond ; un foyer se garnit, s'allume et se regle a sa prise d'air ; un levier a son poids que l'on pousse ; un sechoir n'a que le
//! vent et le soleil.
use super::meca::{self, FOND as NUIT_3D};
use super::scenes::{dessiner, Scene};
use super::{anneau, chaleur, degres, duree, etiquette, Banc, Colonne, Lache, Lien, Main, Regard, Sac, Volee};
use crate::bureau::Commun;
use crate::fenetres::{mot, mots, num, Coul, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use crate::vues::Demande;
use glam::{Mat4, Vec3};
use shared::apport::*;
use shared::blocks::YAKUEN;
use shared::items::{self, Stack};
use shared::postes::{self as po, Geste, Machine, Part, Poste};
use shared::usa::machines as ma;
use std::collections::VecDeque;
use std::f32::consts::TAU;

const ROUE: Dessin = ["...#.#...", ".#######.", ".##...##.", "##.....##", ".#..#..#.", "##.....##", ".##...##.", ".#######.", "...#.#..."];

#[derive(Default)]
pub struct Ecran {
    regard: Option<Regard>,
    sac: Sac,
    main: Main,
    volee: Volee,
    passe: VecDeque<f32>,
    note: f32,
    titre: String,
    bloc: Option<shared::blocks::B>,
}

/// Ou va cette chose.
fn cible(e: &Machine, st: &Stack) -> Option<u16> {
    if e.bloc == YAKUEN {
        use shared::potion as pot;
        if pot::is_ingredient(st.id) || pot::is_bottle(st.id) && pot::of(st).is_some() {
            return Some(po::DEDANS);
        }
    } else if shared::ro::donne(e.bloc, st.id).is_some() {
        return Some(po::DEDANS);
    }
    (e.feu.is_some() && shared::lots::se_jette(st, false).is_some_and(|x| ma::vaut_charbon(&x.1) > 0.2)).then_some(po::FOYER)
}
/// De quoi la voir en entier : le milieu, sa hauteur a l'ecran, le regard.
fn cadrage(b: shared::blocks::B) -> (Vec3, f32, f32, f32) {
    match b {
        PRESSE_POMMES => (Vec3::new(0.0, 12.0, 2.0), 34.0, 0.45, -0.30),
        MOULIN_MAIS => (Vec3::new(0.0, 7.5, 3.0), 26.0, 0.5, -0.45),
        BROYEUR => (Vec3::new(1.5, 8.5, 2.0), 27.0, 0.42, -0.42),
        CONCHE => (Vec3::new(1.5, 6.5, 0.0), 30.0, 0.75, -0.42),
        MACHINE_COUDRE => (Vec3::new(0.5, 12.5, 0.0), 26.0, 0.30, -0.26),
        DERRICK => (Vec3::new(3.5, 9.0, 1.0), 33.0, 0.95, -0.24),
        PRESSE_FROMAGE => (Vec3::new(4.5, 9.0, 2.0), 32.0, 0.22, -0.24),
        SECHOIR => (Vec3::new(0.0, 10.5, 1.0), 29.0, 0.32, -0.20),
        EVAPORATEUR => (Vec3::new(1.5, 9.0, 0.0), 34.0, 0.38, -0.42),
        FUMOIR => (Vec3::new(3.0, 11.0, 0.0), 35.0, 0.30, -0.22),
        CHAUDRON_CUIVRE => (Vec3::new(1.0, 11.0, 0.0), 32.0, 0.35, -0.34),
        TORREFACTEUR => (Vec3::new(2.0, 10.5, 0.0), 32.0, 0.34, -0.26),
        YAKUEN => (Vec3::new(5.5, 11.0, 0.0), 32.0, 0.12, -0.24),
        FRITEUSE => (Vec3::new(1.5, 10.0, 0.0), 31.0, 0.35, -0.42),
        _ => (Vec3::new(2.0, 11.0, 0.0), 34.0, 0.35, -0.36),
    }
}

/// Ce qu'il y a de mieux a faire maintenant.
fn conseil(e: &Machine) -> Option<(String, Coul)> {
    let entree = if e.bloc == DERRICK { true } else { e.dedans.is_some() };
    if e.bloc == YAKUEN && e.trop < 0.05 {
        if e.fioles.iter().all(|f| f.is_none()) {
            return Some((mot("Pose une fiole d'eau sous un bec."), TEXTE));
        }
        if !entree {
            return Some((mot("Jette dans la cucurbite ce qui doit infuser."), TEXTE));
        }
        if e.fera.is_none() {
            return Some((mot("Cela ne donne rien avec ces fioles-là."), ORANGE));
        }
    }
    if e.trop > 0.25 {
        return Some((mot(if e.bloc == PRESSE_FROMAGE { "Trop de poids trop tôt : il se fend." } else { "Trop chaud : ça brûle. Ferme la prise d'air." }), ROUGE));
    }
    if let Some(f) = e.feu {
        if f.kg < 0.02 && !f.allume {
            return Some((mot("Glisse du charbon ou du bois dans le foyer."), TEXTE));
        }
        if !f.allume {
            return Some((mot("Tout est prêt : allume."), TEXTE));
        }
        if f.reste > 0.0 && f.reste < 900.0 {
            return Some((mots("Plus de feu dans {} : remets du charbon.", &[&duree(f.reste)]), ORANGE));
        }
        if !entree && f.t >= f.bon.0 {
            return Some((mot("Elle est chaude : garnis-la."), TEXTE));
        }
        if f.t < f.bon.0 {
            return Some((mots("Elle chauffe : il lui faut {}.", &[&degres(f.bon.0)]), if f.air < 0.3 { ORANGE } else { DOUX }));
        }
        if f.t > f.bon.1 {
            return Some((mot("Un peu chaud : ferme la prise d'air."), ORANGE));
        }
        return None;
    }
    if !entree {
        return Some((mot("Prends dans ton sac de quoi la garnir."), TEXTE));
    }
    if e.fera.is_none() {
        return Some((mot(if e.bloc == DERRICK { "Pas de pétrole sous ce derrick." } else { "Vide ce qu'elle a déjà fait." }), ORANGE));
    }
    if let Some(v) = e.vent {
        return v.pluie.then(|| (mot("Il pleut : rien ne sèche."), ORANGE));
    }
    if e.bras.is_some_and(|b| b.tours < 1.0) {
        return Some((mot("Fais tourner sa manivelle à la souris, en rond."), TEXTE));
    }
    None
}

/// Ce que l'on donne a la carte : la machine, son feu, sa vapeur, le vent, le sol.
fn composer(e: &Machine, angle: f32, t: f32, vers: Vec3) -> (Scene, Vec<crate::gfx::Vtx>, Vec<crate::gfx::Vtx>) {
    let haut = cadrage(e.bloc).1;
    let s = dessiner(e, angle, t);
    let (mut vif, mut clair) = (Vec::new(), Vec::new());
    meca::sol(&mut vif, &mut clair, haut * 1.5, (haut * 0.42, haut * 0.36));
    vif.extend(&s.dur.v);
    clair.extend(&s.clair.v);
    if let Some(f) = e.feu.filter(|f| f.allume) {
        meca::flammes(&mut clair, &s.feu, t, vers, 0.45 + 0.75 * f.air, f.air);
        let gris = 0.42 + 0.25 * f.air;
        meca::bouffees(&mut clair, &s.fumee, t, vers, (11.0, 0.8), [gris, gris, gris, 0.10 + 0.22 * f.air]);
    }
    if e.dedans.is_some() {
        meca::bouffees(&mut clair, &s.vapeur, t, vers, (9.0, 6.0), [0.94, 0.96, 1.0, 0.22]);
    }
    if let Some(v) = e.vent {
        souffle(&mut clair, v, t, vers);
    }
    (s, vif, clair)
}
/// Le vent qui passe entre ce qui seche : plus il souffle, plus il file.
fn souffle(out: &mut Vec<crate::gfx::Vtx>, v: po::Vent, t: f32, vers: Vec3) {
    let n = (4.0 + v.vent * 3.0).min(36.0) as i32;
    for k in 0..n {
        let h = |z: i32| crate::pixels::art::rnd(k * 9 + z, z * 5, 6007);
        let u = (t * (0.10 + 0.05 * v.vent.min(14.0)) * (0.8 + 0.4 * h(1)) + h(2)).fract();
        let p = Vec3::new(-20.0 + 40.0 * u, 3.0 + 18.0 * h(3) + (u * 9.0 + 6.0 * h(4)).sin() * 0.7, -7.0 + 14.0 * h(5));
        let d = Vec3::new(1.4 + 0.25 * v.vent, 0.0, 0.0);
        let e = d.cross(vers).normalize_or(Vec3::Y) * 0.07;
        let a = 0.7 * (4.0 * u * (1.0 - u)).min(1.0);
        let (c, z) = ([0.78, 0.88, 1.0, a], [0.78, 0.88, 1.0, 0.0]);
        super::four::quad(out, [p - e, p + e, p + d + e, p + d - e], [z, z, c, c]);
    }
    if v.pluie {
        for k in 0..90 {
            let h = |z: i32| crate::pixels::art::rnd(k * 9 + z, z * 5, 6011);
            let y = 26.0 * (1.0 - (t * 1.7 + h(1)).fract());
            let p = Vec3::new(-18.0 + 36.0 * h(2), y, -14.0 + 28.0 * h(3));
            let e = Vec3::Y.cross(vers).normalize_or(Vec3::X) * 0.04;
            let c = [0.62, 0.74, 0.92, 0.55];
            super::four::quad(out, [p - e, p + e, p + e + Vec3::Y * 1.3, p - e + Vec3::Y * 1.3], [c; 4]);
        }
    }
}

impl Ecran {
    /// Le poids d'un levier : on le pousse le long de sa barre.
    fn levier(&mut self, g: &mut Gui, r: Rect, vp: &Mat4, s: &Scene, e: &Machine, l: &mut Lien) -> bool {
        let (Some((a, b)), Some(w)) = (s.poids, e.poids) else { return false };
        let ou = |p: Vec3| crate::scene::a_l_ecran(vp, r, p);
        let (Some(pa), Some(pb)) = (ou(a), ou(b)) else { return false };
        let w = self.main.lire(po::POIDS, w);
        let (d, m, id) = ((pb.0 - pa.0, pb.1 - pa.1), g.inp.mouse, num("levier", 0));
        let ici = (pa.0 + d.0 * w, pa.1 + d.1 * w);
        let sur = g.sur(r) && self.sac.porte().is_none() && (ici.0 - m.0).hypot(ici.1 - m.1) < g.p(16.0);
        if sur && g.inp.lmb_click && g.mem.tenu == 0 {
            g.mem.tenu = id;
        }
        let tenu = g.mem.tenu == id && g.inp.lmb;
        if tenu {
            let k = (((m.0 - pa.0) * d.0 + (m.1 - pa.1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(1.0)).clamp(0.0, 1.0);
            self.main.tenir(g, l, po::POIDS, k);
        }
        if sur || tenu {
            g.curseur = 1;
            etiquette(g, r, (ici.0, ici.1 + g.p(20.0)), &mots("Il serre de {}", &[&serre(w)]), true);
        }
        sur || tenu
    }

    fn vue(&mut self, g: &mut Gui, r: Rect, e: &Machine, l: &mut Lien) -> Option<u16> {
        let (centre, haut, lacet, tangage) = cadrage(e.bloc);
        let mut regard = self.regard.take().unwrap_or_else(|| Regard::autour(centre, haut, lacet, tangage));
        let vp = regard.oeil.vp(r[2], r[3]);
        let mut vu = e.clone();
        if let Some(f) = &mut vu.feu {
            f.air = self.main.lire(po::TIRAGE, f.air);
        }
        vu.poids = e.poids.map(|w| self.main.lire(po::POIDS, w));
        let vers = -regard.oeil.regard();
        let (s, vif, clair) = composer(&vu, self.volee.angle, g.t, vers);
        crate::scene::vue(g, r, Demande { rect: [0; 4], vp, fond: NUIT_3D, lots: Vec::new(), vif, vif_clair: clair, dessus: Vec::new() });
        let ou = |p: Vec3| crate::scene::a_l_ecran(&vp, r, p);
        let main = self.volee.suivre(g, r, &vp, s.manivelle, self.sac.porte().is_none(), l) | self.levier(g, r, &vp, &s, e, l);

        // Ce qu'elle tient, et ou cela en est.
        let porte = self.sac.porte().copied();
        let c = g.p(18.0);
        let mut pris = false;
        let fait = if e.fera.is_some() { e.fait } else { 0.0 };
        let teinte = if e.trop > 0.02 { ROUGE } else { e.feu.map_or(BLEU, |f| if f.t < f.bon.0 { DOUX } else { chaleur(400.0) }) };
        if let Some(st) = e.dedans {
            let l_: Vec<Vec3> = if s.places.is_empty() { vec![s.entree] } else { s.places.iter().copied().take(st.n as usize).collect() };
            let seul = l_.len() == 1;
            for (k, p) in l_.iter().enumerate() {
                let Some(p) = ou(*p) else { continue };
                let q = [p.0 - c / 2.0, p.1 - c / 2.0, c, c];
                if s.places.is_empty() {
                    g.ui.disc(p.0, p.1, c * 0.72, g.k, voile(NUIT, if g.sur(q) { 0.85 } else { 0.6 }));
                }
                g.ui.item(q[0] + g.p(1.5), q[1] + g.p(1.5), c - g.p(3.0), &if seul { st } else { Stack { n: 1, ..st } });
                // Seule la fournee en cours avance.
                if k < e.lot.max(1) as usize && porte.is_none() {
                    anneau(g, p, c * 0.78, if e.trop > 0.02 { e.trop } else { fait }, teinte);
                }
                g.aide(num("dedans", k), q, &mots("{} : un clic pour le reprendre.", &[&crate::kinchaku::label(&st)]));
                if g.clic(q) && porte.is_none() && !main {
                    l.geste(Geste::Prendre { ou: po::DEDANS, part: self.sac.part });
                    pris = true;
                }
            }
        }
        // Ses fioles : chacune sous son bec, a prendre une par une.
        for (k, (st, p)) in e.fioles.iter().zip(&s.becs).enumerate() {
            let (Some(st), Some(p)) = (st, ou(*p)) else { continue };
            let q = [p.0 - c * 0.6, p.1 - c * 0.8, c * 1.2, c * 1.5];
            if e.fera.is_some() && porte.is_none() {
                anneau(g, p, c * 0.8, e.fait, teinte);
            }
            g.aide(num("fiole", k), q, &mots("{} : un clic pour le reprendre.", &[&crate::kinchaku::label(st)]));
            if g.sur(q) && porte.is_none() {
                g.curseur = 1;
            }
            if g.clic(q) && porte.is_none() && !main {
                l.geste(Geste::Prendre { ou: po::FIOLE + k as u16, part: Part::Tout });
                pris = true;
            }
        }
        if let (Some(st), Some(p)) = (e.sorti, ou(s.sortie)) {
            let q = [p.0 - c / 2.0, p.1 - c / 2.0, c, c];
            g.ui.disc(p.0, p.1, c * 0.74, g.k, voile(NUIT, if g.sur(q) { 0.9 } else { 0.65 }));
            anneau(g, p, c * 0.80, 1.0, VERT);
            g.ui.item(q[0] + g.p(1.5), q[1] + g.p(1.5), c - g.p(3.0), &st);
            g.aide(num("sorti", 0), q, &mots("{} : prêt. Un clic pour le prendre.", &[&crate::kinchaku::label(&st)]));
            if g.clic(q) && porte.is_none() && !main {
                l.geste(Geste::Prendre { ou: po::SORTI, part: Part::Tout });
                pris = true;
            }
        }
        let mut but = None;
        if let Some(va) = porte.and_then(|st| cible(e, &st)) {
            let bec = porte.is_some_and(|st| shared::potion::is_bottle(st.id)).then(|| s.becs.iter().zip(&e.fioles).find(|x| x.1.is_none()).map(|x| *x.0)).flatten();
            let (p, nom) = if va == po::FOYER { (s.foyer.unwrap_or(s.entree), "Dans le foyer") } else { (bec.unwrap_or(s.entree), "Ici") };
            if let Some(p) = ou(p) {
                let ici = g.sur(r);
                let t = g.p(16.0) + (g.t * 5.0).sin() * g.p(1.5);
                g.ui.disc(p.0, p.1, t, g.k, voile(if ici { JAUNE } else { BLEU }, 0.28));
                anneau(g, p, t, 1.0, if ici { JAUNE } else { BLEU });
                etiquette(g, r, (p.0, p.1 + t + g.p(8.0)), &mot(nom), ici);
                but = ici.then_some(va);
            }
        } else if let (Some(f), Some(p)) = (e.feu.filter(|f| f.kg > 0.02), s.foyer.and_then(ou)) {
            etiquette(g, r, (p.0, p.1 + g.p(13.0)), &shared::lots::kilos(f.kg as f64), false);
        }
        if let Some((t, c)) = conseil(e) {
            super::conseiller(g, r, &t, c);
        }
        regard.suivre(g, r, !main && !pris && porte.is_none());
        self.regard = Some(regard);
        but
    }

    fn panneau(&mut self, g: &mut Gui, mut o: Colonne, e: &Machine, l: &mut Lien, b: &mut Commun) {
        if let Some(f) = e.feu {
            o.tete(g, &degres(f.t), if f.t > f.bon.1 { ORANGE } else if f.t >= f.bon.0 { VERT } else { TEXTE }, e.vite, b);
            thermometre(g, &mut o, &f);
            o.courbe(g, &self.passe, f.brule * 1.12, Some(f.bon), TEXTE);
            let mut v = self.main.lire(po::TIRAGE, f.air);
            let dit = format!("{:.0} %", 100.0 * v);
            if o.registre(g, num("reglage", 0), "Prise d'air", &dit, &mut v) {
                self.main.tenir(g, l, po::TIRAGE, v);
            }
            if f.allume {
                o.dire(g, "Feu", &format!("{} kW", crate::atelier::nombre((f.watts / 1000.0) as f64)), TEXTE);
                o.dire(g, "Durée du charbon", &if f.reste > 0.0 { duree(f.reste) } else { "—".into() }, if f.reste > 900.0 { TEXTE } else { ORANGE });
            }
        } else if let Some(x) = e.bras {
            o.tete(g, &format!("{:.0} tr/min", x.tours), if x.tours > 1.0 { VERT } else { TEXTE }, e.vite, b);
            o.courbe(g, &self.passe, 70.0, None, VERT);
            o.dire(g, "Ton bras", &watts(x.watts), if x.watts > 0.5 { TEXTE } else { DOUX });
            if x.moteur > 0.5 {
                o.dire(g, "Son moteur", &watts(x.moteur), TEXTE);
            }
            if e.fera.is_some() {
                o.dire(g, "Tours restants", &format!("{:.0}", (x.faut * (1.0 - e.fait)).max(0.0)), TEXTE);
            }
        } else if let Some(v) = e.vent {
            o.tete(g, &format!("×{}", crate::atelier::nombre(v.allure as f64)), if v.allure > 0.8 { VERT } else if v.allure > 0.2 { TEXTE } else { ORANGE }, e.vite, b);
            g.aide(num("allure", 0), [o.x, o.y - g.p(20.0), g.p(60.0), g.p(16.0)], &mot("De combien il sèche plus vite que par beau temps ordinaire"));
            o.courbe(g, &self.passe, self.passe.iter().copied().fold(1.5, f32::max), None, VERT);
            o.dire(g, "Air", &degres(v.t), TEXTE);
            o.dire(g, "Humidité", &format!("{:.0} %", 100.0 * v.humide), if v.humide > 0.8 { ORANGE } else { TEXTE });
            o.dire(g, "Vent", &format!("{:.0} km/h", 3.6 * v.vent), TEXTE);
            o.dire(g, "Ciel", &mot(if v.pluie { "Pluie" } else if v.soleil { "Soleil" } else { "Ombre" }), if v.pluie { ORANGE } else { TEXTE });
        } else if let Some(w) = e.poids {
            let mut v = self.main.lire(po::POIDS, w);
            o.tete(g, &serre(v), if v > 0.7 && e.fait < 0.3 { ORANGE } else { TEXTE }, e.vite, b);
            if o.registre(g, num("reglage", 1), "Le poids sur le levier", &format!("{:.0} cm", 60.0 + 70.0 * v), &mut v) {
                self.main.tenir(g, l, po::POIDS, v);
            }
        }
        // Ce qu'elle fait : tant de ceci, tant de cela.
        o.y += g.p(4.0);
        if let Some((id, n)) = e.fera {
            let h = g.p(26.0);
            let q = [o.x, o.y, o.w, h];
            g.rond(q, 5.0, PANNEAU);
            let c = g.p(18.0);
            let (lot, cy) = (e.lot.max(1), q[1] + (h - c) / 2.0);
            let fait = Stack::new(id, 1).also(|s| s.n = n.saturating_mul(lot).max(1));
            if let Some(st) = e.dedans {
                g.ui.item(q[0] + g.p(6.0), cy, c, &Stack { n: lot, ..st });
            }
            g.ui.item(q[0] + q[2] - c - g.p(6.0), cy, c, &fait);
            let jauge = [q[0] + c + g.p(12.0), q[1] + h - g.p(9.0), q[2] - 2.0 * c - g.p(24.0), g.p(3.0)];
            g.rond(jauge, 1.0, CREUX);
            g.rond([jauge[0], jauge[1], jauge[2] * e.fait.clamp(0.0, 1.0), jauge[3]], 1.0, if e.trop > 0.02 { ROUGE } else { VERT });
            let t = e.reste.map_or_else(|| mot("À l'arrêt"), |s| mots("Encore {}", &[&duree(s)]));
            g.dans([jauge[0], q[1] + g.p(5.0), jauge[2], g.p(9.0)], &t, if e.reste.is_some() { TEXTE } else { PALE }, true);
            g.aide(num("fera", 0), q, &format!("{} × {}", fait.n, items::name(id)));
            o.y += h + g.p(6.0);
        }
        // Les gestes, en bas.
        if let Some(f) = e.feu {
            if !f.allume && o.pied(g, "Allumer", if f.kg > 0.02 { Genre::Fort } else { Genre::Eteint }) {
                l.geste(Geste::Agir { quoi: po::ALLUMER, force: 1.0, x: 0.0, y: 0.0 });
            }
            if f.kg > 0.02 && o.pied(g, "Vider le foyer", Genre::Simple) {
                l.geste(Geste::Prendre { ou: po::FOYER, part: self.sac.part });
            }
        }
        if e.sorti.is_some() && o.pied(g, "Tout prendre", if e.feu.is_none_or(|f| f.allume) { Genre::Fort } else { Genre::Simple }) {
            l.geste(Geste::Prendre { ou: po::SORTI, part: Part::Tout });
        }
    }
}
fn watts(w: f32) -> String {
    format!("{w:.0} W")
}
/// Ce que serre une presse, d'apres ou pend son poids : douze kilos au bout d'un levier de cinq a dix fois son petit bras.
fn serre(w: f32) -> String {
    let long = 60.0 + 70.0 * w;
    format!("{:.0} kg", 12.0 * long / 40.0 * 2.0)
}
/// Un thermometre couche : ses bonnes chaleurs en vert, et la ou elle brule.
pub fn thermometre(g: &mut Gui, o: &mut Colonne, f: &po::Feu) {
    let max = f.brule * 1.12;
    let q = [o.x, o.y, o.w, g.p(8.0)];
    let x = |t: f32| q[0] + q[2] * (t / max).clamp(0.0, 1.0);
    g.rond(q, 4.0, CREUX);
    let (mut a, fin) = (q[0], x(f.t));
    while a < fin {
        let e = (g.k * 1.5).min(fin - a);
        g.plein([a, q[1], e, q[3]], chaleur((a - q[0]) / q[2] * 1000.0));
        a += e;
    }
    let y = q[1] + q[3] + g.p(1.0);
    g.plein([x(f.bon.0), y, x(f.bon.1) - x(f.bon.0), g.p(2.0)], VERT);
    g.plein([x(f.brule), y, q[0] + q[2] - x(f.brule), g.p(2.0)], ROUGE);
    for (t, c) in [(f.bon.0, VERT), (f.brule, ROUGE)] {
        let d = format!("{t:.0}");
        g.txt((x(t) - g.large(&d) / 2.0).min(q[0] + q[2] - g.large(&d)).floor(), y + g.p(3.5), &d, c);
    }
    g.aide(num("bon", 0), [q[0], q[1], q[2], g.p(18.0)], &mots("Elle travaille bien de {} à {} ; à {}, elle brûle.", &[&degres(f.bon.0), &degres(f.bon.1), &degres(f.brule)]));
    o.y += g.p(25.0);
}
/// Pour changer un rien de ce que l'on vient de faire.
trait Aussi: Sized {
    fn also(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
}
impl Aussi for Stack {}

impl Banc for Ecran {
    fn nom(&self) -> String {
        self.titre.clone()
    }
    fn icone(&self) -> &'static Dessin {
        &ROUE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, l: &mut Lien) {
        let Some(Poste::Machine(e)) = b.poste.clone() else { return };
        let e = &*e;
        if self.bloc != Some(e.bloc) {
            *self = Ecran { bloc: Some(e.bloc), titre: items::name(e.bloc as items::Id), ..Default::default() };
        }
        self.note -= g.dt;
        if self.note <= 0.0 {
            self.note = 1.0;
            self.passe.push_back(e.feu.map(|f| f.t).or(e.bras.map(|x| x.tours)).or(e.vent.map(|v| v.allure)).unwrap_or(0.0));
            if self.passe.len() > 180 {
                self.passe.pop_front();
            }
        }
        // Un moteur, ou l'elan, la font tourner sans la main.
        if !self.volee.tourne {
            self.volee.angle += e.bras.map_or(0.0, |x| x.tours.min(110.0)) / 60.0 * TAU * g.dt;
        }
        self.main.suivre(g, l);
        let hs = g.p(Sac::HAUT);
        let (o, scene) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        g.debut(scene);
        let but = self.vue(g, scene, e, l);
        g.fin();
        self.panneau(g, o, e, l, b);
        let lache = self.sac.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &b.inv, &|st| cible(e, st).is_some(), "Rien ici pour cette machine.");
        if let Some(Lache { case, st, clic }) = lache {
            if let Some(ou) = if clic { cible(e, &st) } else { but.or_else(|| cible(e, &st).filter(|_| crate::fenetres::dedans(g.inp.mouse, scene))) } {
                l.geste(Geste::Mettre { case, part: self.sac.part, ou });
            }
        }
        self.sac.main(g);
    }
}

#[cfg(test)]
pub const TOUTES: [shared::blocks::B; 15] = [YAKUEN, PRESSE_POMMES, MOULIN_MAIS, BROYEUR, CONCHE, MACHINE_COUDRE, DERRICK, PRESSE_FROMAGE, SECHOIR, FRITEUSE, EVAPORATEUR, FUMOIR, CHAUDRON_CUIVRE, TORREFACTEUR, POELE];
/// Une machine comme le serveur la dirait, au travail.
#[cfg(test)]
pub fn essai(bloc: shared::blocks::B) -> Machine {
    let entre = if bloc == YAKUEN { Some(shared::potion::ing::REISHI) } else { (1..200_000).find(|id| shared::ro::donne(bloc, *id).is_some()) };
    let feu = ma::foyer(bloc).map(|f| po::Feu { t: f.bon.0 as f32 + 4.0, allume: true, kg: 1.2, plein: f.plein as f32, air: 0.4, watts: 2000.0, reste: 700.0, bon: (f.bon.0 as f32, f.bon.1 as f32), brule: f.brule as f32 });
    Machine {
        pos: [3, 5, -2],
        bloc,
        vite: 1.0,
        dehors: 14.0,
        dedans: entre.map(|id| Stack::new(id, 1)),
        sorti: Some(Stack::new(items::STICK, 3)),
        fera: Some((items::STICK, 2)),
        fait: 0.4,
        lot: 4,
        reste: Some(90.0),
        trop: 0.0,
        feu,
        bras: ma::a_bras(bloc).then_some(po::Bras { tours: 32.0, watts: 40.0, moteur: 0.0, faut: 300.0 }),
        vent: (bloc == SECHOIR).then_some(po::Vent { t: 18.0, humide: 0.5, vent: 4.0, soleil: true, pluie: false, allure: 1.1 }),
        poids: (bloc == PRESSE_FROMAGE).then_some(0.4),
        fioles: if bloc == YAKUEN { [shared::potion::WATER, shared::potion::AWKWARD, shared::potion::SWIFTNESS].map(|p| Some(shared::potion::stack(items::POTION, p))) } else { [None; 3] },
    }
}
#[cfg(test)]
pub fn scene_d_essai(bloc: shared::blocks::B) -> (Mat4, Vec<crate::gfx::Vtx>, Vec<crate::gfx::Vtx>) {
    let (centre, haut, lacet, tangage) = cadrage(bloc);
    let o = Regard::autour(centre, haut, lacet, tangage).oeil;
    let (_, vif, clair) = composer(&essai(bloc), 0.9, 3.7, -o.regard());
    (o.vp(480.0, 440.0), vif, clair)
}

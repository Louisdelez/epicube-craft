//! Le comptoir d'un marchand : on le voit derriere son etal, ses marchandises devant lui. On en choisit une, on lit ce qu'il en veut et ce
//! que l'on en a, et l'on conclut.
use super::cases::{lignes_de, Besace, Etalage, Place};
use super::chose::Pose;
use super::meca::{acier, mat, uni, Meca};
use super::{etiquette, Banc, Colonne, Lien};
use crate::bureau::Commun;
use crate::fenetres::{mot, mots, num, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use glam::{Mat4, Vec3};
use shared::items::{self, Stack};
use shared::proto::ClientMsg;
use shared::trade::Shown;

const BALANCE: Dessin = ["....#....", "#########", ".#..#..#.", ".#..#..#.", "###.#.###", "###.#.###", "....#....", "....#....", "..#####.."];

#[derive(Default)]
pub struct Ecran {
    etal: Etalage,
    besace: Besace,
    choisi: usize,
    nom: String,
    /// Quand on a conclu : le marchand hoche la tete.
    conclu: f32,
}
/// Combien de fois on peut conclure cette offre, avec ce que l'on porte et ce que l'on a verse devant l'etal.
fn combien(o: &Shown, inv: &[Option<Stack>]) -> u32 {
    if o.sold_out {
        return 0;
    }
    let de = |s: &Stack| shared::portage::compte(inv.iter().flatten(), s.id) / (s.n as u32).max(1);
    o.cost2.as_ref().map_or(u32::MAX, de).min(de(&o.cost))
}
/// Ou se pose chaque marchandise : deux rangs sur l'etal.
fn ou(k: usize, n: usize) -> Vec3 {
    let col = n.div_ceil(if n > 5 { 2 } else { 1 }).max(1);
    let pas = (36.0 / col as f32).min(7.5);
    let (x, z) = (k % col, k / col);
    let ici = if n > 5 && z > 0 { n - col } else { col.min(n) };
    Vec3::new(x as f32 * pas - (ici.max(1) - 1) as f32 * pas / 2.0, 17.2 - 2.6 * z as f32, 6.0 + 7.0 * z as f32)
}
/// L'etal : son plateau, ses tasseaux, son auvent raye.
fn decor(d: &mut Meca) {
    let (chene, pin) = (mat("chene"), mat("pin"));
    d.boite([-21.0, 0.0, 3.0], [21.0, 14.2, 17.0], pin);
    d.boite([-22.0, 14.2, 9.6], [22.0, 15.0, 18.0], chene);
    d.boite([-22.0, 14.2, 2.0], [22.0, 17.6, 9.6], chene);
    for k in -3..=3 {
        d.boite([k as f32 * 6.4 - 0.5, 1.0, 17.0], [k as f32 * 6.4 + 0.5, 13.6, 17.4], chene);
    }
    for x in [-21.0, 21.0] {
        d.tube([x, 0.0, 2.6], [x, 46.0, 2.6], 0.8, chene);
        d.tube([x, 0.0, 17.4], [x, 40.0, 17.4], 0.7, chene);
    }
    // La toile, qui retombe un peu entre ses deux barres.
    const N: usize = 14;
    let p = |k: usize, j: usize| {
        let (u, v) = (k as f32 / N as f32, j as f32 / 6.0);
        Vec3::new(-22.5 + 45.0 * u, 46.6 - 6.4 * v - 1.6 * (v * std::f32::consts::PI).sin(), 1.6 + 17.4 * v)
    };
    for k in 0..N {
        let m = if k % 2 == 0 { uni(0.78, 0.26, 0.20) } else { uni(0.93, 0.89, 0.80) };
        for j in 0..6 {
            let q = [p(k, j), p(k, j + 1), p(k + 1, j + 1), p(k + 1, j)];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
            d.pan(q, [n; 4], [crate::ui::Ui::white(); 4], m);
            d.pan([q[3], q[2], q[1], q[0]].map(|x| x - n * 0.05), [-n; 4], [crate::ui::Ui::white(); 4], m.teinte(0.7, 0.7, 0.7));
        }
    }
    // Sa balance, au bout du comptoir.
    let o = Vec3::new(17.6, 17.6, 5.4);
    d.tour(o, Vec3::Y, &[(0.0, 0.0), (1.6, 0.0), (1.2, 0.6), (0.3, 0.8), (0.3, 5.6), (0.0, 5.8)], mat("laiton"));
    d.tube(o + Vec3::new(-2.6, 5.4, 0.0), o + Vec3::new(2.6, 5.4, 0.0), 0.22, mat("laiton"));
    for s in [-2.6, 2.6] {
        d.tube(o + Vec3::new(s, 5.4, 0.0), o + Vec3::new(s, 2.6, 0.0), 0.06, acier());
        d.tour(o + Vec3::new(s, 1.9, 0.0), Vec3::Y, &[(0.0, 0.0), (1.1, 0.2), (1.5, 0.8), (1.3, 0.8), (0.0, 0.3)], mat("laiton"));
    }
}

impl Banc for Ecran {
    fn nom(&self) -> String {
        if self.nom.is_empty() { mot("Marchand") } else { self.nom.clone() }
    }
    fn icone(&self) -> &'static Dessin {
        &BALANCE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        self.nom.clone_from(&c.titre);
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let offres = std::mem::take(&mut c.offres);
        let n = offres.len();
        self.choisi = self.choisi.min(n.saturating_sub(1));
        let places: Vec<Place> = offres.iter().enumerate().map(|(k, x)| Place { de: None, st: (!x.sold_out).then_some(x.out), ou: ou(k, n), taille: 5.2, pose: Pose::Couchee, nom: "" }).collect();
        // Le marchand, derriere : il respire, il hoche la tete quand on conclut.
        let mut vif = Meca::default();
        let depuis = g.t - self.conclu;
        if let Some(x) = &c.bete {
            if let Some(m) = b.vitrine.bete(x.modele) {
                let hoche = if self.conclu > 0.0 && depuis < 0.7 { (depuis * 9.0).sin().abs() * 0.09 } else { 0.0 };
                vif.dans(Mat4::from_translation(Vec3::new(0.0, 0.0, -4.0)) * Mat4::from_rotation_x(hoche) * Mat4::from_scale(Vec3::splat(20.0)), |d| {
                    d.corps(&m, (g.t * 1.3).sin() * 0.05);
                    for (p, h, rgb) in &x.parures {
                        let c = rgb.map(|v| v as f32 / 255.0);
                        d.pave(Vec3::from(*p), glam::Quat::IDENTITY, Vec3::from(*h), None, uni(c[0], c[1], c[2]));
                    }
                });
            }
        }
        if n > 0 {
            vif.tour(places[self.choisi].ou + Vec3::Y * 0.05, Vec3::Y, &[(3.3, 0.0), (3.6, 0.0)], uni(JAUNE[0], JAUNE[1], JAUNE[2]).luit(1.0));
        }
        g.debut(vue);
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, (Vec3::new(0.0, 23.0, 4.0), 46.0, 0.12, -0.26), n as u64, &|d, _, _| decor(d), (vif, Meca::default()), false);
        if let Some(k) = vu.place {
            g.curseur = 1;
            if let Some(p) = crate::scene::a_l_ecran(&vu.vp, vue, places[k].ou + Vec3::Y * 5.0) {
                etiquette(g, vue, (p.0, p.1 - g.p(10.0)), &crate::kinchaku::label(&offres[k].out), true);
            }
            if g.clic(vue) {
                self.choisi = k;
            }
        }
        g.fin();

        // Ou il en est de son metier.
        if c.niveau > 0 {
            let [xp, lo, hi] = c.xp;
            let part = if hi > lo { ((xp.saturating_sub(lo)) as f32 / (hi - lo) as f32).clamp(0.0, 1.0) } else { 1.0 };
            o.dire(g, "Son expérience", &mots("niveau {}", &[&c.niveau.to_string()]), TEXTE);
            let q = [o.x, o.y - g.p(1.0), o.w, g.p(3.0)];
            g.rond(q, 1.5, CREUX);
            g.rond([q[0], q[1], q[2] * part, q[3]], 1.5, VERT);
            o.y += g.p(8.0);
        }
        // Ses offres, puis celle que l'on regarde.
        let la = b.matieres();
        let bas = g.p(96.0);
        let zone = [o.x, o.y, o.w, (o.bas - o.y - bas).max(g.p(20.0))];
        let h = g.p(19.0);
        g.debut(zone);
        let d = g.defiler(num("offres", 0), zone, n as f32 * h);
        for (k, x) in offres.iter().enumerate() {
            let q = [zone[0], zone[1] + k as f32 * h - d, zone[2] - g.p(5.0), h - g.p(2.0)];
            let sur = g.sur(q);
            g.rond(q, 4.0, if k == self.choisi { NUANCE } else if sur { SURVOL } else { PANNEAU });
            let e = g.p(14.0);
            let y = q[1] + (q[3] - e) / 2.0;
            let mut px = q[0] + g.p(3.0);
            for s in [Some(x.cost), x.cost2].into_iter().flatten() {
                g.ui.item(px, y, e, &s);
                px += e + g.p(5.0);
            }
            let f = (7.0 * g.k).round();
            g.ui.icone(q[0] + q[2] - e - g.p(17.0), q[1] + (q[3] - f) / 2.0, f, crate::lettres::Icone::Droite, if combien(x, &la) > 0 { VERT } else { PALE });
            g.ui.item(q[0] + q[2] - e - g.p(4.0), y, e, &x.out);
            if x.sold_out {
                g.rond(q, 4.0, voile(NUIT, 0.6));
            }
            if g.clic(q) {
                self.choisi = k;
            }
        }
        g.fin();
        if let Some(x) = offres.get(self.choisi) {
            let faire = combien(x, &la);
            let tout = faire.min(64);
            let non = if faire > 0 { None } else { Some(Genre::Eteint) };
            let mut fois = 0;
            if tout > 1 {
                let l = (o.w - g.p(4.0)) / 2.0;
                let q = [o.x, o.bas - g.p(17.0), l, g.p(17.0)];
                if g.bouton(q, &mot("Échanger"), Genre::Fort) {
                    fois = 1;
                }
                if g.bouton([q[0] + l + g.p(4.0), q[1], l, q[3]], &mots("× {}", &[&tout.to_string()]), Genre::Simple) {
                    fois = tout;
                }
                o.bas -= g.p(20.0);
            } else if o.pied(g, "Échanger", non.unwrap_or(Genre::Fort)) {
                fois = 1;
            }
            for _ in 0..fois {
                b.envois.push(ClientMsg::Trade { index: self.choisi as u8 });
            }
            if fois > 0 {
                crate::audio::play("pieces", 0.7);
                self.conclu = g.t;
            }
            // Ce qu'il donne, ce qu'il veut.
            let mut y = o.bas - bas + g.p(24.0);
            let l = lignes_de(&x.out, &c);
            let e = g.p(18.0);
            g.ui.item(o.x, y, e, &x.out);
            let q = [o.x, y, o.w, e];
            g.dans([o.x + e + g.p(5.0), y, o.w - e - g.p(5.0), e], &crate::kinchaku::label(&x.out), TEXTE, false);
            g.aide(num("donne", self.choisi), q, &l.join("\n"));
            y += e + g.p(4.0);
            let mut manque = false;
            for s in [Some(x.cost), x.cost2].into_iter().flatten() {
                let ai = shared::portage::compte(la.iter().flatten(), s.id);
                let lourd = shared::portage::lourd(&s);
                let kg = |n: f64| shared::lots::kilos(shared::pesee::kilos(&Stack { n: 1, ..s }) * n);
                let t = if lourd { format!("{} / {}", kg(shared::portage::unites_de(la.iter().flatten(), s.id)), kg(s.n as f64)) } else { format!("{ai} / {}", s.n) };
                manque |= lourd && ai < s.n as u32;
                let lt = g.large(&t);
                g.dans([o.x, y, o.w - lt - g.p(4.0), g.p(10.0)], &items::name(s.id), DOUX, false);
                g.txt(o.x + o.w - lt, y + g.k, &t, if ai >= s.n as u32 { VERT } else { ORANGE });
                y += g.p(11.0);
            }
            if x.sold_out {
                g.txt(o.x, y, &mot(if c.niveau > 0 { "Il n'en a plus : il s'en refera à son poste." } else { "Il n'en a plus." }), ORANGE);
            } else if manque {
                g.txt(o.x, y, &mot("À verser devant l'étal, ou en charrette."), PALE);
            } else if x.base != x.cost.n {
                g.txt(o.x, y, &mots("Son prix d'ordinaire : {}", &[&x.base.to_string()]), PALE);
            }
        }
        let veut: std::collections::HashSet<_> = offres.iter().flat_map(|x| [Some(x.cost.id), x.cost2.map(|s| s.id)]).flatten().collect();
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|s| veut.contains(&shared::portage::matiere(s).0.id), "Tu ne portes rien de ce qu'il veut.");
        // Lui tendre quelque chose, c'est demander ce qu'il en donnerait.
        if let Some(d) = self.besace.main.suivre(g) {
            if let Some(k) = offres.iter().position(|x| !x.sold_out && (x.cost.id == d.st.id || x.cost2.is_some_and(|s| s.id == d.st.id))) {
                self.choisi = k;
            }
        }
        c.offres = offres;
        b.cases = Some(c);
    }
}

#[cfg(test)]
pub fn essai() -> super::cases::Cases {
    use shared::proto::WindowKind;
    let mut c = super::cases::Cases::neuves(WindowKind::Trade, 0, 9);
    let s = Stack::new;
    c.offres = [(s(items::COAL, 15), None, s(items::KOBAN, 1)), (s(items::KOBAN, 7), Some(s(items::STICK, 2)), s(items::tool_id(items::PICK, 2), 1)), (s(items::KOBAN, 1), None, s(items::APPLE, 6)), (s(items::KOBAN, 9), None, s(items::SHIELD, 1)), (s(items::STICK, 32), None, s(items::KOBAN, 1)), (s(items::KOBAN, 3), None, s(items::ARROW, 16))]
        .into_iter().enumerate().map(|(k, (cost, cost2, out))| Shown { cost, cost2, out, base: cost.n + (k == 2) as u8, sold_out: k == 3 }).collect();
    (c.titre, c.niveau, c.xp) = ("Forgeron".into(), 2, [40, 10, 70]);
    c.bete = Some(super::cases::Bete { modele: crate::models::model_index(shared::mobs::VILLAGER, 0), parures: Vec::new(), nom: String::new() });
    c
}

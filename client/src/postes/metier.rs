//! Trois metiers de la main : le tisserand et sa navette, le cartographe et sa plume, le gardien du phare et sa lentille.
use super::cases::{deposer, Besace, Depot, Etalage, Place};
use super::chose::Pose;
use super::meca::{acier, mat, uni, Meca};
use super::{anneau, conseiller, Banc, Colonne, Lien};
use crate::bureau::Commun;
use crate::fenetres::{mot, mots, num, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use glam::{Mat4, Vec3};
use shared::items::{self, Slot, Stack};
use shared::proto::{ClientMsg, SlotRef};
use shared::{dyes, nobori, toro};

const NAVETTE: Dessin = [".........", "#.#.#.#.#", "#.#.#.#.#", ".........", "..#####..", "#########", "..#####..", ".........", "#.#.#.#.#"];
const PLIEE: Dessin = [".##...##.", "####.####", "#..###..#", "#..#.#..#", "#.##.##.#", "#..#.#..#", "#..###..#", "####.####", ".##...##."];
const LANTERNE: Dessin = ["....#....", "..#####..", "..#...#..", "#.#.#.#.#", "..#.#.#..", "#.#.#.#.#", "..#...#..", "..#####..", ".#######."];

/// Prend en un clic ce qui est pret (la main du serveur le met dans le sac).
fn prendre(b: &mut Commun) {
    super::cases::porter(b, SlotRef::CraftOut, None, 255);
}
/// Un travail que la main fait en allant et venant : de zero a un.
#[derive(Default)]
struct Va {
    fait: f32,
    pour: Slot,
    avant: Option<f32>,
}
impl Va {
    /// La souris, bouton enfonce, traverse la largeur `l` : `n` traversees font le travail. Rend vrai a la fin.
    fn suivre(&mut self, g: &mut Gui, tenu: bool, l: f32, n: f32, pour: Slot) -> bool {
        if self.pour != pour {
            *self = Va { pour, ..Default::default() };
        }
        if !tenu || pour.is_none() {
            self.avant = None;
            return false;
        }
        let x = g.inp.mouse.0;
        let d = self.avant.map_or(0.0, |a| (x - a).abs()).min(l * 0.3);
        self.avant = Some(x);
        self.fait += d / (l * n).max(1.0);
        if self.fait >= 1.0 {
            self.fait = 0.0;
            return true;
        }
        false
    }
}

// ---- Le metier a tisser ----

#[derive(Default)]
pub struct Tissage {
    etal: Etalage,
    besace: Besace,
    va: Va,
    navette: f32,
    tenue: bool,
}
/// L'etoffe sur le metier : son bas, sa largeur et sa hauteur.
const ETOFFE: (Vec3, f32, f32) = (Vec3::new(-7.0, 10.0, 1.0), 14.0, 28.0);
impl Tissage {
    fn motifs(craft: &[Slot]) -> Vec<u8> {
        let la = |k: usize| craft.get(k).copied().flatten();
        let pret = la(0).is_some_and(|s| nobori::banner(s.id).is_some() && nobori::count(s.art) < nobori::MAX_LAYERS) && la(1).is_some_and(|s| dyes::dye_color(s.id).is_some());
        if pret { nobori::selectable(la(2)) } else { Vec::new() }
    }
}
impl Banc for Tissage {
    fn nom(&self) -> String {
        mot("Métier à tisser")
    }
    fn icone(&self) -> &'static Dessin {
        &NAVETTE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let la = |k: usize| c.craft.get(k).copied().flatten();
        let (toile, teinte, carton) = (la(0), la(1), la(2));
        let places = vec![
            Place { de: toile.map(|_| SlotRef::Craft(0)).or(Some(SlotRef::Craft(0))), st: None, ou: Vec3::new(0.0, 22.0, 1.4), taille: 12.0, pose: Pose::Couchee, nom: "L'étoffe" },
            Place { nom: "La teinture", ..Place::neuve(SlotRef::Craft(1), teinte, Vec3::new(16.0, 6.4, 7.0), 4.6) },
            Place { nom: "Le carton du motif", ..Place::neuve(SlotRef::Craft(2), carton, Vec3::new(-16.0, 6.4, 7.0), 5.0) },
        ];
        // L'etoffe, et par-dessus ce que la navette a deja passe.
        let mut vif = Meca::default();
        let (p, l, h) = ETOFFE;
        let motif = |s: &Stack| nobori::banner(s.id).and_then(|c| crate::nobori::design(c, s.art));
        let blanc = uni(1.0, 1.0, 1.0);
        let part = if c.sort.is_some() { self.va.fait } else { 0.0 };
        let coupe = |uv: [f32; 4], bas: f32, haut: f32| [uv[0], uv[3] - (uv[3] - uv[1]) * haut, uv[2], uv[3] - (uv[3] - uv[1]) * bas];
        if let Some(uv) = toile.as_ref().and_then(motif) {
            vif.toile(p + Vec3::Y * h * part, Vec3::X * l, Vec3::Y * h * (1.0 - part), coupe(uv, part, 1.0), blanc);
        }
        if let Some(uv) = c.sort.as_ref().and_then(motif).filter(|_| part > 0.0) {
            vif.toile(p + Vec3::Z * 0.06, Vec3::X * l, Vec3::Y * h * part, coupe(uv, 0.0, part), blanc);
        }
        // La navette file ; le peigne tasse.
        let y = p.y + h * part + 0.6;
        let x = if self.tenue { self.navette } else { 11.0 };
        let fil = teinte.and_then(|s| dyes::dye_color(s.id)).map_or(0xDDDDDD, |c| dyes::RGB[c as usize & 15]);
        let fil = [16, 8, 0].map(|k| (fil >> k & 255) as f32 / 255.0);
        vif.dans(Mat4::from_translation(Vec3::new(x, if self.tenue { y } else { 20.0 }, 3.0)), |d| {
            d.tour([-3.4, 0.0, 0.0], Vec3::X, &[(0.0, 0.0), (0.75, 1.4), (0.95, 3.4), (0.75, 5.4), (0.0, 6.8)], mat("chene"));
            d.tube([-1.4, 0.35, 0.35], [1.4, 0.35, 0.35], 0.62, uni(fil[0], fil[1], fil[2]));
        });
        if self.tenue {
            vif.tube([-7.0, y, 1.3], [x, y, 2.6], 0.10, uni(fil[0], fil[1], fil[2]));
        }
        let peigne = y + 2.4 + if self.tenue { (self.navette * 0.8).cos().abs() * 1.4 } else { 1.4 };
        vif.boite([-9.0, peigne, 1.4], [9.0, peigne + 1.0, 2.2], mat("pin"));
        vif.boite([-9.0, peigne + 3.0, 1.4], [9.0, peigne + 4.0, 2.2], mat("pin"));
        for k in 0..18 {
            let x = -8.2 + k as f32 * 0.965;
            vif.tube([x, peigne + 0.8, 1.8], [x, peigne + 3.2, 1.8], 0.08, acier());
        }
        g.debut(vue);
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, (Vec3::new(0.0, 22.0, 0.0), 47.0, 0.20, -0.16), 1, &|d, _, _| {
            let (chene, pin) = (mat("chene"), mat("pin"));
            for x in [-12.0, 12.0] {
                d.boite([x - 1.0, 0.0, -1.0], [x + 1.0, 44.0, 1.0], chene);
                d.boite([x - 1.0, 0.0, -9.0], [x + 1.0, 2.0, 9.0], chene);
                d.tube([x, 2.0, -8.0], [x, 20.0, -0.6], 0.7, chene);
            }
            for (y, z, q) in [(41.0, 0.0, 1.5), (8.2, 0.0, 1.7)] {
                d.tube([-12.0, y, z], [12.0, y, z], q, pin);
            }
            d.boite([-13.0, 43.6, -1.4], [13.0, 45.4, 1.4], chene);
            // Les fils tendus.
            for k in 0..29 {
                let x = -7.0 + k as f32 * 0.5;
                d.tube([x, 8.6, 0.6], [x, 40.8, 0.6], 0.05, mat("coton"));
            }
            // Deux tabourets : la teinture, le carton du motif.
            for x in [-16.0, 16.0] {
                d.boite([x - 4.2, 5.4, 2.8], [x + 4.2, 6.4, 11.2], pin);
                for (a, z) in [(-3.4, 3.6), (3.4, 3.6), (-3.4, 10.4), (3.4, 10.4)] {
                    d.tube([x + a * 1.1, 0.0, z], [x + a, 5.4, z], 0.5, pin);
                }
            }
        }, (vif, Meca::default()), self.tenue);
        // Lancer la navette : aller et venir d'un bord a l'autre.
        let ecran = |p: Vec3| crate::scene::a_l_ecran(&vu.vp, vue, p);
        if let (Some(a), Some(z)) = (ecran(Vec3::new(-10.0, y, 3.0)), ecran(Vec3::new(10.0, y, 3.0))) {
            let m = g.inp.mouse;
            let id = num("navette", 0);
            let large = (z.0 - a.0).abs().max(1.0);
            let sur = g.sur(vue) && self.besace.main.libre() && c.sort.is_some() && m.0 > a.0.min(z.0) - g.p(16.0) && m.0 < a.0.max(z.0) + g.p(30.0) && ecran(Vec3::new(0.0, 8.0, 1.0)).zip(ecran(Vec3::new(0.0, 40.0, 1.0))).is_some_and(|(q, h)| m.1 < q.1 && m.1 > h.1);
            if sur && g.inp.lmb_click && g.mem.tenu == 0 {
                g.mem.tenu = id;
                self.tenue = true;
            }
            self.tenue &= g.inp.lmb && c.sort.is_some();
            if sur || self.tenue {
                g.curseur = 1;
            }
            if self.tenue {
                self.navette = (((m.0 - a.0) / (z.0 - a.0)) * 20.0 - 10.0).clamp(-10.0, 10.0);
            }
            if self.va.suivre(g, self.tenue, large, 7.0, c.sort) {
                prendre(b);
                self.tenue = false;
            }
        }
        let motifs = Self::motifs(&c.craft);
        let plein = toile.is_some_and(|s| nobori::count(s.art) >= nobori::MAX_LAYERS);
        let (t, col) = if toile.is_none() {
            ("Tends une bannière sur le métier.", TEXTE)
        } else if plein {
            ("Six motifs : elle n'en prendra pas plus.", ORANGE)
        } else if teinte.is_none() {
            ("Pose une teinture sur le tabouret.", TEXTE)
        } else if c.sort.is_none() {
            ("Choisis un motif.", TEXTE)
        } else {
            ("Tiens le clic et passe la navette d'un bord à l'autre.", VERT)
        };
        conseiller(g, vue, &mot(t), col);
        g.fin();

        // Les motifs, chacun sur son etoffe.
        let couleur = teinte.and_then(|s| dyes::dye_color(s.id)).unwrap_or(dyes::WHITE);
        let zone = [o.x, o.y, o.w, o.bas - o.y - g.p(20.0)];
        if motifs.is_empty() {
            g.dans([zone[0], zone[1], zone[2], g.p(14.0)], &mot("Motifs"), PALE, false);
        }
        let (e, h) = (g.p(24.0), g.p(42.0));
        let col = ((zone[2] - g.p(5.0)) / e).max(1.0) as usize;
        g.debut(zone);
        let d = g.defiler(num("motifs", 0), zone, motifs.len().div_ceil(col) as f32 * h);
        for (k, m) in motifs.iter().enumerate() {
            let q = [zone[0] + (k % col) as f32 * e, zone[1] + (k / col) as f32 * h - d, e - g.p(2.0), h - g.p(2.0)];
            if q[1] > zone[1] + zone[3] || q[1] + q[3] < zone[1] {
                continue;
            }
            let ici = c.motif == Some(*m);
            g.rond(q, 4.0, if ici { BLEU } else if g.sur(q) { SURVOL } else { PANNEAU });
            let base = toile.and_then(|s| nobori::banner(s.id)).unwrap_or(dyes::GRAY);
            g.ui.cloth(q[0] + g.p(3.0), q[1] + g.p(4.0), g.p(16.0), if base == couleur { if couleur == dyes::GRAY { dyes::WHITE } else { dyes::GRAY } } else { base }, nobori::pack(&[(*m, couleur)]));
            g.aide(num("motif", k), q, &crate::redire(nobori::NAMES[*m as usize].to_string()));
            if g.clic(q) {
                b.envois.push(ClientMsg::Loom { pattern: *m });
            }
        }
        g.fin();
        if o.pied(g, "Reprendre l'étoffe", if toile.is_some() { Genre::Simple } else { Genre::Eteint }) {
            super::cases::porter(b, SlotRef::Craft(0), None, 255);
        }
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|s| (0..3).any(|k| nobori::loom_accepts(k, s.id)), "Rien ici pour tisser : une bannière, une teinture.");
        if let Some(d) = self.besace.main.suivre(g) {
            let k = (0..3u8).find(|k| nobori::loom_accepts(*k, d.st.id)).unwrap_or(0) as usize;
            la_ou_il_faut(g, &d, self.besace.combien(g, &d), vue, r, &places[k], b);
        }
        b.cases = Some(c);
    }
}
/// Chaque chose n'a qu'une place : on la lache dans la vue, elle y va.
fn la_ou_il_faut(g: &Gui, d: &Depot, n: u8, vue: Rect, r: Rect, p: &Place, b: &mut Commun) {
    let ici = crate::fenetres::dedans(g.inp.mouse, vue).then_some(p);
    deposer(g, d, n, vue, r, ici, b);
}

// ---- La table a cartes ----

#[derive(Default)]
pub struct Cartes {
    etal: Etalage,
    besace: Besace,
    va: Va,
    tenue: bool,
}
impl Banc for Cartes {
    fn nom(&self) -> String {
        items::name(shared::ezu::EZUDAI as items::Id)
    }
    fn icone(&self) -> &'static Dessin {
        &PLIEE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let la = |k: usize| c.craft.get(k).copied().flatten();
        let (carte, ajout) = (la(0), la(1));
        const H: f32 = 15.4;
        let places = vec![
            Place { nom: "La carte", ..Place::neuve(SlotRef::Craft(0), None, Vec3::new(-3.0, H, 0.0), 13.0) },
            Place { nom: "Du papier, une carte vierge ou un panneau", ..Place::neuve(SlotRef::Craft(1), ajout, Vec3::new(16.0, H, 3.0), 6.0) },
        ];
        let quoi = match (ajout.map(|s| s.id), c.sort) {
            (Some(items::WASHI), Some(_)) => 1,
            (Some(items::EZU_SHIRO), Some(_)) => 2,
            (Some(_), Some(_)) => 3,
            _ => 0,
        };
        let mut vif = Meca::default();
        let uv = carte.and_then(|s| crate::ezu::rect(s.art as u32));
        let part = if quoi > 0 { self.va.fait } else { 0.0 };
        let papier = uni(0.90, 0.84, 0.70);
        let feuille = |d: &mut Meca, x: f32, y: f32, e: f32, uv: Option<[f32; 4]>, part: f32| {
            d.boite([x - e - 0.8, y, -e - 0.8], [x + e + 0.8, y + 0.08, e + 0.8], papier);
            if let Some(q) = uv {
                // Dessinee jusque-la.
                let v = q[1] + (q[3] - q[1]) * part;
                d.toile(Vec3::new(x - e, y + 0.12, -e + 2.0 * e * part), Vec3::X * 2.0 * e, -Vec3::Z * 2.0 * e * part.max(1e-3), [q[0], q[1], q[2], v], uni(1.0, 1.0, 1.0));
            }
        };
        if carte.is_some() {
            match quoi {
                // Agrandie, elle devient le milieu d'une feuille deux fois plus large.
                1 => {
                    feuille(&mut vif, -3.0, H, 11.0, None, 0.0);
                    let e = 11.0 - 5.5 * part;
                    feuille(&mut vif, -3.0, H + 0.1, e, uv, 1.0);
                }
                2 => {
                    feuille(&mut vif, -3.0, H, 8.6, uv, 1.0);
                    feuille(&mut vif, 5.0, H + 0.2, 8.6, uv, part);
                }
                _ => feuille(&mut vif, -3.0, H, 11.0, uv, 1.0),
            }
            if quoi == 3 {
                // Le panneau de verre qui la fige glisse par-dessus.
                let x = 22.0 * (1.0 - part);
                vif.boite([-15.0 + x, H + 0.5, -12.0], [9.0 + x, H + 0.8, 12.0], uni(0.70, 0.86, 0.92).luit(0.3));
            }
        }
        // La plume : elle suit la main sur le papier.
        let mut plume = Vec3::new(17.0, H + 0.8, -7.0);
        g.debut(vue);
        let cadre = (Vec3::new(1.0, H - 2.0, 1.0), 34.0, 0.0, -1.02);
        let occupe = self.tenue;
        let id = num("plume", 0);
        // (Ou en est la main se lit avant de dessiner.)
        if self.tenue {
            let (m, q) = (g.inp.mouse, vue);
            plume = Vec3::new(((m.0 - q[0]) / q[2] - 0.5) * 34.0, H + 0.3, ((m.1 - q[1]) / q[3] - 0.5) * 34.0);
        }
        vif.dans(Mat4::from_translation(plume) * Mat4::from_rotation_z(-0.5) * Mat4::from_rotation_x(0.35), |d| {
            d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(0.0, 0.0), (0.28, 1.3), (0.34, 2.0), (0.22, 8.0), (0.0, 8.4)], mat("plume"));
            d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(0.0, 0.0), (0.24, 1.2), (0.0, 1.5)], uni(0.05, 0.05, 0.08));
        });
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, cadre, 1, &|d, _, _| {
            let (chene, laiton) = (mat("chene"), mat("laiton"));
            d.boite([-24.0, H - 1.4, -15.0], [24.0, H - 0.02, 15.0], chene);
            for (x, z) in [(-22.0, -13.0), (22.0, -13.0), (-22.0, 13.0), (22.0, 13.0)] {
                d.boite([x - 1.2, 0.0, z - 1.2], [x + 1.2, H - 1.4, z + 1.2], chene);
            }
            // L'encrier, le compas, la regle.
            d.tour([19.0, H, -8.5], Vec3::Y, &[(0.0, 0.0), (1.8, 0.0), (1.8, 1.8), (0.9, 2.4), (0.9, 3.0), (0.6, 3.0), (0.6, 1.4), (0.0, 1.4)], uni(0.10, 0.14, 0.24));
            d.boite([-22.0, H, 10.0], [-4.0, H + 0.3, 12.0], laiton);
            for s in [-1.0, 1.0] {
                d.tube([-19.0, H + 0.3, -8.0], [-19.0 + s * 1.8, H + 0.3, 0.0], 0.24, laiton);
            }
            d.boule([-19.0, H + 0.4, -8.2], 0.6, laiton);
        }, (vif, Meca::default()), occupe);
        // Dessiner : la main va et vient sur la feuille.
        let sur = g.sur(vue) && quoi > 0 && self.besace.main.libre() && vu.place != Some(1);
        if sur && g.inp.lmb_click && g.mem.tenu == 0 {
            g.mem.tenu = id;
            self.tenue = true;
        }
        self.tenue &= g.inp.lmb && quoi > 0;
        if sur || self.tenue {
            g.curseur = 1;
        }
        if self.va.suivre(g, self.tenue, vue[2] * 0.4, 5.0, c.sort) {
            prendre(b);
            self.tenue = false;
        }
        if self.tenue {
            anneau(g, (g.inp.mouse.0 + g.p(14.0), g.inp.mouse.1 - g.p(14.0)), g.p(7.0), self.va.fait, VERT);
        }
        let info = carte.and_then(|s| crate::ezu::info(s.art as u32));
        let (t, col) = if carte.is_none() {
            ("Déroule une carte sur la table.", TEXTE)
        } else if ajout.is_none() {
            ("Du papier l'agrandit, une carte vierge la copie, un panneau la fige.", TEXTE)
        } else {
            match quoi {
                1 => ("Tiens le clic et dessine : elle s'agrandit.", VERT),
                2 => ("Tiens le clic et recopie-la.", VERT),
                3 => ("Tiens le clic et glisse le panneau : elle ne changera plus.", VERT),
                _ => ("Cette carte ne peut pas l'être.", ORANGE),
            }
        };
        conseiller(g, vue, &mot(t), col);
        g.fin();

        if let Some((echelle, figee, lieu)) = info {
            o.dire(g, "Un côté", &format!("{} m", 128u32 << echelle), TEXTE);
            o.dire(g, "Échelle", &format!("1 : {}", 1000u32 << echelle), TEXTE);
            if let Some([la, lo]) = lieu {
                o.dire(g, "Son milieu", &format!("{:.3}° {} {:.3}° {}", la.abs(), if la >= 0.0 { "N" } else { "S" }, lo.abs(), if lo >= 0.0 { "E" } else { "O" }), TEXTE);
            }
            if figee {
                o.dire(g, "Figée", &mot("oui"), JAUNE);
            }
        }
        if o.pied(g, "Rouler la carte", if carte.is_some() { Genre::Simple } else { Genre::Eteint }) {
            super::cases::porter(b, SlotRef::Craft(0), None, 255);
        }
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|s| (0..2).any(|k| shared::ezu::table_accepts(k, s.id)), "Rien ici pour dessiner : une carte, du papier.");
        if let Some(d) = self.besace.main.suivre(g) {
            let k = (0..2u8).find(|k| shared::ezu::table_accepts(*k, d.st.id)).unwrap_or(0) as usize;
            la_ou_il_faut(g, &d, self.besace.combien(g, &d), vue, r, &places[k], b);
        }
        b.cases = Some(c);
    }
}

// ---- Le phare ----

#[derive(Default)]
pub struct Phare {
    etal: Etalage,
    besace: Besace,
    /// Le verre pose devant la flamme, et le second.
    choix: Option<(Option<shared::effects::Kind>, u8)>,
}
fn teinte(k: shared::effects::Kind) -> [f32; 3] {
    shared::effects::def_of(k).map_or([1.0; 3], |d| [16, 8, 0].map(|s| (d.color >> s & 255) as f32 / 255.0))
}
impl Banc for Phare {
    fn nom(&self) -> String {
        mot("Phare")
    }
    fn icone(&self) -> &'static Dessin {
        &LANTERNE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let (etages, meta) = c.toro;
        let allume = (toro::primary(meta), toro::secondary(meta));
        let (mut un, mut deux) = self.choix.unwrap_or(allume);
        let paye = c.craft.first().copied().flatten();
        let places = vec![Place { nom: "L'offrande", ..Place::neuve(SlotRef::Craft(0), paye, Vec3::new(0.0, 11.4, 9.5), 3.8) }];
        // La flamme tourne dans ses verres, de la couleur de ce qui est choisi.
        let (mut vif, mut clair) = (Meca::default(), Meca::default());
        let q = un.map_or([1.0, 0.92, 0.72], teinte);
        let feu = etages > 0;
        let cle = (etages as u64) << 8;
        let t = g.t;
        let o_ = Vec3::new(0.0, 22.0, 0.0);
        vif.boule(o_, 1.5, if feu { uni(1.0, 0.95, 0.8).luit(1.0) } else { uni(0.35, 0.34, 0.32) });
        for (k, (y, r)) in [(-6.4, 3.4f32), (-4.4, 5.0), (-2.2, 5.9), (0.0, 6.2), (2.2, 5.9), (4.4, 5.0), (6.4, 3.4)].into_iter().enumerate() {
            let v = uni(0.55 + 0.45 * q[0], 0.55 + 0.45 * q[1], 0.55 + 0.45 * q[2]).luit(if feu { 0.55 } else { 0.1 }).voile(0.34);
            clair.tour(o_ + Vec3::Y * (y - 0.95), Vec3::Y, &[(r - 0.5, 0.0), (r, 0.4), (r, 1.5), (r - 0.5, 1.9)], v);
            let _ = k;
        }
        if feu {
            for k in 0..2 {
                let a = t * 0.7 + k as f32 * std::f32::consts::PI;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let n = Vec3::new(-a.sin(), 0.0, a.cos());
                let (a0, z0) = ([q[0], q[1], q[2], 0.42], [q[0], q[1], q[2], 0.0]);
                for (e, f) in [(n, n), (Vec3::Y, Vec3::Y)] {
                    super::four::quad(&mut clair.v, [o_ - e * 1.2, o_ + e * 1.2, o_ + d * 30.0 + f * 5.0, o_ + d * 30.0 - f * 5.0], [a0, a0, z0, z0]);
                }
            }
        }
        g.debut(vue);
        let _ = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, (Vec3::new(0.0, 17.0, 0.0), 42.0, 0.35, -0.20), cle, &|d, _, _| {
            let (pierre, laiton, fer) = (mat("granite"), mat("laiton"), acier());
            // La pyramide qui le porte, etage par etage : eteints, ils manquent.
            for k in 0..4u8 {
                let (r, y) = (15.0 - k as f32 * 2.6, k as f32 * 2.0);
                let m = if k < etages { mat("or") } else { pierre.teinte(0.45, 0.47, 0.52) };
                d.boite([-r, y, -r], [r, y + 2.0, r], m);
            }
            d.tour([0.0, 8.0, 0.0], Vec3::Y, &[(5.4, 0.0), (4.4, 1.0), (4.4, 4.0), (6.6, 5.6), (0.0, 5.6)], pierre);
            d.boite([-2.6, 8.0, 7.2], [2.6, 11.4, 11.8], pierre);
            d.tour([0.0, 11.4, 9.5], Vec3::Y, &[(0.0, 0.0), (2.2, 0.02), (2.5, 0.4), (2.2, 0.4)], laiton);
            // Sa cage.
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU + 0.2;
                let p = Vec3::new(a.cos() * 7.0, 13.6, a.sin() * 7.0);
                d.tube(p, p + Vec3::Y * 17.0, 0.28, fer);
            }
            for y in [13.6, 30.2] {
                d.tour([0.0, y, 0.0], Vec3::Y, &[(6.6, 0.0), (7.5, 0.0), (7.5, 0.8), (6.6, 0.8), (6.6, 0.0)], fer);
            }
            d.tour([0.0, 31.0, 0.0], Vec3::Y, &[(7.8, 0.0), (6.0, 2.4), (2.4, 4.4), (0.6, 5.0), (0.6, 7.0), (0.0, 7.4)], mat("cuivre"));
        }, (vif, clair), false);
        let pret = paye.is_some() && toro::valid(etages, un, deux);
        let (t, col) = if etages == 0 {
            ("Il lui faut une pyramide de métal précieux dessous.", ORANGE)
        } else if un.is_none() {
            ("Choisis un verre : il donne son pouvoir à la lumière.", TEXTE)
        } else if paye.is_none() {
            ("Pose une offrande dans la coupelle : un lingot ou une gemme.", TEXTE)
        } else {
            ("Tout est prêt : allume.", VERT)
        };
        conseiller(g, vue, &mot(t), col);
        g.fin();

        o.dire(g, "Étages de la pyramide", &format!("{etages} / {}", toro::MAX), if etages > 0 { TEXTE } else { ORANGE });
        if etages > 0 {
            o.dire(g, "Il porte à", &format!("{:.0} m", toro::range(etages)), TEXTE);
        }
        o.y += g.p(5.0);
        let h = g.p(17.0);
        let verre = |g: &mut Gui, o: &mut Colonne, nom: String, k: shared::effects::Kind, ouvert: Option<u8>, ici: bool| {
            let q = [o.x, o.y, o.w, h - g.p(2.0)];
            let c = teinte(k);
            g.rond(q, 4.0, if ici { NUANCE } else if g.sur(q) && ouvert.is_none() { SURVOL } else { PANNEAU });
            g.rond([q[0] + g.p(4.0), q[1] + g.p(3.0), g.p(9.0), g.p(9.0)], 4.5, if ouvert.is_none() { [c[0], c[1], c[2], 1.0] } else { voile([c[0], c[1], c[2], 1.0], 0.25) });
            g.dans([q[0] + g.p(18.0), q[1], q[2] - g.p(22.0), q[3]], &nom, if ouvert.is_none() { TEXTE } else { PALE }, false);
            if let Some(n) = ouvert {
                let t = mots("étage {}", &[&n.to_string()]);
                let l = g.large(&t);
                g.dans([q[0] + q[2] - l - g.p(5.0), q[1], l + g.k, q[3]], &t, PALE, false);
            }
            o.y += h;
            ouvert.is_none() && g.clic(q)
        };
        let nom = |k: shared::effects::Kind| crate::redire(shared::effects::def_of(k).map_or(String::new(), |d| d.name.to_string()));
        for (k, niv) in toro::PRIMARY.iter().zip(toro::PRIMARY_LEVEL) {
            if verre(g, &mut o, nom(*k), *k, (niv > etages).then_some(niv), un == Some(*k)) {
                un = Some(*k);
            }
        }
        o.y += g.p(3.0);
        o.dire(g, "Un second verre", "", DOUX);
        let haut = (etages < toro::MAX).then_some(toro::MAX);
        if verre(g, &mut o, nom(shared::effects::REGENERATION), shared::effects::REGENERATION, haut, deux == toro::REGEN) {
            deux = if deux == toro::REGEN { 0 } else { toro::REGEN };
        }
        if let Some(k) = un {
            if verre(g, &mut o, format!("{} II", nom(k)), k, haut, deux == toro::DOUBLE) {
                deux = if deux == toro::DOUBLE { 0 } else { toro::DOUBLE };
            }
        }
        self.choix = Some((un, deux));
        if o.pied(g, "Allumer", if pret { Genre::Fort } else { Genre::Eteint }) {
            b.envois.push(ClientMsg::Toro { primary: un, secondary: deux });
        }
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|s| toro::payment(s.id), "Rien à offrir : un lingot ou une gemme.");
        if let Some(d) = self.besace.main.suivre(g) {
            la_ou_il_faut(g, &d, 1, vue, r, &places[0], b);
        }
        b.cases = Some(c);
    }
}

#[cfg(test)]
pub fn essais() -> Vec<super::cases::Cases> {
    use shared::proto::WindowKind;
    let mut l = Vec::new();
    let mut c = super::cases::Cases::neuves(WindowKind::Loom, shared::blocks::LOOM, 0);
    let art = nobori::pack(&[(nobori::CIRCLE, dyes::RED)]);
    c.craft = vec![Some(Stack { art, ..Stack::new(dyes::banner(dyes::WHITE), 3) }), Some(Stack::new(dyes::dye(dyes::BLUE), 5)), None];
    c.motif = Some(nobori::TRIANGLES_BOTTOM);
    c.sort = nobori::woven(c.craft[0], c.craft[1], c.motif);
    l.push(c);
    l.push(super::cases::Cases::neuves(WindowKind::Loom, shared::blocks::LOOM, 0));
    let mut c = super::cases::Cases::neuves(WindowKind::Cartography, shared::ezu::EZUDAI, 0);
    c.craft = vec![Some(Stack { art: 3, ..Stack::new(items::EZU, 1) }), Some(Stack::new(items::EZU_SHIRO, 4))];
    c.sort = Some(Stack { art: 3, ..Stack::new(items::EZU, 2) });
    l.push(c);
    let mut c = super::cases::Cases::neuves(WindowKind::Beacon, toro::TORO, 0);
    (c.toro, c.craft) = ((4, toro::meta(Some(shared::effects::SPEED), toro::REGEN)), vec![Some(Stack::new(items::DIAMOND, 1))]);
    l.push(c);
    l
}

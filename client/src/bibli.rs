//! L'application « Bibliotheque » : les schemas que chacun publie. Un schema n'est pas l'objet : c'est de quoi le refaire, etape par
//! etape, avec ses matieres, la machine qu'il faut et ses cubes en transparence. On le monte, on en parle, on l'ameliore.
use crate::batir::{dit_corps, panneaux_utiles::*};
use crate::bureau::{self, Commun, Genre as App};
use crate::fenetres::{self as fe, ligne, mot, mots, num, teintes::*, Appli, Dessin, Genre, Gui, Rect};
use crate::scene::longueur;
use shared::ateliers::{self as at, Demande, Fiche};
use shared::science::matieres::matiere;
use shared::science::plan::Corps;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Bibli {
    cherche: String,
    /// 0 : tout ; puis « a l'aide », « les miens », « ceux que j'aime » ; ensuite les categories.
    rayon: usize,
    tri: usize,
    ouvert: Option<u32>,
    onglet: usize,
    angle: f32,
    propos: String,
    sorte: usize,
    /// L'etape montree dans la vue : toutes, ou jusqu'a celle-ci.
    etape: Option<usize>,
    vue: Option<(u32, Option<usize>, crate::scene::Vignette)>,
    retirer: bool,
    message: (String, f32),
}
const RAYONS: [&str; 4] = ["Tous les schémas", "Besoin d'aide", "Les miens", "Ceux que j'aime"];
const TRIS: [&str; 4] = ["Les plus récents", "Les plus aimés", "Les plus montés", "Par nom"];

fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
/// Il y a combien de temps.
fn il_y_a(quand: u64) -> String {
    let s = maintenant().saturating_sub(quand);
    if s < 120 { mot("à l'instant") } else if s < 7200 { mots("il y a {} min", &[&(s / 60).to_string()]) } else if s < 172_800 { mots("il y a {} h", &[&(s / 3600).to_string()]) } else { mots("il y a {} jours", &[&(s / 86_400).to_string()]) }
}

impl Bibli {
    fn voulus(&self, b: &Commun) -> Vec<Fiche> {
        let c = bureau_nu(&self.cherche);
        let mut l: Vec<Fiche> = b.fiches.iter().filter(|f| match self.rayon {
            0 => true,
            1 => f.genre == 1,
            2 => f.mien,
            3 => f.jaime,
            k => f.categorie as usize == k - RAYONS.len(),
        }).filter(|f| c.is_empty() || bureau_nu(&format!("{} {} {}", crate::redire(f.nom.clone()), f.auteur, crate::redire(f.description.clone()))).contains(&c)).cloned().collect();
        match self.tri {
            0 => l.sort_by_key(|f| std::cmp::Reverse((f.quand, f.id))),
            1 => l.sort_by_key(|f| std::cmp::Reverse((f.aiment, f.id))),
            2 => l.sort_by_key(|f| std::cmp::Reverse((f.montages, f.id))),
            _ => l.sort_by_key(|f| bureau_nu(&crate::redire(f.nom.clone()))),
        }
        l
    }

    fn grille(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let h = g.p(fe::LIGNE);
        // La recherche et l'ordre.
        let haut = [r[0], r[1], r[2], h + g.p(8.0)];
        g.plein(haut, PANNEAU);
        let lt = g.p(110.0);
        g.champ(num("bibli", 0), [r[0] + g.p(4.0), r[1] + g.p(4.0), r[2] - lt - g.p(12.0), h], &mut self.cherche, &mot("Chercher un schéma, un auteur"), 40);
        let tri = self.tri;
        if let Some(k) = g.deroulante(num("tri", 0), [r[0] + r[2] - lt - g.p(4.0), r[1] + g.p(4.0), lt, h], &mot(TRIS[tri]), &|| TRIS.iter().enumerate().map(|(k, t)| ligne(k as u32, t).coche(k == tri)).collect()) {
            self.tri = k as usize;
        }
        let zone = [r[0], r[1] + haut[3], r[2], r[3] - haut[3]];
        let l = self.voulus(b);
        if l.is_empty() {
            g.long([zone[0] + g.p(12.0), zone[1] + g.p(12.0), zone[2] - g.p(24.0), 0.0], &mot("Aucun schéma ici. À l'atelier, menu Fichier, « Publier dans la bibliothèque » : le tien sera le premier."), PALE);
            return;
        }
        let marge = g.p(6.0);
        let n = ((zone[2] - marge) / g.p(118.0)).floor().max(1.0);
        let lc = ((zone[2] - marge * (n + 1.0) - g.p(4.0)) / n).floor();
        let hc = (lc * 0.62).floor() + g.p(36.0);
        let rangs = (l.len() as f32 / n).ceil();
        let d = g.defiler(num("fiches", self.rayon), zone, rangs * (hc + marge) + marge);
        g.debut(zone);
        for (i, f) in l.iter().enumerate() {
            let q = [zone[0] + marge + (i % n as usize) as f32 * (lc + marge), zone[1] + marge + (i / n as usize) as f32 * (hc + marge) - d, lc, hc];
            if q[1] + hc < zone[1] || q[1] > zone[1] + zone[3] {
                continue;
            }
            let sur = g.sur(q);
            g.plein(q, if sur { BOUTON } else { PANNEAU });
            let v = [q[0], q[1], lc, hc - g.p(36.0)];
            g.plein(v, NUIT);
            match b.schemas.get(&f.id) {
                Some(s) => s.vignette.montrer(g, v, if sur { self.angle * 1.6 } else { 0.7 }, [0.085, 0.095, 0.115]),
                None => b.lire(f.id),
            }
            g.cadre(q, if sur { BLEU } else { BORD });
            if f.genre > 0 {
                let t = mot(at::GENRES[f.genre as usize % 3]);
                let e = [q[0] + g.p(3.0), q[1] + g.p(3.0), g.large(&t) + g.p(6.0), g.p(11.0)];
                g.plein(e, if f.genre == 1 { ORANGE } else { PALE });
                g.dans(e, &t, [0.08, 0.08, 0.1, 1.0], true);
            }
            let y = v[1] + v[3] + g.p(3.0);
            let x = q[0] + g.p(4.0);
            let l = lc - g.p(8.0);
            g.dans([x, y, l, g.p(10.0)], &crate::redire(f.nom.clone()), TEXTE, false);
            g.dans([x, y + g.p(11.0), l, g.p(10.0)], &crate::redire(f.auteur.clone()), DOUX, false);
            let t = longueur(f.taille.iter().max().copied().unwrap_or(0) as f64 * 1e-9);
            g.dans([x, y + g.p(21.0), l, g.p(10.0)], &t, PALE, false);
            let mut x = q[0] + lc - g.p(4.0);
            for (d, n) in [(&fe::MARTEAU, f.montages), (&fe::BULLE, f.propos), (&fe::COEUR, f.aiment)] {
                let t = n.to_string();
                x -= g.large(&t);
                g.txt(x, y + g.p(22.0), &t, DOUX);
                x -= g.p(10.0);
                g.dessin(x, y + g.p(21.0), d, if std::ptr::eq(d, &fe::COEUR) && f.jaime { ROUGE } else { PALE });
                x -= g.p(4.0);
            }
            if g.clic(q) {
                (self.ouvert, self.onglet, self.etape, self.retirer) = (Some(f.id), 0, None, false);
            }
        }
        g.fin();
    }

    /// Un schema ouvert : sa vue a gauche, tout ce qu'il faut pour le refaire a droite.
    fn detail(&mut self, g: &mut Gui, r: Rect, f: &Fiche, b: &mut Commun) {
        b.lire(f.id);
        let h = g.p(fe::LIGNE);
        let haut = [r[0], r[1], r[2], h + g.p(6.0)];
        g.plein(haut, PANNEAU);
        let t = format!("< {}", mot("Tous les schémas"));
        if g.bouton([r[0] + g.p(3.0), r[1] + g.p(3.0), g.large(&t) + g.p(10.0), h], &t, Genre::Simple) {
            self.ouvert = None;
            return;
        }
        let x = r[0] + g.large(&t) + g.p(22.0);
        let nom = crate::redire(f.nom.clone());
        g.dans([x, r[1] + g.p(3.0), r[0] + r[2] - x - g.p(4.0), h], &format!("{nom}  ·  {}  ·  {}", crate::redire(f.auteur.clone()), il_y_a(f.quand)), TEXTE, false);
        let corps = [r[0], r[1] + haut[3], r[2], r[3] - haut[3]];
        let lg = (corps[2] * 0.52).floor();
        let boutons = g.p(34.0);
        let vue = [corps[0], corps[1], lg, corps[3] - boutons];
        let s = b.schemas.get(&f.id).map(|s| (s.ouvrage.clone(), s.propos.clone()));
        g.plein(vue, NUIT);
        let Some((o, propos)) = s else {
            g.dans(vue, &mot("Le schéma arrive…"), PALE, true);
            return;
        };
        // La vue : on la tourne en la tirant ; sinon elle tourne seule.
        let id = num("tourne", 0);
        if let Some((dx, _)) = g.tirer(id, vue) {
            self.angle -= dx * 0.01;
            g.mem.pris = g.inp.mouse;
        }
        if self.vue.as_ref().is_none_or(|v| v.0 != f.id || v.1 != self.etape) {
            let v = match self.etape {
                None => b.schemas[&f.id].vignette.clone(),
                Some(e) => {
                    let mut x = (*o).clone();
                    for i in 0..x.cases.len() {
                        if x.quand[i] as usize > e {
                            x.cases[i] = 0;
                        }
                    }
                    crate::scene::Vignette::de(&x)
                }
            };
            self.vue = Some((f.id, self.etape, v));
        }
        if let Some(v) = &self.vue {
            v.2.montrer(g, vue, self.angle, [0.085, 0.095, 0.115]);
        }
        let t: Vec<String> = f.taille.iter().map(|t| longueur(*t as f64 * 1e-9)).collect();
        g.txt(vue[0] + g.p(5.0), vue[1] + g.p(5.0), &t.join(" × "), [0.75, 0.8, 0.9, 0.9]);
        g.txt(vue[0] + g.p(5.0), vue[1] + g.p(16.0), &format!("{}  ·  {}", mots("{} cubes de {}", &[&f.cubes.to_string(), &longueur(f.pas as f64 * 1e-9)]), kilos(f.kilos)), [0.6, 0.65, 0.75, 0.9]);
        // Ce qu'on peut en faire.
        let y = vue[1] + vue[3] + g.p(3.0);
        g.plein([corps[0], vue[1] + vue[3], lg, boutons], PANNEAU);
        let tiers = ((lg - g.p(14.0)) / 3.0).floor();
        let place = |g: &Gui, k: usize, y: f32| [corps[0] + g.p(4.0) + k as f32 * (tiers + g.p(3.0)), y, tiers, h];
        let q = place(g, 0, y);
        if g.bouton(q, &mot("Monter"), Genre::Fort) {
            b.monter = Some((f.id, o.clone()));
            b.demander(Demande::Monter { id: f.id });
        }
        g.aide(num("monter", 0), q, &mot("Le refaire à l'atelier : ses cubes se voient en transparence, étape par étape."));
        let q = place(g, 1, y);
        if g.bouton(q, &mot("Améliorer"), Genre::Simple) {
            b.ouvrir = Some((*o).clone());
            b.ameliore = Some(f.id);
        }
        g.aide(num("ameliorer", 0), q, &mot("En ouvrir une copie, la changer, et publier ta version : elle dira d'où elle vient."));
        let q = place(g, 2, y);
        if g.bouton(q, &mot(if f.jaime { "Je n'aime plus" } else { "J'aime" }), if f.jaime { Genre::Choisi } else { Genre::Simple }) {
            b.demander(Demande::Aimer { id: f.id });
        }
        let y2 = y + h + g.p(3.0);
        let q = place(g, 0, y2);
        if g.bouton(q, &mot("Enregistrer"), Genre::Simple) {
            let t = bureau::garder(&nom, &o);
            self.message = (t.map_or_else(|| mot("L'ouvrage n'a pas pu être gardé."), |f| mots("Gardé dans {}", &[&f])), 6.0);
        }
        g.aide(num("enregistrer", 0), q, &mot("Dans un fichier que tu peux donner à un ami."));
        if f.mien {
            let ge = f.genre as usize % 3;
            if let Some(k) = g.deroulante(num("marquer", 0), place(g, 1, y2), &mot(at::GENRES[ge]), &|| at::GENRES.iter().enumerate().map(|(k, t)| ligne(k as u32, t).coche(k == ge)).collect()) {
                b.demander(Demande::Marquer { id: f.id, genre: k as u8 });
            }
            if g.bouton(place(g, 2, y2), &mot(if self.retirer { "Vraiment ?" } else { "Retirer" }), if self.retirer { Genre::Vif } else { Genre::Simple }) {
                if self.retirer {
                    b.demander(Demande::Retirer { id: f.id });
                    self.ouvert = None;
                }
                self.retirer = !self.retirer;
            }
        }
        // A droite : le plan de construction.
        let d = [corps[0] + lg, corps[1], corps[2] - lg, corps[3]];
        let versions: Vec<&Fiche> = b.fiches.iter().filter(|x| x.de == Some(f.id) || Some(x.id) == f.de).collect();
        let noms = [mot("Présentation"), mot("Étapes"), mot("Matériel"), format!("{} ({})", mot("Discussion"), propos.len())];
        g.onglets([d[0], d[1], d[2], h], &noms, &mut self.onglet);
        let z = [d[0] + g.p(6.0), d[1] + h + g.p(5.0), d[2] - g.p(10.0), d[3] - h - g.p(8.0)];
        match self.onglet {
            0 => {
                let mut l: Vec<(String, fe::Coul)> = Vec::new();
                if f.genre == 1 {
                    l.push((mot("L'auteur demande de l'aide : dis-lui ce que tu en penses, ou publie une version qui marche."), ORANGE));
                }
                l.push((if f.description.is_empty() { mot("Sans description.") } else { crate::redire(f.description.clone()) }, TEXTE));
                l.push((String::new(), TEXTE));
                l.push((mots("Catégorie : {}", &[&mot(at::CATEGORIES[f.categorie as usize % at::CATEGORIES.len()])]), DOUX));
                l.push((mots("Machine : {}", &[&mot(at::MACHINES[f.machine as usize % at::MACHINES.len()].nom)]), DOUX));
                l.push((mots("Monté {} fois, aimé {} fois", &[&f.montages.to_string(), &f.aiment.to_string()]), DOUX));
                let haut = self.phrases(g, "present", [z[0], z[1], z[2], z[3] * if versions.is_empty() { 1.0 } else { 0.62 }], &l);
                if !versions.is_empty() {
                    let mut y = z[1] + haut + g.p(4.0);
                    g.dans([z[0], y, z[2], g.p(10.0)], &mot("Autres versions"), DOUX, false);
                    y += g.p(12.0);
                    for v in versions {
                        let q = [z[0], y, z[2], h];
                        if q[1] + h > z[1] + z[3] {
                            break;
                        }
                        let t = if Some(v.id) == f.de { mots("Vient de « {} », {}", &[&v.nom, &v.auteur]) } else { mots("Améliorée : « {} », {}", &[&v.nom, &v.auteur]) };
                        if g.bouton(q, &t, Genre::Simple) {
                            (self.ouvert, self.etape) = (Some(v.id), None);
                        }
                        y += h + g.p(2.0);
                    }
                }
            }
            1 => {
                let n = o.etapes.len();
                let q = [z[0], z[1], z[2], h];
                if g.bouton(q, &mot("Tout montrer"), if self.etape.is_none() { Genre::Choisi } else { Genre::Simple }) {
                    self.etape = None;
                }
                let zone = [z[0], z[1] + h + g.p(4.0), z[2], z[3] - h - g.p(4.0)];
                let compte = o.compte();
                let large = zone[2] - g.p(20.0);
                let hauts: Vec<f32> = o.etapes.iter().map(|e| g.p(14.0) + if e.note.is_empty() { 0.0 } else { crate::atelier::couper(&crate::redire(e.note.clone()), large, g.k).len() as f32 * g.p(10.0) + g.p(2.0) }).collect();
                let d = g.defiler(num("montage", 0), zone, hauts.iter().sum());
                g.debut(zone);
                let mut y = zone[1] - d;
                for (k, e) in o.etapes.iter().enumerate() {
                    let q = [zone[0], y, zone[2] - g.p(5.0), hauts[k]];
                    if self.etape == Some(k) {
                        g.plein(q, NUANCE);
                    } else if g.sur(q) {
                        g.plein(q, SURVOL);
                    }
                    let c: u32 = compte.iter().filter(|c| c.0 .0 as usize == k).map(|c| *c.1).sum();
                    let t = c.to_string();
                    let lt = g.large(&t);
                    let nom = if e.nom.is_empty() { mots("Étape {}", &[&(k + 1).to_string()]) } else { crate::redire(e.nom.clone()) };
                    g.dans([q[0] + g.p(3.0), y + g.k, q[2] - lt - g.p(10.0), g.p(12.0)], &format!("{}. {nom}", k + 1), TEXTE, false);
                    g.txt(q[0] + q[2] - lt - g.p(2.0), y + g.p(3.0), &t, DOUX);
                    if !e.note.is_empty() {
                        g.long([q[0] + g.p(12.0), y + g.p(13.0), large, 0.0], &crate::redire(e.note.clone()), DOUX);
                    }
                    if g.clic(q) {
                        self.etape = (self.etape != Some(k)).then_some(k);
                    }
                    y += hauts[k];
                }
                g.fin();
                let _ = n;
            }
            2 => {
                // Le procede de sa machine, puis la matiere au kilo et les cubes un a un.
                let m = &at::MACHINES[f.machine as usize % at::MACHINES.len()];
                let mut l: Vec<(String, fe::Coul)> = vec![(mot(m.nom), JAUNE), (mot(m.metier), DOUX)];
                l.extend(m.procede.iter().enumerate().map(|(k, p)| (format!("{}. {}", k + 1, mot(p)), TEXTE)));
                if m.watts > 0.0 {
                    l.push((mots("Énergie : {}, soit {} à pleine puissance", &[&shared::science::grandeur(m.energie(&o), "J"), &duree(m.energie(&o) / m.watts)]), DOUX));
                }
                l.push((String::new(), DOUX));
                l.push((mot("Matière"), JAUNE));
                l.extend(at::cout(&o, 1).into_iter().map(|(k, kg)| (format!("{} : {}", mot(matiere(k).nom), kilos(kg)), TEXTE)));
                l.push((String::new(), DOUX));
                l.push((mot("Cubes"), JAUNE));
                let mut c: BTreeMap<u8, u32> = BTreeMap::new();
                for ((_, k), n) in o.compte() {
                    *c.entry(k).or_default() += n;
                }
                let mut c: Vec<(Corps, u32)> = c.into_iter().map(|(k, n)| (o.corps[k as usize - 1], n)).collect();
                c.sort_by_key(|x| std::cmp::Reverse(x.1));
                l.extend(c.into_iter().map(|(c, n)| (format!("{n} × {}", dit_corps(&c)), TEXTE)));
                self.phrases(g, "materiel", z, &l);
            }
            _ => {
                let bas = h * 2.0 + g.p(6.0);
                let zone = [z[0], z[1], z[2], z[3] - bas];
                let mut l: Vec<(String, fe::Coul)> = Vec::new();
                for p in &propos {
                    let sorte = p.genre as usize % at::PROPOS.len();
                    l.push((format!("{}  ·  {}  ·  {}", p.auteur, mot(at::PROPOS[sorte]), il_y_a(p.quand)), [BLEU, ORANGE, VERT][sorte]));
                    l.push((p.texte.clone(), TEXTE));
                    l.push((String::new(), DOUX));
                }
                if l.is_empty() {
                    l.push((mot("Personne n'a encore rien dit."), PALE));
                }
                self.phrases(g, "propos", zone, &l);
                let y = z[1] + z[3] - bas + g.p(3.0);
                let ls = g.p(74.0);
                let so = self.sorte;
                if let Some(k) = g.deroulante(num("sorte", 0), [z[0], y, ls, h], &mot(at::PROPOS[so]), &|| at::PROPOS.iter().enumerate().map(|(k, t)| ligne(k as u32, t).coche(k == so)).collect()) {
                    self.sorte = k as usize;
                }
                let bon = !self.propos.trim().is_empty();
                let envoi = g.bouton([z[0] + ls + g.p(3.0), y, z[2] - ls - g.p(3.0), h], &mot("Envoyer"), if bon { Genre::Fort } else { Genre::Eteint });
                let entree = g.champ(num("propos", 0), [z[0], y + h + g.p(3.0), z[2], h], &mut self.propos, &mot("Ton message"), at::PROPOS_MAX);
                if (envoi || entree) && bon {
                    b.demander(Demande::Dire { id: f.id, genre: self.sorte as u8, texte: std::mem::take(&mut self.propos).trim().into() });
                }
            }
        }
    }
    /// Des phrases qui defilent ; la hauteur qu'elles prennent.
    fn phrases(&self, g: &mut Gui, id: &str, zone: Rect, l: &[(String, fe::Coul)]) -> f32 {
        let large = zone[2] - g.p(7.0);
        let l: Vec<(String, fe::Coul)> = l.iter().flat_map(|(t, c)| if t.is_empty() { vec![(String::new(), *c)] } else { crate::atelier::couper(t, large, g.k).into_iter().map(|t| (t, *c)).collect() }).collect();
        let haut = l.len() as f32 * g.p(10.0);
        let d = g.defiler(num(id, 2), zone, haut);
        g.debut(zone);
        for (i, (t, c)) in l.iter().enumerate() {
            g.txt(zone[0], zone[1] + i as f32 * g.p(10.0) - d, t, *c);
        }
        g.fin();
        haut.min(zone[3])
    }
}

impl Appli for Bibli {
    fn titre(&self) -> String {
        mot("Bibliothèque de schémas")
    }
    fn icone(&self) -> &'static Dessin {
        &fe::LIVRE
    }
    fn genre(&self) -> App {
        App::Bibli
    }
    fn en_bibli(&mut self) -> Option<&mut Bibli> {
        Some(self)
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        if g.mem.tenu != num("tourne", 0) {
            self.angle += g.dt * 0.4;
        }
        self.message.1 -= g.dt;
        let lg = g.p(112.0);
        let gauche = [r[0], r[1], lg, r[3]];
        g.plein(gauche, NUIT);
        let hl = g.p(14.0);
        let mut y = r[1] + g.p(4.0);
        let noms: Vec<&str> = RAYONS.iter().chain(at::CATEGORIES.iter()).copied().collect();
        for (k, n) in noms.iter().enumerate() {
            if k == RAYONS.len() {
                y += g.p(4.0);
                g.dans([r[0] + g.p(6.0), y, lg, g.p(10.0)], &mot("Catégories"), PALE, false);
                y += g.p(12.0);
            }
            let q = [r[0], y, lg, hl];
            let ici = self.rayon == k && self.ouvert.is_none();
            if ici {
                g.plein(q, NUANCE);
                g.plein([r[0], y, g.p(1.0), hl], BLEU);
            } else if g.sur(q) {
                g.plein(q, SURVOL);
            }
            let c = match k { 0 => b.fiches.len(), 1 => b.fiches.iter().filter(|f| f.genre == 1).count(), 2 => b.fiches.iter().filter(|f| f.mien).count(), 3 => b.fiches.iter().filter(|f| f.jaime).count(), k => b.fiches.iter().filter(|f| f.categorie as usize == k - RAYONS.len()).count() }.to_string();
            let lt = g.large(&c);
            g.dans([q[0] + g.p(6.0), y, lg - lt - g.p(14.0), hl], &mot(n), if ici { TEXTE } else { DOUX }, false);
            g.txt(q[0] + lg - lt - g.p(5.0), y + g.p(3.0), &c, PALE);
            if g.clic(q) {
                (self.rayon, self.ouvert) = (k, None);
            }
            y += hl;
        }
        let q = [r[0] + g.p(4.0), r[1] + r[3] - g.p(18.0), lg - g.p(8.0), g.p(14.0)];
        if g.bouton(q, &mot("Aller à l'atelier"), Genre::Simple) {
            b.lancer = Some(App::Atelier);
        }
        let c = [r[0] + lg, r[1], r[2] - lg, r[3]];
        match self.ouvert.and_then(|id| b.fiches.iter().find(|f| f.id == id).cloned()) {
            Some(f) => {
                self.detail(g, c, &f, b);
                if g.clavier && g.mem.focus == 0 && g.inp.pressed.contains(&winit::keyboard::KeyCode::Escape) {
                    self.ouvert = None;
                    b.echap = true;
                }
            }
            None => {
                self.ouvert = None;
                self.grille(g, c, b);
            }
        }
        if self.message.1 > 0.0 {
            let t = g.court(&self.message.0, c[2] - g.p(20.0));
            let l = g.large(&t) + g.p(12.0);
            let q = [(c[0] + (c[2] - l) / 2.0).floor(), c[1] + c[3] - g.p(22.0), l, g.p(14.0)];
            g.plein(q, NUIT);
            g.dans(q, &t, JAUNE, true);
        }
    }
}

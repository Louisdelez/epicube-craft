//! Le courant dans un bain : ce qu'il y depose, ce qu'il y ronge, les gaz qu'il en tire. Une electrode n'est que ce qui conduit et
//! trempe. Chaque reaction a son seuil, d'apres les potentiels que la nature donne ; au-dela, le courant passe, et Faraday compte
//! les atomes. Une pile n'est rien d'autre : deux metaux dont les seuils different.
use super::*;
use crate::chimie::VIDES;
use crate::matieres::{self, Nature};
use crate::substances::{de, fiches, molaire, Groupe, CL2, CO2, H2, H2O, O2, SUBSTANCES};
use std::sync::OnceLock;

/// Une reaction d'electrode, pour une mole d'electrons. Celles d'une cathode laissent au bain un demi-ion oxyde (ou un chlorure) que
/// celles d'une anode lui reprennent : les deux ensemble se bouclent au gramme pres.
#[derive(Clone, Debug)]
pub struct Voie {
    /// Le seuil (V, du metal au bain), et le courant qui passe au-dela, par volt (S), au plus `max` (A).
    pub seuil: f64,
    pub g: f64,
    pub max: f64,
    /// 1 : le courant va du metal au bain (une anode) ; -1 : du bain au metal.
    pub sens: f64,
    /// Ce qu'elle change au bain et a ses gaz (rang, moles) ; ce qui se pose sur l'electrode, ou la ronge.
    pub bain: Vec<(usize, f64)>,
    pub surface: Option<(usize, f64, Ou)>,
}
/// D'ou vient, ou ou va, ce qui touche une electrode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ou {
    Depot,
    Piece,
    Tas,
}

/// Une electrode : son morceau, son noeud de metal, celui du bain contre sa peau ; ses reactions, et leurs courants (A).
#[derive(Clone, Debug)]
pub struct Trempe {
    pub piece: usize,
    pub morceau: usize,
    pub voies: Vec<Voie>,
    pub courants: Vec<f64>,
    /// Le bain qui la separe des autres (m), et ce qu'il laisse passer d'elle a son milieu (S).
    pub ecart: f64,
    /// Le point le plus bas ou un metal couche au fond la toucherait (m).
    pub bas: f64,
    /// Ce que le tas de metal du fond laisse passer, s'il la touche (S).
    pub tas: f64,
    pub g: f64,
    /// Sa tension sur le bain (V).
    pub u: f64,
}
#[derive(Clone, Debug)]
pub struct Cuve {
    pub ou: P3,
    pub graine: u16,
    pub trempes: Vec<Trempe>,
}

struct Rangs {
    sel: usize,
    soude: usize,
    acide: usize,
    cryolithe: usize,
    alumine: usize,
    neodyme: usize,
    carbone: usize,
    /// Les chlorures fondus et leur metal : (sel, metal).
    chlorures: [(usize, usize); 2],
    /// Les metaux qui ont leur sulfate : (metal, sulfate, potentiel).
    sulfates: [(usize, usize, f64); 3],
}
fn rangs() -> &'static Rangs {
    static T: OnceLock<Rangs> = OnceLock::new();
    T.get_or_init(|| Rangs {
        sel: de("sel"), soude: de("soude"), acide: de("acide_sulfurique"), cryolithe: de("cryolithe"), alumine: de("alumine"), neodyme: de("oxyde_neodyme"), carbone: de("carbone"), chlorures: [(de("sel"), de("sodium")), (de("chlorure_lithium"), de("lithium"))],
        sulfates: [(de("cuivre"), de("sulfate_cuivre"), 0.342), (de("fer"), de("sulfate_fer"), -0.447), (de("zinc"), de("sulfate_zinc"), -0.762)],
    })
}

/// Ce qu'un metal ajoute au seuil de l'hydrogene, et a celui de l'oxygene (V).
fn surtension(mot: &str) -> (f64, f64) {
    match mot {
        "platine" => (0.02, 0.45),
        "nickel" => (0.25, 0.30),
        "or" | "argent" => (0.3, 0.6),
        "fer" | "acier" => (0.35, 0.35),
        "cuivre" | "laiton" | "bronze" => (0.5, 0.45),
        "graphite" | "carbone" => (0.6, 0.8),
        "zinc" => (0.75, 0.6),
        "plomb" | "etain" => (1.0, 0.8),
        "titane" => (0.6, 1.2),
        _ => (0.5, 0.6),
    }
}

/// Un bain qui conduit : sa conductivite (S/m), la nature de ce qui y porte le courant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bain {
    Aqueux,
    Chlorure,
    Oxyde,
}

impl Volume {
    /// Ce que l'eau de ce creux dissout de chaque sel (kg).
    pub fn dissous(&self, k: usize) -> f64 {
        let eau = self.etat.liquide;
        self.charge.as_ref().map_or(0.0, |c| c.kg[k].min(SUBSTANCES[k].soluble * eau))
    }
    /// Jusqu'ou montent les metaux tombes au fond de ce bain (m).
    fn lit_de_metal(&self, nature: Bain) -> f64 {
        let Some(c) = self.charge.as_deref() else { return f64::NEG_INFINITY };
        // (Le sodium et le lithium flottent sur leur sel fondu.)
        let lourd = if nature == Bain::Aqueux { 1000.0 } else { 2100.0 };
        let mut place: f64 = c.present().filter(|x| matches!(SUBSTANCES[x.0].groupe, Groupe::Fer | Groupe::Metal) && SUBSTANCES[x.0].densite > lourd).map(|(k, m)| m / SUBSTANCES[k].densite * (1.0 + (1.0 - c.fondu(k)) * VIDES / (1.0 - VIDES))).sum();
        let y0 = pave() * self.ou[1] as f64;
        for (j, n) in self.couches.iter().enumerate().filter(|c| *c.1 > 0) {
            let v = *n as f64 * cube().powi(3);
            if place < v {
                return y0 + (j as f64 + place / v) * cube();
            }
            place -= v;
        }
        y0 + 1.0
    }
    /// De quoi est fait le bain, et comment il conduit (S/m).
    pub fn bain(&self) -> Option<(Bain, f64)> {
        let c = self.charge.as_deref()?;
        let r = rangs();
        if self.etat.liquide > 0.5 {
            // Les ions se genent d'autant plus qu'ils sont serres (conductivites des tables, a 25 degres ; deux pour cent par degre).
            let litres = self.etat.liquide * self.etat.vl;
            let mut s = 0.0;
            for (k, seul, gene) in [(r.sel, 0.0126, 2500.0), (r.soude, 0.0248, 2400.0), (r.acide, 0.085, 1150.0), (r.sulfates[0].1, 0.0267, 230.0), (r.sulfates[1].1, 0.0267, 230.0), (r.sulfates[2].1, 0.0267, 230.0), (de("natron"), 0.024, 900.0)] {
                let mol = self.dissous(k) / molaire(k) / litres;
                s += seul * mol / (1.0 + mol / gene);
            }
            let s = s * (1.0 + 0.02 * (self.etat.t - 298.0)).clamp(0.3, 3.0);
            return (s > 0.05).then_some((Bain::Aqueux, s));
        }
        let fondu = |g: Groupe| c.fonte.part[g as usize] > 0.6;
        if fondu(Groupe::Sel) {
            let l = [(r.sel, Bain::Chlorure, 360.0), (r.chlorures[1].0, Bain::Chlorure, 580.0), (r.cryolithe, Bain::Oxyde, 220.0), (r.soude, Bain::Oxyde, 240.0)];
            let (k, b, s) = l.into_iter().max_by(|a, b| c.kg[a.0].total_cmp(&c.kg[b.0])).unwrap();
            if c.kg[k] > 0.5 {
                return Some((b, s));
            }
        }
        if fondu(Groupe::Scorie) {
            let m: f64 = (0..SUBSTANCES.len()).filter(|k| c.kg[*k] > 0.0 && SUBSTANCES[*k].groupe == Groupe::Scorie).map(|k| c.kg[k]).sum();
            return (m > 1.0).then_some((Bain::Oxyde, 40.0));
        }
        None
    }
}

/// L'enthalpie libre de cette reaction (J), chaque corps a son activite.
fn g(l: &[(usize, f64)], t: f64) -> f64 {
    l.iter().map(|(k, n)| n * SUBSTANCES[*k].g(t)).sum()
}
/// Les oxydes d'un bain fondu et leur metal, pour une mole d'electrons : (oxyde, moles, metal, moles).
fn oxydes() -> &'static [(usize, f64, usize, f64)] {
    static T: OnceLock<Vec<(usize, f64, usize, f64)>> = OnceLock::new();
    T.get_or_init(|| {
        let o = fiches()[O2].atomes[0].0;
        (H2O + 1..SUBSTANCES.len()).filter(|k| SUBSTANCES[*k].groupe == Groupe::Scorie).filter_map(|k| {
            let [(m, a), (b, n)] = fiches()[k].atomes[..] else { return None };
            let metal = (H2O + 1..SUBSTANCES.len()).find(|i| matches!(fiches()[*i].atomes[..], [(e, _)] if e == m))?;
            (b == o).then_some((k, 1.0 / (2.0 * n), metal, a / (2.0 * n)))
        }).collect()
    })
}

impl Fluides {
    /// Retient les creux ou trempe de quoi mener le courant.
    pub(crate) fn electrifier(&mut self, conduit: impl Fn(usize, usize) -> bool) {
        for v in &mut self.volumes {
            v.electrodes = v.murs.iter().any(|((k, m), _)| conduit(*k, *m));
        }
    }
    /// Ceux-la, quand leur contenu conduit aussi.
    pub(crate) fn conducteurs(&self) -> Vec<(P3, u16)> {
        self.volumes.iter().filter(|v| v.electrodes && v.vif && v.bain().is_some()).map(|v| (v.ou, v.graine)).collect()
    }
    fn cuve(&self, c: &Cuve) -> Option<usize> {
        let s = *self.place.get(&c.ou)?;
        let n = *self.sites[s].vol.get(c.graine as usize)?;
        (n != 0 && n != DEHORS).then(|| self.sites[s].base + n as usize - 1)
    }
    /// Les morceaux que mouille ce creux.
    pub(crate) fn mouilles(&self, ou: P3, graine: u16) -> Vec<(usize, usize)> {
        self.cuve(&Cuve { ou, graine, trempes: Vec::new() }).map_or(Vec::new(), |v| self.volumes[v].murs.iter().map(|m| m.0).collect())
    }

    /// Ce qui separe chacune de ces electrodes (piece, morceau, noeud) des autres, a travers ce creux (m).
    pub(crate) fn ecarts(&self, ou: P3, graine: u16, l: &[(usize, usize, usize)]) -> Vec<(f64, f64)> {
        let Some(n) = self.cuve(&Cuve { ou, graine, trempes: Vec::new() }) else { return vec![(cube(), 0.0); l.len()] };
        let v = &self.volumes[n];
        let site = &self.sites[v.site];
        let moi = (n - site.base + 1) as u16;
        let large = 0.25 * (v.etendue[0] as f64 + v.etendue[2] as f64) * cube();
        // Les cases du bain qui touchent chaque electrode.
        let peaux: Vec<Vec<usize>> = l.iter().map(|(k, m, _)| {
            if site.piece != Some(*k) {
                return Vec::new();
            }
            let mut p: Vec<usize> = (0..CASES).filter(|i| site.vol[*i] == moi && (0..6).any(|f| voisine(*i, f).is_some_and(|j| site.fixe[j] as usize == m + 1))).collect();
            p.extend(site.fils.iter().filter(|f| f.1 as usize == *m && site.vol[f.0 as usize] == moi).map(|f| f.0 as usize));
            p
        }).collect();
        (0..l.len()).map(|e| {
            let mut loin = vec![u16::MAX; CASES];
            let mut file: Vec<usize> = (0..l.len()).filter(|o| l[*o].2 != l[e].2).flat_map(|o| peaux[o].iter().copied()).collect();
            file.iter().for_each(|i| loin[*i] = 0);
            let mut k = 0;
            while k < file.len() {
                let i = file[k];
                k += 1;
                for j in (0..6).filter_map(|f| voisine(i, f)) {
                    if site.vol[j] == moi && loin[j] == u16::MAX {
                        loin[j] = loin[i] + 1;
                        file.push(j);
                    }
                }
            }
            // Chaque case de sa peau laisse passer d'autant plus qu'elle est pres.
            let s: f64 = peaux[e].iter().filter(|i| loin[**i] != u16::MAX).map(|i| 1.0 / ((loin[*i] as f64 + 1.0) * cube())).sum();
            // Un bloc pendu au-dessus du fond ne touche ce qui monte que par sa face du bas.
            let bas = peaux[e].iter().map(|i| {
                let y = place(*i)[1];
                let pendu = (0..6).filter(|f| voisine(*i, *f).is_some_and(|j| site.fixe[j] as usize == l[e].1 + 1)).all(|f| f == 2) && !site.fils.iter().any(|f| f.0 as usize == *i);
                y + pendu as usize
            }).min().unwrap_or(0);
            (if s > 0.0 { peaux[e].len() as f64 / s } else { large.max(cube()) }, pave() * v.ou[1] as f64 + bas as f64 * cube())
        }).collect()
    }

    /// Les seuils, les courants possibles et les resistances de chaque electrode de ces bains, a cet instant.
    pub(crate) fn sonder(&self, cuves: &mut [Cuve], pieces: &[Posee], dt: f64) {
        let r = rangs();
        for cuve in cuves.iter_mut() {
            let v = self.cuve(cuve).map(|v| &self.volumes[v]);
            let bain = v.and_then(|v| v.bain());
            let combien = cuve.trempes.len().max(1) as f64;
            for e in &mut cuve.trempes {
                e.voies.clear();
                (e.g, e.tas) = (0.0, 0.0);
                let (Some(v), Some((nature, sigma))) = (v, bain) else { continue };
                let p = &pieces[e.piece];
                if p.casse[e.morceau] {
                    continue;
                }
                let c = v.charge.as_deref().unwrap();
                let fonte = v.niveaux().0;
                let haut = if nature == Bain::Aqueux { v.niveau } else { fonte };
                let y0 = pave() * v.ou[1] as f64;
                let sous = |h: f64| v.murs.iter().filter(|m| m.0 == (e.piece, e.morceau)).flat_map(|m| m.1.iter().enumerate()).map(|(j, a)| *a as f64 * ((h - y0) / cube() - j as f64).clamp(0.0, 1.0)).sum::<f64>();
                let aire = sous(haut);
                if aire < 1e-5 * pave() * pave() {
                    continue;
                }
                e.g = 2.0 * sigma * aire / e.ecart;
                // Ce qui se trouve a sa surface : ce qui s'y est depose, le metal du tas qui la touche, ou elle-meme.
                let mo = &p.analyse.morceaux[e.morceau];
                let metal = |k: usize| matches!(SUBSTANCES[k].groupe, Groupe::Fer | Groupe::Metal) && k != de("carbone_dissous");
                let touche = v.lit_de_metal(nature) > e.bas + 1e-4 * pave();
                let du_tas: Vec<usize> = if touche { (H2O + 1..SUBSTANCES.len()).filter(|k| c.kg[*k] > 1e-4 * pave3() && metal(*k)).collect() } else { Vec::new() };
                if !du_tas.is_empty() {
                    e.tas = 1e3;
                }
                let depot = p.depots.get(&e.morceau);
                let pose = depot.map_or(Vec::new(), |d| (H2O + 1..SUBSTANCES.len()).filter(|k| d.kg[*k] > 1e-6 * pave3()).collect::<Vec<usize>>());
                let mot = pose.iter().chain(&du_tas).max_by(|a, b| {
                    let m = |k: usize| depot.map_or(0.0, |d| d.kg[k]) * 1e3 + c.kg[k];
                    m(**a).total_cmp(&m(**b))
                }).map_or(mo.corps.m().mot, |k| SUBSTANCES[*k].mot);
                let g_ = aire / 1e-4;
                let ici = if du_tas.is_empty() { Ou::Depot } else { Ou::Tas };
                let mut voie = |seuil: f64, max: f64, sens: f64, bain: Vec<(usize, f64)>, surface: Option<(usize, f64, Ou)>| if max > 1e-9 {
                    e.voies.push(Voie { seuil, g: g_, max, sens, bain, surface });
                };
                // Ce que le bain a de chaque corps, partage entre les electrodes et sur ce pas.
                let offre = |kg: f64, k: usize, par: f64| 0.5 * kg.max(0.0) / molaire(k) / par * FARADAY / dt / combien;
                match nature {
                    Bain::Aqueux => {
                        let t = v.etat.t;
                        let litres = v.etat.liquide * v.etat.vl;
                        let mol = |k: usize| v.dissous(k) / molaire(k) / litres / 1000.0;
                        let (h, oh) = (2.0 * mol(r.acide), mol(r.soude));
                        let ph = if h > oh { -(h - oh).max(1e-7).log10() } else { 14.0 + (oh - h).max(1e-7).log10() }.clamp(-1.0, 15.0);
                        let (eta_h, eta_o) = surtension(mot);
                        let nernst = |c: f64| 0.0296 * c.max(1e-9).log10();
                        // L'hydrogene, puis les metaux dissous.
                        // Les ions H+ n'arrivent que si vite ; au-dela, c'est l'eau elle-meme qui se coupe, et la peau de la
                        // cathode devient basique.
                        let arrive = |d: f64, mol: f64| FARADAY * d * 1000.0 * mol / 1e-4 * aire;
                        let hydrogene = vec![(H2O, -0.5), (H2, 0.5)];
                        voie(-0.0592 * ph - eta_h, arrive(9.3e-9, 10f64.powf(-ph)), -1.0, hydrogene.clone(), None);
                        voie(-0.0592 * ph.max(14.0) - eta_h, f64::INFINITY, -1.0, hydrogene, None);
                        for (m, sel, e0) in r.sulfates {
                            let c = mol(sel);
                            if c > 1e-6 {
                                // Les ions n'arrivent a la surface que si vite : ils diffusent dans un dixieme de millimetre.
                                let vite = 2.0 * FARADAY * 7e-10 * 1000.0 * c / 1e-4 * aire;
                                voie(e0 + nernst(c), vite.min(offre(v.dissous(sel), sel, 0.5)), -1.0, vec![(sel, -0.5), (H2O, -0.5), (r.acide, 0.5)], Some((m, 0.5, ici)));
                            }
                        }
                        // L'oxygene, le chlore d'une saumure, et le metal qui se dissout.
                        // (De meme a l'anode : une fois les ions OH- pris, sa peau devient acide.)
                        let o = 1.229 - 8.5e-4 * (t - 298.0) + eta_o;
                        voie(o - 0.0592 * ph, arrive(5.3e-9, 10f64.powf(ph - 14.0)), 1.0, vec![(O2, 0.25)], None);
                        voie(o - 0.0592 * ph.min(0.0), f64::INFINITY, 1.0, vec![(O2, 0.25)], None);
                        if mol(r.sel) > 1e-3 {
                            voie(1.358 - 0.0592 * mol(r.sel).log10() + 0.1, offre(v.dissous(r.sel), r.sel, 1.0), 1.0, vec![(r.sel, -1.0), (H2O, -0.5), (CL2, 0.5), (r.soude, 1.0)], None);
                        }
                        for (m, sel, e0) in r.sulfates {
                            // Il lui faut de l'acide : dans une lessive, il se couvre d'oxyde et resiste.
                            let max = offre(v.dissous(r.acide), r.acide, 0.5);
                            let seuil = e0 + nernst(mol(sel).max(1e-4));
                            let bain = vec![(r.acide, -0.5), (sel, 0.5), (H2O, 0.5)];
                            if let Some(d) = depot.filter(|d| d.kg[m] > 1e-9 * pave3()) {
                                voie(seuil, max.min(offre(d.kg[m] * combien, m, 0.5)), 1.0, bain, Some((m, -0.5, Ou::Depot)));
                            } else if du_tas.contains(&m) {
                                voie(seuil, max.min(offre(c.kg[m], m, 0.5)), 1.0, bain, Some((m, -0.5, Ou::Tas)));
                            } else if SUBSTANCES[m].mot == mo.corps.m().mot || (mo.corps.m().mot == "acier" && SUBSTANCES[m].mot == "fer") {
                                voie(seuil, max, 1.0, bain, Some((m, -0.5, Ou::Piece)));
                            }
                        }
                    }
                    Bain::Chlorure => {
                        let t = c.t;
                        for (sel, metal) in r.chlorures {
                            voie(-g(&[(sel, -1.0), (metal, 1.0), (CL2, 0.5)], t) / FARADAY, offre(c.kg[sel], sel, 1.0), -1.0, vec![(sel, -1.0), (metal, 1.0)], None);
                        }
                        voie(0.1, f64::INFINITY, 1.0, vec![(CL2, 0.5)], None);
                    }
                    Bain::Oxyde => {
                        let t = c.t;
                        for (ox, n, m, nm) in oxydes() {
                            // La cryolithe dissout onze pour cent de son poids d'alumine, quatre d'oxyde de neodyme ; un laitier fondu
                            // se mele tout entier.
                            let prend = if *ox == r.alumine { 0.11 } else if *ox == r.neodyme { 0.04 } else { 0.0 };
                            let la = if prend > 0.0 && c.kg[r.cryolithe] > 0.0 { c.kg[*ox].min(prend * c.kg[r.cryolithe]) } else if c.fonte.part[Groupe::Scorie as usize] > 0.6 { c.kg[*ox] } else { 0.0 };
                            if la < 1e-4 {
                                continue;
                            }
                            let part = (la / c.masse()).max(1e-6);
                            let seuil = -g(&[(*ox, -n), (*m, *nm), (O2, 0.25)], t) / FARADAY + 8.314 * t / FARADAY * n * part.ln();
                            voie(seuil, offre(la, *ox, *n), -1.0, vec![(*ox, -n), (*m, *nm)], None);
                        }
                        if c.kg[r.soude] > 0.1 {
                            voie(-g(&[(r.soude, -1.0), (r.chlorures[0].1, 1.0), (H2O, 0.5), (O2, 0.25)], t) / FARADAY, offre(c.kg[r.soude], r.soude, 1.0), -1.0, vec![(r.soude, -1.0), (r.chlorures[0].1, 1.0), (H2O, 0.5)], None);
                        }
                        if mo.corps.m().mot == "graphite" {
                            // Le charbon de l'anode prend l'oxygene pour lui : une tension de moins, et une anode qui s'use.
                            voie(g(&[(r.carbone, -0.25), (O2, -0.25), (CO2, 0.25)], t) / FARADAY + 0.5, f64::INFINITY, 1.0, vec![(CO2, 0.25)], Some((r.carbone, -0.25, Ou::Piece)));
                        } else {
                            voie(0.3, f64::INFINITY, 1.0, vec![(O2, 0.25)], None);
                        }
                    }
                }
            }
        }
    }

    /// Ce que l'eau ou le bain laisse passer de courant d'un creux a l'autre (S).
    pub(crate) fn canal(&self, a: &Cuve, b: &Cuve) -> f64 {
        let (Some(x), Some(y)) = (self.cuve(a), self.cuve(b)) else { return 0.0 };
        let (vx, vy) = (&self.volumes[x], &self.volumes[y]);
        let (Some((bx, sx)), Some((by, sy))) = (vx.bain(), vy.bain()) else { return 0.0 };
        let haut = |v: &Volume, b: Bain| if b == Bain::Aqueux { v.niveau } else { v.niveaux().0 };
        let y_ = haut(vx, bx).min(haut(vy, by));
        self.liens.iter().filter(|l| matches!((l.a, l.b), (Bout::Volume(a), Bout::Volume(b)) if (a, b) == (x, y) || (a, b) == (y, x))).map(|l| {
            let mouille: f64 = l.couches.iter().map(|(ya, _, aire)| aire * if l.dessus != 0 { (y_ > *ya) as u8 as f64 } else { ((y_ - ya) / cube()).clamp(0.0, 1.0) }).sum();
            sx.min(sy) * mouille / l.longueur.max(cube())
        }).sum()
    }

    /// Ce que ces courants ont fait pendant `dt` : Faraday compte les atomes, et ce que l'energie n'a pas mis dans la matiere chauffe
    /// le bain.
    pub(crate) fn deposer(&mut self, cuves: &mut [Cuve], pieces: &mut [Posee], dt: f64) -> bool {
        let mut calme = true;
        for cuve in cuves {
            let Some(n) = self.cuve(cuve) else { continue };
            let aqueux = matches!(self.volumes[n].bain(), Some((Bain::Aqueux, _)));
            let t = if aqueux { self.volumes[n].etat.t } else { self.volumes[n].charge.as_ref().map_or(T20, |c| c.t) };
            // L'energie que l'ion emporte d'une electrode a l'autre (J, par mole d'electrons).
            let porteur = match self.volumes[n].bain() {
                Some((Bain::Aqueux, _)) => 0.5 * (enthalpie(H2O, t, true) - enthalpie(H2, t, true)),
                Some((Bain::Chlorure, _)) => 0.5 * enthalpie(CL2, t, false),
                _ => 0.25 * enthalpie(O2, t, false),
            };
            let mut change = vec![0.0f64; SUBSTANCES.len()];
            let mut chaleur = 0.0;
            for e in &mut cuve.trempes {
                for (voie, i) in e.voies.iter().zip(&e.courants) {
                    let mol = i.abs() * dt / FARADAY;
                    if mol < 1e-12 {
                        continue;
                    }
                    calme &= i.abs() < 1e-3;
                    // L'energie que le courant laisse a cette surface ; ce que la matiere en garde vient plus bas.
                    chaleur += i * e.u * dt + i.signum() * mol * porteur;
                    for (k, x) in &voie.bain {
                        change[*k] += x * mol;
                        chaleur -= x * mol * enthalpie(*k, t, aqueux);
                    }
                    if let Some((k, x, ou)) = voie.surface {
                        let kg = x * mol * molaire(k);
                        chaleur -= x * mol * enthalpie(k, t, aqueux);
                        match ou {
                            Ou::Tas => change[k] += x * mol,
                            Ou::Depot => {
                                let d = pieces[e.piece].depots.entry(e.morceau).or_default();
                                if kg > 0.0 { d.verse(&Charge::de(&[(k, kg)], t)) } else {
                                    let f = -kg / d.kg[k].max(1e-30);
                                    d.prend(|i| if i == k { f } else { 0.0 });
                                }
                            }
                            Ou::Piece => {
                                let p = &mut pieces[e.piece];
                                let r = &mut p.reste[e.morceau];
                                *r = (*r + kg / p.analyse.morceaux[e.morceau].masse).max(0.0);
                            }
                        }
                    }
                }
                // La resistance du bain chauffe.
                let i: f64 = e.courants.iter().sum();
                if e.g > 0.0 {
                    chaleur += i * i / e.g * dt;
                }
            }
            pieces.iter_mut().for_each(|p| p.depots.retain(|_, d| d.masse() > 1e-12 * pave3()));
            let v = &mut self.volumes[n];
            let mut parti: Gaz = [0.0; NG];
            for (k, x) in change.iter().enumerate().filter(|x| *x.1 != 0.0) {
                let kg = x * molaire(k);
                if k < NG {
                    if v.ouverte {
                        parti[k] += kg;
                    } else {
                        v.gaz[k] += kg;
                        v.u += Melange::de(&std::array::from_fn(|i| if i == k { kg } else { 0.0 })).u(t);
                    }
                } else if k == H2O {
                    // (Dans un bain fondu, l'eau s'en va en vapeur.)
                    if aqueux || !v.ouverte {
                        v.eau += kg;
                        v.u += kg * if aqueux { eau::eau(t).ul } else { eau::eau(t).u0 };
                    } else {
                        self.bilan.eau -= kg;
                    }
                } else if let Some(c) = v.charge.as_deref_mut() {
                    if kg > 0.0 {
                        c.verse(&Charge::de(&[(k, kg)], t));
                    } else {
                        let f = (-kg / c.kg[k].max(1e-30)).min(1.0);
                        c.prend(|i| if i == k { f } else { 0.0 });
                    }
                }
            }
            if aqueux { v.u += chaleur } else if let Some(c) = v.charge.as_deref_mut() {
                c.u += chaleur;
                c.temperer();
            }
            v.encombrer();
            if parti.iter().any(|x| *x > 0.0) {
                let ou = v.ou;
                let h = Melange::de(&parti);
                // Les bulles poussent l'air du dehors pour se faire une place.
                let travail = h.nr * t;
                if aqueux { v.u -= travail } else if let Some(c) = v.charge.as_deref_mut() { c.u -= travail }
                self.perdre(ou, &parti, 0.0, h.u(t) + h.nr * t, true);
            }
        }
        calme
    }

    /// Ce que le courant perd d'un creux a l'autre chauffe le premier.
    pub(crate) fn chauffer_bain(&mut self, c: &Cuve, q: f64) {
        if let Some(n) = self.cuve(c) {
            let v = &mut self.volumes[n];
            if v.etat.liquide > 0.5 { v.u += q } else if let Some(c) = v.charge.as_deref_mut() {
                c.u += q;
                c.temperer();
            }
        }
    }

    /// Ce qu'un bain acide ronge tout seul dans son tas : les oxydes et les carbonates s'y dissolvent, le zinc et le fer y font de
    /// l'hydrogene.
    pub(crate) fn lessiver(&mut self, dt: f64) -> bool {
        static T: OnceLock<Vec<(usize, f64, Vec<(usize, f64)>)>> = OnceLock::new();
        let l = T.get_or_init(|| {
            let [cu, fe, zn] = rangs().sulfates.map(|x| x.1);
            vec![
                (de("oxyde_cuivre"), 1.0, vec![(cu, 1.0), (H2O, 1.0)]), (de("malachite"), 2.0, vec![(cu, 2.0), (H2O, 3.0), (CO2, 1.0)]),
                (de("oxyde_zinc"), 1.0, vec![(zn, 1.0), (H2O, 1.0)]), (de("smithsonite"), 1.0, vec![(zn, 1.0), (H2O, 1.0), (CO2, 1.0)]), (de("wustite"), 1.0, vec![(fe, 1.0), (H2O, 1.0)]),
                (de("chaux"), 1.0, vec![(de("anhydrite"), 1.0), (H2O, 1.0)]), (de("calcaire"), 1.0, vec![(de("anhydrite"), 1.0), (H2O, 1.0), (CO2, 1.0)]),
                (de("zinc"), 1.0, vec![(zn, 1.0), (H2, 1.0)]), (de("fer"), 1.0, vec![(fe, 1.0), (H2, 1.0)]),
            ]
        });
        let acide = rangs().acide;
        let mut calme = true;
        for n in 0..self.volumes.len() {
            let v = &self.volumes[n];
            if !v.vif || v.etat.liquide < 0.01 * pave3() || v.dissous(acide) < 1e-6 {
                continue;
            }
            let (t, litres) = (v.etat.t, v.etat.liquide * v.etat.vl);
            for (k, a, produits) in l {
                let v = &mut self.volumes[n];
                let Some(c) = v.charge.as_deref_mut() else { break };
                if c.kg[*k] < 1e-9 * pave3() || c.kg[acide] < 1e-9 * pave3() {
                    continue;
                }
                // La surface des grains, et ce que l'acide en ronge : 0,1 mm par heure dans un acide molaire, plus s'il est chaud.
                let s = &SUBSTANCES[*k];
                let mol = c.kg[acide] / molaire(acide) / litres / 1000.0;
                let vite = 2.8e-8 * mol.min(3.0) * (4000.0 * (1.0 / 298.0 - 1.0 / t)).exp() * 6.0 / s.grain;
                let x = (c.kg[*k] / molaire(*k) * (1.0 - (-vite * dt).exp())).min(0.9 * c.kg[acide] / molaire(acide) / a);
                calme &= x < 1e-9 * pave3() * dt;
                let (fk, fa) = (x * molaire(*k) / c.kg[*k], x * a * molaire(acide) / c.kg[acide]);
                let mut q = x * enthalpie(*k, t, true) + x * a * enthalpie(acide, t, true);
                c.prend(|i| if i == *k { fk } else if i == acide { fa } else { 0.0 });
                let mut parti: Gaz = [0.0; NG];
                for (p, nu) in produits {
                    q -= x * nu * enthalpie(*p, t, true);
                    let kg = x * nu * molaire(*p);
                    if *p < NG { parti[*p] = kg } else if *p == H2O {
                        v.eau += kg;
                        v.u += kg * eau::eau(t).ul;
                    } else {
                        c.verse(&Charge::de(&[(*p, kg)], t));
                    }
                }
                v.u += q;
                let m = Melange::de(&parti);
                if v.ouverte {
                    let ou = v.ou;
                    v.u -= m.nr * t;
                    self.perdre(ou, &parti, 0.0, m.u(t) + m.nr * t, true);
                } else {
                    v.gaz.iter_mut().zip(&parti).for_each(|(a, b)| *a += b);
                    v.u += m.u(t);
                }
            }
            self.volumes[n].encombrer();
        }
        calme
    }
}

/// L'energie d'une mole (J), sa formation comprise ; l'eau est liquide dans un bain aqueux.
fn enthalpie(k: usize, t: f64, aqueux: bool) -> f64 {
    if k == H2O {
        return fiches()[k].e0 + molaire(k) * if aqueux { eau::eau(t).ul } else { eau::eau(t).u0 };
    }
    if k < NG {
        return fiches()[k].e0 + substances::u_mole(k, t);
    }
    fiches()[k].e0 + Charge::de(&[(k, molaire(k))], t).u
}

/// Le courant d'une electrode a cette tension sur le bain, sa pente, et celui de chaque voie.
pub(crate) fn courant(voies: &[Voie], u: f64, mut chacun: Option<&mut Vec<f64>>) -> (f64, f64) {
    let (mut i, mut g) = (0.0, 1e-6);
    if let Some(l) = &mut chacun {
        l.clear();
    }
    for v in voies {
        let d = (u - v.seuil) * v.sens;
        // (Une reaction qui manque de matiere garde une pente infime : le calcul y trouve toujours son chemin.)
        let (x, pente) = if d <= 0.0 { (0.0, 0.0) } else if d * v.g < v.max { (d * v.g, v.g) } else { (v.max * (1.0 + 1e-3 * (d - v.max / v.g).min(100.0)), 1e-3 * v.max) };
        i += v.sens * x;
        g += pente;
        if let Some(l) = &mut chacun {
            l.push(v.sens * x);
        }
    }
    (i + 1e-6 * u, g)
}

/// Ce morceau peut-il servir d'electrode ?
pub(crate) fn conduit(m: &matieres::Matiere) -> bool {
    m.nature == Nature::Metal && m.conduit()
}

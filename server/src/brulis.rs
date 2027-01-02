//! Le feu sur la Terre (`docs/plan-realisme.md` ; ses lois sont dans `planete::incendie`).
//! - Il court dans l'herbe seche et la litiere des forets, plus vite sous le vent et en montant. L'herbe verte, la neige, une nuit humide,
//!   un chemin ou l'eau l'arretent ; de grandes flammes se couchent par-dessus un fosse, et le vent porte des brandons plus loin.
//! - Derriere lui, l'herbe est brulee ; elle repart de ses racines en quelques semaines, quand il fait doux et que la terre est mouillee.
//! - Il gagne les sapins et les pins par temps sec, et tout ce qui est de bois ou de paille (`feu`) ; pas le feuillage vert d'un hetre.
//! - Rien ne s'allume la ou il n'y a rien a bruler.
//!
//! Une case qui prend sait tout de suite quand ses voisines prendront : elles attendent leur heure dans une file.
use super::*;
use rustc_hash::FxHashMap;
use shared::apport::{self as ap, HERBE_BRULEE};
use shared::blocks::{B, FARMLAND, FIRE, FUYODO, GRASS, TALLGRASS};
use shared::liquide::BRUT;
use shared::planete::{astres::Ciel, climat, feuillage::{self, Arbres}, globe, incendie as loi, neige};
use shared::woods;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type P3 = [i32; 3];

/// Ce que dure l'herbe d'une case : douze secondes.
const HERBE: u64 = 240;
/// Ce qui mettrait plus longtemps a prendre ne prend pas (s).
const TROP_LENT: f32 = 300.0;
/// Combien de cases prennent en un tick, au plus.
const PAR_TICK: usize = 32;
/// Ce que l'herbe brulee met a repartir de ses racines (s).
const REPOUSSE: f64 = 20.0 * shared::temps::JOUR;
/// Les directions ou il va : trente-deux, pour que le vent puisse venir de partout.
const VERS: [[i32; 2]; 8] = [[1, 0], [1, 1], [2, 1], [1, 2], [3, 1], [1, 3], [3, 2], [2, 3]];
const COTES: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

fn add(p: P3, d: P3) -> P3 {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

/// Ce que l'air et la saison font au feu, dans un carre de soixante-quatre metres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ici {
    /// L'eau de l'herbe morte et des brindilles, en centiemes de leur poids.
    pub eau: f32,
    /// Le vent a dix metres du sol (m/s), selon les x et les z.
    pub vent: [f32; 2],
    pub pluie: bool,
    /// La part de paille dans l'herbe, quand les arbres ne la disent pas.
    pub morte: f32,
    pub arbres: Option<Arbres>,
    pub jusque: u64,
}

impl Ici {
    fn force(&self) -> f32 {
        self.vent[0].hypot(self.vent[1])
    }

    /// La part de paille dans l'herbe, a cette altitude.
    fn morte(&self, y: i32) -> f32 {
        self.arbres.map_or(self.morte, |a| {
            let [gel, soif] = a.herbe(y as f32);
            1.0 - (1.0 - gel) * (1.0 - soif)
        })
    }

    /// Ce que l'air fait au bois d'une maison, d'un pont, d'une cloture : une poutre garde son eau bien plus longtemps que l'herbe.
    fn bois(&self) -> f32 {
        (loi::sec(self.eau, 0.0) / loi::sec(8.0, 0.0)).clamp(0.4, 1.5)
    }

    /// De meme pour un arbre sur pied, plein de seve : rien par temps ordinaire, tout par temps tres sec.
    fn arbre(&self) -> f32 {
        ((loi::sec(self.eau, 0.0) - 0.25) * 4.0).clamp(0.0, 1.5)
    }
}

/// Le feu qui court dans un monde.
#[derive(Default)]
pub struct Brulis {
    /// Ce qui va prendre : a quel tick, dans quel ordre, la case, et celle d'ou vient le feu.
    file: BinaryHeap<Reverse<(u64, u64, P3, P3)>>,
    /// L'heure de chaque case promise, et la vitesse du feu qui y vient (m/s).
    promis: FxHashMap<P3, (u64, f32)>,
    rang: u64,
    /// Depuis quand brule l'herbe de chaque case en feu. (Un feu relu du disque recommence la sienne.)
    depuis: FxHashMap<P3, u64>,
    air: FxHashMap<(i32, i32), Ici>,
    /// Un air impose, et les lois de la Terre dans un autre monde (les essais).
    pub(crate) regle: Option<Ici>,
}

/// Une cereale mure, seche sur pied.
fn moisson(b: B, m: u8) -> bool {
    matches!(b, blocks::WHEAT | ap::BLE | ap::SEIGLE | ap::ORGE | ap::EPEAUTRE | ap::MAIS | ap::LIN) && blocks::crop_stage(m) >= blocks::CROP_RIPE
}

/// Une petite plante qui brule.
fn plante(b: B, m: u8) -> bool {
    shared::props::props(b).is_some_and(|p| p.flame.0 > 0) && (crate::hiver::plante(b, m) || shared::kusa::double(b)) || moisson(b, m)
}

/// Un tronc debout : sur la Terre, c'est un arbre, ou un poteau aussi dur a prendre.
fn debout(b: B, m: u8) -> bool {
    woods::is_log(b) && m == 0
}

/// Un arbre plein de resine ou d'huile.
fn resineux(b: B) -> bool {
    let Some((_, e)) = woods::of(b) else { return false };
    let mot = woods::neuve(e).map_or("", |n| n.mot);
    matches!(e, woods::SUGI | woods::MATSU | woods::HINOKI) || ["pin_", "sapin", "sequoia", "epicea", "arole", "araucaria", "cedre", "genevrier", "eucalyptus", "kauri"].iter().any(|m| mot.starts_with(m))
}

impl Server {
    /// Le feu de ce monde suit-il les vraies lois ?
    pub(crate) fn feu_vrai(&self) -> bool {
        shared::terre::globe(self.dim) || self.world.brulis.regle.is_some()
    }

    /// L'air et la saison autour de cette case, gardes cinq secondes.
    pub(crate) fn air_du_feu(&mut self, p: P3) -> Ici {
        if let Some(r) = self.world.brulis.regle {
            return r;
        }
        let (cle, maintenant) = ((p[0] >> 6, p[2] >> 6), self.world.now);
        if let Some(i) = self.world.brulis.air.get(&cle).filter(|i| i.jusque > maintenant) {
            return *i;
        }
        let (x, y, z) = (p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        let ciel = self.ciel_terre();
        let a = climat::air_ici(x, y + 10.0, z, &ciel);
        let t = self.temps_terre(p);
        // Ce qui est tombe depuis hier mouille encore les brins. (Un beau temps commande les a seches.)
        let beau = a.temps.pluie && !t.pluie;
        let trempe = [1.0f64, 3.0, 6.0, 12.0].into_iter().filter(|h| !beau && climat::temps_ici(x, y, z, &Ciel::du(ciel.jd - h / 24.0)).pluie).map(|h| 15.0 * (-h / 6.0).exp()).fold(0.0, f64::max);
        let (lat, lon) = globe::latlon_de(x, z);
        let ici = Ici {
            eau: loi::eau(a.temps.degres, a.humide) + trempe as f32,
            vent: climat::dans_la_grille(x, z, a.vent),
            pluie: t.pluie,
            morte: 0.0,
            arbres: Some(Arbres::en(lat, lon, neige::pas(ciel.jd))),
            jusque: maintenant + 100,
        };
        let air = &mut self.world.brulis.air;
        if air.len() > 400 {
            air.clear();
        }
        air.insert(cle, ici);
        ici
    }

    /// Pleut-il sur cette case ? (Un feuillage l'abrite.)
    pub(crate) fn mouille(&self, p: P3, ici: &Ici) -> bool {
        ici.pluie && self.sky_straight(p) == 15
    }

    /// Ce que cette case, au ras du sol, donne au feu qui court : sa vitesse, au regard d'une herbe haute et toute seche. None : rien.
    fn fagot(&self, p: P3, ici: &Ici) -> Option<f32> {
        let (b, m) = self.world.get(p)?;
        if b != AIR && !plante(b, m) {
            return None;
        }
        let morte = if moisson(b, m) || matches!(b, blocks::KAREKI | blocks::KARESHIBA | blocks::KARE_SUSUKI) { 1.0 } else { ici.morte(p[1]) };
        let v = match self.world.get(add(p, [0, -1, 0]))? {
            // Une herbe rase nourrit moins le feu ; la litiere, tassee, bien moins encore.
            (GRASS, _) => loi::paille(morte) * if b == AIR { 0.8 } else { 1.0 },
            (FUYODO, _) => 0.15,
            (FARMLAND, _) if moisson(b, m) => 1.0,
            (HERBE_BRULEE | FARMLAND, _) => return None,
            (d, dm) if b != AIR && blocks::sturdy_up(d, dm) => 0.4 * loi::paille(morte),
            _ => return None,
        };
        // (Sous un toit, rien ne seche ni ne souffle.)
        (v > 0.0 && self.sky_straight(p) > 0).then_some(v)
    }

    /// La case ou il prendrait dans cette colonne, au niveau du sol : il monte et descend avec lui.
    fn au_sol(&self, p: P3, d: [i32; 2], ici: &Ici) -> Option<(P3, f32)> {
        let haut = d[0].abs().max(d[1].abs()) + 1;
        (0..=2 * haut).map(|k| add(p, [d[0], if k % 2 == 0 { -k / 2 } else { k / 2 + 1 }, d[1]])).find_map(|q| self.fagot(q, ici).map(|v| (q, v)))
    }

    /// Le feu passe-t-il par cette colonne ? Elle a de quoi bruler, ou elle brule, ou elle a brule.
    fn passe(&self, p: P3, d: [i32; 2], ici: &Ici) -> bool {
        let haut = d[0].abs().max(d[1].abs()) + 1;
        self.au_sol(p, d, ici).is_some() || (-haut..=haut).any(|dy| self.world.get(add(p, [d[0], dy, d[1]])).is_some_and(|x| x.0 == FIRE || x.0 == HERBE_BRULEE))
    }

    /// De combien le sol monte vers les x et vers les z, autour d'une case.
    fn penche(&self, p: P3) -> [f32; 2] {
        let sol = |b: B, m: u8| blocks::solid(b, m) && !blocks::foliage(b) && !woods::is_log(b);
        let haut = |dx: i32, dz: i32| (-4..=3).rev().find(|dy| self.world.get(add(p, [dx, *dy, dz])).is_some_and(|(b, m)| sol(b, m))).unwrap_or(-1) as f32;
        [(haut(4, 0) - haut(-4, 0)) / 8.0, (haut(0, 4) - haut(0, -4)) / 8.0]
    }

    /// Le feu vient de prendre en `p` : ses voisines prendront chacune a son heure.
    pub(crate) fn feu_court(&mut self, p: P3) {
        let ici = self.air_du_feu(p);
        // Les arbres coupent le vent.
        let abri = match self.sky_straight(p) {
            15 => 1.0,
            0 => 0.0,
            _ => 0.35,
        };
        let vent = ici.vent.map(|v| v * abri);
        let force = vent[0].hypot(vent[1]);
        let (course, long) = (loi::course(force, ici.eau), loi::allonge(force));
        if course <= 0.0 || !self.feu_suivi(p) {
            return;
        }
        // Un feu perche dans un arbre ne touche pas l'herbe.
        if !(1..=3).any(|k| self.world.get(add(p, [0, -k, 0])).is_some_and(|(b, m)| blocks::solid(b, m) && !blocks::foliage(b) && !woods::is_log(b))) {
            return;
        }
        let pente = self.penche(p);
        // Jusqu'ou ses flammes se couchent par-dessus un chemin nu.
        let saut = (loi::flamme(course) / 1.5) as i32;
        for d in VERS.iter().flat_map(|v| [[v[0], v[1]], [-v[1], v[0]], [-v[0], -v[1]], [v[1], -v[0]]]) {
            let n = (d[0] as f32).hypot(d[1] as f32);
            let cos = if force > 0.0 { (d[0] as f32 * vent[0] + d[1] as f32 * vent[1]) / (n * force) } else { 0.0 };
            let v = course * loi::cap(cos, long) * loi::pente((d[0] as f32 * pente[0] + d[1] as f32 * pente[1]) / n);
            if n / v > TROP_LENT {
                continue;
            }
            let loin = d[0].abs().max(d[1].abs());
            let entre = (1..loin).map(|k| d.map(|c| (c as f32 * k as f32 / loin as f32).round() as i32));
            if let Some((q, part)) = self.au_sol(p, d, &ici) {
                if entre.clone().all(|e| self.passe(p, e, &ici)) {
                    self.promettre(p, q, n, v * part);
                }
            } else if loin == 1 && cos > 0.7 {
                let la = (2..=(1 + saut).min(4)).map(|k| d.map(|c| c * k)).find_map(|l| self.au_sol(p, l, &ici).map(|x| (l, x)));
                if let Some((l, (q, part))) = la {
                    self.promettre(p, q, (l[0] as f32).hypot(l[1] as f32), v * part);
                }
            }
        }
    }

    /// `q`, a `loin` metres de `p`, prendra quand le feu y sera, si `p` brule encore ; plus tot, si une autre la gagne avant.
    fn promettre(&mut self, p: P3, q: P3, loin: f32, vite: f32) {
        let duree = loin / vite;
        if duree > TROP_LENT {
            return;
        }
        // Une touffe prend avant l'autre.
        let quand = self.world.now + ((duree as f64 / DT * (0.8 + 0.6 * self.rng.d())) as u64).max(1);
        let b = &mut self.world.brulis;
        if b.promis.get(&q).is_none_or(|t| quand < t.0) {
            b.promis.insert(q, (quand, vite));
            b.rang += 1;
            b.file.push(Reverse((quand, b.rang, q, p)));
        }
    }

    /// Un joueur est-il assez pres pour que le feu s'etende (la regle `rayon_du_feu`) ?
    pub(crate) fn feu_suivi(&self, p: P3) -> bool {
        let rayon = self.game.get(shared::gamerules::FIRE_SPREAD_RADIUS);
        rayon < 0 || self.clients.values().any(|c| c.ready && c.dim == self.dim && Vec3::from(c.pos).distance(Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) <= rayon as f64)
    }

    /// Les cases dont l'heure est venue prennent feu.
    pub(crate) fn tick_brulis(&mut self) {
        let mut n = 0;
        while let Some(Reverse((quand, _, q, de))) = self.world.brulis.file.peek().copied().filter(|x| x.0.0 <= self.world.now) {
            if n >= PAR_TICK {
                break;
            }
            self.world.brulis.file.pop();
            let Some((_, vite)) = self.world.brulis.promis.get(&q).copied().filter(|x| x.0 == quand) else { continue };
            self.world.brulis.promis.remove(&q);
            if !self.world.get(de).is_some_and(|x| x.0 == FIRE) || !self.feu_suivi(q) {
                continue;
            }
            let ici = self.air_du_feu(q);
            if self.fagot(q, &ici).is_some() && !self.mouille(q, &ici) {
                self.flamber(q, vite);
                n += 1;
            }
        }
        let (b, maintenant) = (&mut self.world.brulis, self.world.now);
        if b.depuis.len() > 40_000 {
            b.depuis.retain(|_, t| *t + 4 * HERBE > maintenant);
        }
    }

    /// Le feu prend dans l'herbe en `q` ; la plante qui s'y trouvait y passe. Plus il va vite, plus ses flammes sont hautes.
    fn flamber(&mut self, q: P3, vite: f32) {
        let haut = add(q, [0, 1, 0]);
        if self.world.get(q).is_some_and(|x| x.0 != AIR && self.world.get(haut).is_some_and(|h| h.0 == x.0)) {
            self.world.set(haut, AIR, 0);
        }
        // Le vent les couche ; une case sur cinq eclaire pour les autres.
        let v = self.air_du_feu(q).vent;
        let vers = (v[0].hypot(v[1]) > 1.5 && self.sky_straight(q) == 15).then(|| (v[1].atan2(v[0]) / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as u8);
        let sombre = shared::util::hash(q[0], q[1], q[2], 0xFE5) % 5 != 0;
        self.place_fire(q, blocks::feu_d_herbe(loi::flamme(vite), vers, sombre));
    }

    /// Une flamme approchee de la prendrait-elle ? Sinon, pourquoi.
    pub(crate) fn prendrait(&mut self, p: P3) -> Result<(), &'static str> {
        let bas = self.world.get(add(p, [0, -1, 0])).unwrap_or((AIR, 0));
        if bas.0 == BRUT && shared::liquide::hauteur(bas.0, bas.1) > 0.0 {
            return Ok(());
        }
        let ici = self.air_du_feu(p);
        let sec = loi::sec(ici.eau, 0.0) > 0.0 && !self.mouille(p, &ici);
        if sec && self.fagot(p, &ici).is_some() || self.bois_pres(p, &ici) {
            return Ok(());
        }
        let verdure = |b: B| matches!(b, GRASS | FUYODO) || shared::props::props(b).is_some_and(|p| p.flame.0 > 0);
        let autour = [[0, 0, 0], [0, -1, 0], [0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].into_iter().any(|d| self.world.get(add(p, d)).is_some_and(|x| verdure(x.0)));
        Err(if !autour { "Il n'y a rien à brûler ici" } else if sec { "C'est trop vert pour brûler" } else { "Tout est trop humide pour prendre" })
    }

    /// La case que le briquet allume quand on vise `visee` : la plante seche elle-meme, ou la case d'a cote.
    pub(crate) fn ou_allumer(&mut self, visee: P3, cote: P3) -> P3 {
        let seche = self.world.get(visee).is_some_and(|(b, m)| b != AIR && plante(b, m)) && {
            let ici = self.air_du_feu(visee);
            self.fagot(visee, &ici).is_some()
        };
        if seche { visee } else { cote }
    }

    /// Allume ce que le feu peut prendre en `p` : l'herbe seche avec sa plante, ou l'air contre du bois.
    pub(crate) fn allumer(&mut self, p: P3) -> bool {
        if self.prendrait(p).is_err() {
            return false;
        }
        let ici = self.air_du_feu(p);
        if self.fagot(p, &ici).is_some() {
            self.flamber(p, loi::course(0.0, ici.eau));
            return true;
        }
        let libre = self.world.get(p).is_some_and(|x| x.0 == AIR);
        if libre {
            self.place_fire(p, 0);
        }
        libre
    }

    /// Comment ce bloc prend et brule, au regard de sa fiche, quand l'air et la saison s'en melent. 0 : il ne prend pas.
    pub(crate) fn ardeur(&self, p: P3, (b, m): (B, u8), ici: &Ici) -> f32 {
        if shared::props::props(b).is_none_or(|x| x.flame.0 == 0) {
            return 0.0;
        }
        let v = if blocks::foliage(b) {
            let vert = match (feuillage::caduc_de(b), ici.arbres) {
                // Le vert d'un hetre ne prend pas ; ses feuilles mortes, oui ; ses branches nues, mal.
                (Some(c), Some(a)) => match a.feuilles(p[1] as f32, c.chute) {
                    (part, _) if part < 0.1 => 0.15,
                    (_, jaune) => 0.05 + 0.6 * jaune,
                },
                _ if resineux(b) => 1.0,
                _ => 0.1,
            };
            vert * ici.arbre()
        } else if debout(b, m) {
            ici.arbre() * if resineux(b) { 0.5 } else { 0.05 }
        } else if plante(b, m) {
            loi::paille(ici.morte(p[1])) * ici.bois()
        } else {
            ici.bois()
        };
        if v < 0.08 { 0.0 } else { v }
    }

    /// Y a-t-il de quoi bruler contre cette case ?
    pub(crate) fn bois_pres(&self, p: P3, ici: &Ici) -> bool {
        [[1, 0, 0], [-1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]].into_iter().any(|d| {
            let q = add(p, d);
            self.world.get(q).is_some_and(|x| self.ardeur(q, x, ici) > 0.0)
        })
    }

    /// Un feu passe son temps (hors du petrole). Rend son age s'il ronge du bois, ou ce qui lui ressemble.
    pub(crate) fn feu_vit(&mut self, p: P3, m: u8, ici: &Ici) -> Option<u8> {
        let age = if blocks::flammes_d_herbe(m).is_some() { 0 } else { m & blocks::FEU_AGE };
        if self.mouille(p, ici) && self.rng.d() < 0.2 + age as f64 * 0.03 {
            self.eteint(p);
            return None;
        }
        let maintenant = self.world.now;
        let duree = maintenant - *self.world.brulis.depuis.entry(p).or_insert(maintenant);
        let (sol, bois) = (add(p, [0, -1, 0]), self.bois_pres(p, ici));
        let (dessous, dm) = self.world.get(sol).unwrap_or((AIR, 0));
        let herbe = loi::sec(ici.eau, 0.0) > 0.0 && match dessous {
            GRASS => loi::paille(ici.morte(p[1])) > 0.0,
            FUYODO | FARMLAND => true,
            _ => false,
        };
        if herbe && duree >= HERBE {
            // Il reste tant qu'une voisine attend de prendre.
            let voisines: Vec<P3> = COTES.into_iter().filter_map(|d| self.au_sol(p, d, ici)).map(|x| x.0).collect();
            let attend = |s: &Server| voisines.iter().any(|q| s.world.brulis.promis.contains_key(q));
            if !voisines.is_empty() && !attend(self) {
                self.feu_court(p);
            }
            if !attend(self) {
                if dessous != FARMLAND {
                    self.world.set(sol, HERBE_BRULEE, (dessous == FUYODO) as u8);
                }
                if !bois {
                    self.eteint(p);
                    return None;
                }
            }
        } else if !herbe && !bois && duree > 60 {
            // Plus rien ne le nourrit.
            self.eteint(p);
            return None;
        }
        if !bois {
            let pas = HERBE.saturating_sub(duree).max(30) + self.rng.range(0, 10) as u64;
            self.world.schedule(p, FIRE, pas, 0);
            return None;
        }
        if age == blocks::FEU_AGE && self.rng.range(0, 4) == 0 && self.ardeur(sol, (dessous, dm), ici) == 0.0 {
            self.eteint(p);
            return None;
        }
        let vieux = (age + (self.rng.range(0, 3) / 2) as u8).min(blocks::FEU_AGE);
        let pas = 30 + self.rng.range(0, 10) as u64;
        self.world.schedule(p, FIRE, pas, 0);
        if vieux != m {
            self.world.set(p, FIRE, vieux);
        }
        // Le vent emporte un brandon.
        if self.rng.d() < 0.01 * (1.0 + ici.force() as f64 / 3.0) {
            self.brandon(p, ici);
        }
        Some(vieux)
    }

    fn eteint(&mut self, p: P3) {
        self.world.brulis.depuis.remove(&p);
        self.world.set(p, AIR, 0);
    }

    /// Note l'heure ou un feu a pris.
    pub(crate) fn feu_prend(&mut self, p: P3) {
        self.world.brulis.depuis.insert(p, self.world.now);
        self.feu_court(p);
    }

    /// Un bout de bois enflamme s'envole de `p` et retombe sous le vent, a trois metres par seconde : ce qu'il touche de sec prend.
    fn brandon(&mut self, p: P3, ici: &Ici) {
        let vole = [0, 1].map(|k| ici.vent[k] * (1.0 + 2.0 * self.rng.d() as f32) + self.rng.d() as f32 * 2.0 - 1.0);
        for y in 0..24 {
            let t = y as f32 / 3.0 + 1.0;
            let q = add(p, [(vole[0] * t) as i32, 1 - y, (vole[1] * t) as i32]);
            match self.world.get(q) {
                Some((b, m)) if b == AIR || plante(b, m) => {
                    if let Some(part) = self.fagot(q, ici).filter(|_| q != p) {
                        let loin = ((q[0] - p[0]) as f32).hypot((q[2] - p[2]) as f32).max(1.0);
                        return self.promettre(p, q, loin, loin / t * part);
                    }
                }
                _ => return,
            }
        }
    }

    /// Le vent pousse le feu d'une case vers l'autre, et le retient dans l'autre sens.
    pub(crate) fn pousse(ici: &Ici, d: P3) -> f32 {
        let n = (d[0] as f32).hypot(d[2] as f32).max(1.0);
        (1.0 + (d[0] as f32 * ici.vent[0] + d[2] as f32 * ici.vent[1]) / n / 4.0).clamp(0.2, 4.0)
    }

    /// La lave grille l'herbe qui la touche, et allume ce qui est sec.
    pub(crate) fn lave_grille(&mut self, p: P3) {
        for d in (-1..=1).flat_map(|x| (-1..=1).flat_map(move |z| (0..=2).map(move |y| [x, y, z]))) {
            let q = add(p, d);
            let (Some((b, m)), Some((dessous, _))) = (self.world.get(q), self.world.get(add(q, [0, -1, 0]))) else { continue };
            if b != AIR && !plante(b, m) || self.rng.chance(0.3) {
                continue;
            }
            if !self.allumer(q) && matches!(dessous, GRASS | FUYODO) {
                // Verte, elle seche et fume sans flamber.
                if shared::kusa::double(b) {
                    self.world.set(add(q, [0, 1, 0]), AIR, 0);
                }
                self.world.set(q, AIR, 0);
                self.world.set(add(q, [0, -1, 0]), HERBE_BRULEE, (dessous == FUYODO) as u8);
            }
        }
    }

    /// L'herbe brulee repart de ses racines, quand il fait doux et que la terre est mouillee ; une touffe de-ci de-la.
    pub(crate) fn herbe_repousse(&mut self, p: P3, m: u8) {
        let haut = add(p, [0, 1, 0]);
        if self.sky_straight(haut) < 9 {
            return;
        }
        let [gel, soif] = self.arbres_en(p).map_or([0.0; 2], |a| a.herbe(p[1] as f32));
        if gel < 0.4 && soif < 0.7 && self.arrive(REPOUSSE) {
            self.world.set(p, if m & 1 == 1 { FUYODO } else { GRASS }, 0);
            if m & 1 == 0 && self.rng.chance(0.3) && self.world.get(haut).is_some_and(|x| x.0 == AIR) {
                self.world.set(haut, TALLGRASS, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use shared::gamerules::{ECHELLE_DU_TEMPS, FIRE_SPREAD_RADIUS};

    /// Une prairie de `l` metres sur `large`, au ras de 200, sous un air impose.
    fn prairie(l: i32, large: i32, ici: Ici) -> Server {
        let mut srv = Server::new(7, None);
        for (cx, cz) in (0..l >> 4).flat_map(|x| (0..large >> 4).map(move |z| (x, z))) {
            srv.world.ensure((cx, cz));
        }
        for (x, z) in (0..l).flat_map(|x| (0..large).map(move |z| (x, z))) {
            for y in 196..=212 {
                srv.world.set([x, y, z], if y < 199 { STONE } else if y == 199 { GRASS } else { AIR }, 0);
            }
        }
        srv.game.set(FIRE_SPREAD_RADIUS, "-1").unwrap();
        srv.game.set(ECHELLE_DU_TEMPS, "1").unwrap();
        srv.world.brulis.regle = Some(ici);
        srv
    }
    fn air(eau: f32, vent: [f32; 2], morte: f32) -> Ici {
        Ici { eau, vent, pluie: false, morte, arbres: None, jusque: 0 }
    }
    /// Les cases que le feu a prises : elles brulent, ou elles ont brule.
    fn prises(srv: &Server, l: i32, large: i32) -> Vec<[i32; 2]> {
        (0..l).flat_map(|x| (0..large).map(move |z| [x, z])).filter(|[x, z]| srv.world.get([*x, 199, *z]).is_some_and(|b| b.0 == HERBE_BRULEE) || srv.world.get([*x, 200, *z]).is_some_and(|b| b.0 == FIRE)).collect()
    }
    fn bout(srv: &Server) -> i32 {
        prises(srv, 96, 48).iter().map(|c| c[0]).max().unwrap_or(0)
    }

    /// Sous un vent de vingt kilometres a l'heure, il va a la vitesse des feux du CSIRO, bien plus loin devant que sur les cotes et derriere ;
    /// derriere lui, tout est brule et froid. Relu du disque au milieu de sa course, il la continue.
    #[test]
    fn le_feu_court_sous_le_vent() {
        let mut srv = prairie(96, 48, air(6.0, [5.5, 0.0], 1.0));
        assert!(srv.ignite([10, 200, 24]));
        srv.run_updates(400);
        let (a, t) = (bout(&srv), std::time::Instant::now());
        srv.run_updates(600);
        let b = bout(&srv);
        let (loi, vu) = (loi::course(5.5, 6.0) * 0.8, (b - a) as f32 / 30.0);
        let p = prises(&srv, 96, 48);
        let (derriere, cote) = (10 - p.iter().map(|c| c[0]).min().unwrap(), p.iter().map(|c| (c[1] - 24).abs()).max().unwrap());
        let feux = p.iter().filter(|c| srv.world.get([c[0], 200, c[1]]).is_some_and(|x| x.0 == FIRE)).count();
        println!("la loi {loi:.2} m/s, le front {vu:.2} ; {} devant, {derriere} derriere, {cote} de cote ; {feux} feux sur {} cases, {:.2} ms par tick", b - 10, p.len(), t.elapsed().as_secs_f32() / 0.6);
        assert!((0.8..1.25).contains(&(vu / loi)) && derriere <= 4 && cote * 3 < b - 10 && feux * 2 < p.len());
        assert!(srv.world.get([14, 199, 24]) == Some((HERBE_BRULEE, 0)) && srv.world.get([14, 200, 24]) == Some((AIR, 0)));
        // Le disque n'a garde que les flammes.
        srv.world.brulis = Brulis { regle: srv.world.brulis.regle, ..Default::default() };
        srv.world.ticks.clear();
        srv.world.ticked.clear();
        for c in p {
            if srv.world.get([c[0], 200, c[1]]).is_some_and(|x| x.0 == FIRE) {
                srv.world.reveiller_feu([c[0], 200, c[1]]);
            }
        }
        srv.run_updates(900);
        assert!(bout(&srv) > b + 15, "{} puis {}", b, bout(&srv));
    }

    /// Ni l'herbe verte, ni l'herbe trempee, ni la pierre ne s'allument, et le briquet dit pourquoi ; une planche, toujours.
    #[test]
    fn rien_ne_s_allume_ou_rien_ne_brule() {
        let mut srv = prairie(16, 16, air(6.0, [0.0; 2], 0.1));
        let p = [8, 200, 8];
        assert!(!srv.ignite(p) && srv.prendrait(p) == Err("C'est trop vert pour brûler"));
        srv.world.brulis.regle = Some(air(25.0, [0.0; 2], 1.0));
        assert!(!srv.ignite(p) && srv.prendrait(p) == Err("Tout est trop humide pour prendre"));
        srv.world.brulis.regle = Some(Ici { pluie: true, ..air(6.0, [0.0; 2], 1.0) });
        assert!(!srv.ignite(p) && srv.prendrait(p) == Err("Tout est trop humide pour prendre"));
        srv.world.brulis.regle = Some(air(6.0, [0.0; 2], 1.0));
        srv.world.set([8, 199, 8], STONE, 0);
        assert!(!srv.ignite(p) && srv.prendrait(p) == Err("Il n'y a rien à brûler ici"));
        srv.world.set([8, 199, 8], blocks::PLANKS, 0);
        assert!(srv.ignite(p));
        // Une touffe seche prend elle-meme, des qu'on l'allume.
        srv.world.set([3, 200, 3], TALLGRASS, 0);
        assert_eq!(srv.ou_allumer([3, 200, 3], [4, 200, 3]), [3, 200, 3]);
        assert!(srv.ignite([3, 200, 3]) && srv.world.get([3, 200, 3]).is_some_and(|x| x.0 == FIRE));
    }

    /// Un chemin de trois metres arrete un petit feu ; un grand, couche par le vent, le passe.
    #[test]
    fn un_chemin_arrete_un_petit_feu() {
        for (vent, passe) in [(1.4, false), (8.0, true)] {
            let mut srv = prairie(48, 16, air(6.0, [vent, 0.0], 1.0));
            for (x, z) in (20..23).flat_map(|x| (0..16).map(move |z| (x, z))) {
                srv.world.set([x, 199, z], STONE, 0);
            }
            assert!(srv.ignite([12, 200, 8]));
            srv.run_updates(if passe { 800 } else { 3600 });
            let b = bout(&srv);
            println!("vent {vent} m/s : jusqu'a {b}");
            assert!(b >= 19 && (b > 23) == passe, "vent {vent} : {b}");
        }
    }

    /// Un sapin sec flambe de bas en haut ; le meme, par temps ordinaire, non plus qu'un hetre vert, ne prend pas.
    #[test]
    fn les_resineux_flambent_par_temps_sec() {
        use shared::woods::{leaves, log};
        let arbre = |mot: &str, eau: f32| {
            let mut srv = prairie(16, 16, air(eau, [2.0, 0.0], 0.0));
            let e = woods::neuves().find(|e| woods::neuve(*e).is_some_and(|n| n.mot == mot)).unwrap();
            for y in 200..206 {
                for (x, z) in (6..=10).flat_map(|x| (6..=10).map(move |z| (x, z))) {
                    let (tronc, feuille) = ((x, z) == (8, 8), y > 200);
                    if tronc || feuille {
                        srv.world.set([x, y, z], if tronc { log(e) } else { leaves(e) }, 0);
                    }
                }
            }
            let pris = srv.ignite([7, 200, 8]);
            srv.run_updates(3600);
            let reste = (200..206).flat_map(|y| (6..=10).flat_map(move |x| (6..=10).map(move |z| [x, y, z]))).filter(|p| srv.world.get(*p).is_some_and(|x| x.0 == leaves(e))).count();
            println!("{mot}, {eau} % d'eau : pris {pris}, reste {reste} feuillages sur 120");
            (pris, reste)
        };
        let (sec, doux, hetre) = (arbre("sapin_blanc", 5.0), arbre("sapin_blanc", 13.0), arbre("hetre", 8.0));
        assert!(sec.0 && sec.1 < 40 && doux == (false, 120) && hetre == (false, 120), "{sec:?} {doux:?} {hetre:?}");
    }

    /// La lave grille l'herbe verte sans flamme, et met le feu a l'herbe seche ; l'herbe brulee repousse.
    #[test]
    fn la_lave_grille_l_herbe_et_elle_repousse() {
        for morte in [0.0, 1.0] {
            let mut srv = prairie(16, 16, air(6.0, [0.0; 2], morte));
            srv.world.set([8, 199, 8], LAVA, 0);
            for _ in 0..12 {
                srv.lava_ignites([8, 199, 8]);
            }
            let p = prises(&srv, 16, 16);
            let feux = p.iter().filter(|c| srv.world.get([c[0], 200, c[1]]).is_some_and(|x| x.0 == FIRE)).count();
            assert!(p.len() == 8 && (feux == 8) == (morte > 0.0), "{morte} : {} cases, {feux} feux", p.len());
        }
        let mut srv = prairie(16, 16, air(6.0, [0.0; 2], 0.0));
        srv.temps.hasard = Some(1e12);
        for (m, b) in [(0, GRASS), (1, FUYODO)] {
            srv.world.set([8, 199, 8], HERBE_BRULEE, m);
            srv.random_tick([8, 199, 8]);
            assert_eq!(srv.world.get([8, 199, 8]), Some((b, 0)));
        }
    }
}

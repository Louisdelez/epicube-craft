//! L'air de la vraie Terre sur les corps (fiche 12 du plan de la Terre) : le froid et le vent qui gelent, la canicule, l'eau
//! glacee, l'air trop rare des sommets ; et le courant marin qui emporte la barque et les objets. Tout vient du lieu et de
//! l'instant (`shared::planete::climat`, `courants`). Une fois par seconde, chacun en prend sa part.
use super::*;
use shared::planete::climat::{self, Air};
use shared::planete::{globe, source};
use shared::terre::GLOBE;

/// Ce que l'air a deja fait a un joueur, de 0 (rien) a 1 (il en souffre).
#[derive(Clone, Copy, Default)]
pub(crate) struct Peau {
    pub froid: f32,
    pub chaud: f32,
    pub manque: f32,
    /// Ce qu'on lui a deja dit : le froid, le chaud, l'air.
    dit: [bool; 3],
}

/// Ou est un joueur, pour l'air.
#[derive(Clone, Copy)]
struct Lieu {
    dehors: bool,
    feu: bool,
    eau: bool,
    pluie: bool,
    /// Le soleil sur la peau, de 0 a 1.
    soleil: f32,
    /// Les pieces chaudes qu'il porte, et sa tete est-elle couverte ?
    laine: usize,
    chapeau: bool,
}

/// Le ressenti sous lequel on gele, avec zero a quatre pieces chaudes.
const GELE: [f32; 5] = [-8.0, -24.0, -36.0, -48.0, -62.0];
/// Le ressenti au-dessus duquel on souffre de la chaleur.
const CUIT: f32 = 47.0;

/// Ce que gagnent (ou perdent) le froid, le chaud et le manque d'air en une seconde.
fn pas(a: &Air, l: Lieu) -> [f32; 3] {
    // Un toit coupe le vent et garde quelques degres.
    let peau = if l.dehors { a.ressenti - if l.pluie { 4.0 } else { 0.0 } } else { a.temps.degres + 8.0 };
    let mut froid = if l.feu || peau >= GELE[l.laine] { -0.05 } else { ((GELE[l.laine] - peau) / 1_200.0).min(0.1) };
    if l.eau {
        // L'eau prend la chaleur bien plus vite que l'air ; la laine mouillee aide peu.
        let eau = a.mer.max(-1.8);
        froid = if eau < 15.0 { (15.0 - eau) / 900.0 / (1.0 + 0.25 * l.laine as f32) } else { froid.min(0.0) };
    }
    let seuil = CUIT + if l.chapeau { 5.0 } else { 0.0 } - 4.0 * l.laine as f32;
    let peau = if l.dehors { a.ressenti + 7.0 * l.soleil } else { a.temps.degres - 3.0 };
    let chaud = if l.eau || l.pluie { -0.2 } else if peau > seuil { ((peau - seuil) / 2_500.0).min(0.03) } else { -0.02 };
    let k = ((0.40 - a.oxygene()) / 0.40).max(0.0);
    [froid, chaud, if k > 0.0 { 0.25 * k.powi(3) } else { -0.1 }]
}

impl Server {
    /// Le vent de ce point de la Terre, dans la grille du monde (m/s).
    pub(crate) fn vent_en(&self, p: Vec3) -> [f64; 2] {
        if !shared::terre::globe(self.dim) {
            return [0.0; 2];
        }
        climat::dans_la_grille(p.x, p.z, climat::air_ici(p.x, p.y, p.z, &self.ciel_terre()).vent).map(f64::from)
    }

    /// L'air de ce point de la Terre, avec la pluie qu'une commande force.
    pub(crate) fn air_terre(&self, p: Vec3) -> Air {
        let mut a = climat::air_ici(p.x, p.y, p.z, &self.ciel_terre());
        let t = self.temps_terre([p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]);
        (a.temps.pluie, a.temps.orage, a.temps.nuages) = (t.pluie, t.orage, t.nuages);
        a
    }

    /// Les tempetes de ce point de la Terre.
    pub(crate) fn tempete_terre(&self, p: Vec3) -> shared::ciel::Temps {
        let a = self.air_terre(p);
        // Sous terre, il n'y a que la roche.
        if p.y < -500.0 {
            return Default::default();
        }
        climat::tempete(&a, globe::direction(p.x, p.z), source::milieu_de(p.x.floor() as i32, p.z.floor() as i32), a.temps.pluie, a.temps.orage && a.temps.pluie, &self.ciel_terre())
    }

    /// Une fois par seconde : ce que l'air fait a chacun. Rien en mode creatif, ni en Paisible, ni au fond de la Terre, ou la
    /// roche a sa chaleur a elle (`Server::chaleur`).
    pub(crate) fn tick_air(&mut self) {
        if self.dim != GLOBE || self.tick % TPS as u64 != 7 {
            return;
        }
        let paisible = self.rules.difficulty == shared::rules::PEACEFUL;
        let ici: Vec<(u32, Vec3)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == GLOBE).map(|(id, c)| (*id, Vec3::from(c.pos))).collect();
        for (id, p) in ici {
            let c = &self.clients[&id];
            if paisible || shared::rules::invulnerable(c.mode) || c.sleeping.is_some() {
                self.clients.get_mut(&id).unwrap().peau = Peau::default();
                continue;
            }
            let q = [p.x.floor() as i32, (p.y + 1.0).floor() as i32, p.z.floor() as i32];
            let (jour, lampes) = self.light_levels(q, true, 0);
            // Sous un arbre, on est a l'ombre et au sec, mais dehors.
            let ciel = self.dehors(p.x, p.y + 1.0, p.z);
            let mut l = Lieu {
                dehors: ciel || !self.sous_un_toit(q),
                feu: lampes >= 10 || self.tick < c.chaud,
                eau: self.world.water(q),
                pluie: false,
                soleil: 0.0,
                laine: (0..c.armor.len()).filter(|k| shared::kori::warm(&std::array::from_fn::<_, 4, _>(|i| if i == *k { c.armor[i] } else { None }))).count().min(4),
                chapeau: c.armor[items::HEAD as usize].is_some(),
            };
            let mut a = self.air_terre(p);
            // Un lac a la temperature de l'air, pas celle de la mer la plus proche.
            if p.y > 2.0 {
                a.mer = a.temps.degres.max(0.0);
            }
            l.pluie = ciel && a.temps.pluie && !a.temps.neige;
            l.soleil = (self.ciel_terre().hauteur(globe::direction(p.x, p.z)) as f32 * 1.6).clamp(0.0, 1.0) * (1.0 - 0.8 * a.temps.nuages) * ciel as u8 as f32;
            // Dans une grotte, ni gel ni canicule : la roche garde la moyenne de l'annee.
            let grotte = !l.dehors && jour == 0;
            let mut d = pas(&a, l);
            if grotte && !l.eau {
                (d[0], d[1]) = (-0.05, -0.05);
            }
            let c = self.clients.get_mut(&id).unwrap();
            // Un vrai corps a sa chaleur a lui : `organisme` tient le froid et le chaud.
            let vrai = c.organisme.is_some();
            if vrai {
                (d[0], d[1]) = (0.0, 0.0);
            }
            let avant = c.peau;
            let m = |v: f32, d: f32| (v + d).clamp(0.0, 1.0);
            c.peau = Peau { froid: m(avant.froid, d[0]), chaud: m(avant.chaud, d[1]), manque: m(avant.manque, d[2]), dit: avant.dit };
            let peau = c.peau;
            // L'air rare et la chaleur fatiguent avant de blesser.
            c.exhaustion += (0.65 - a.oxygene()).max(0.0) as f64 * 0.25 + if peau.chaud > 0.4 { 0.12 } else { 0.0 };
            let mots = [
                (peau.froid, "Le froid te gagne : couvre-toi chaudement, abrite-toi ou approche-toi d'un feu"),
                (peau.chaud, "La chaleur t'accable : trouve de l'ombre, de l'eau ou un chapeau, et bois"),
                (peau.manque, "L'air est trop rare ici : redescends"),
            ];
            let mut dire = None;
            for (k, (v, mot)) in mots.into_iter().enumerate() {
                if v > 0.35 && !c.peau.dit[k] && !(vrai && k < 2) {
                    c.peau.dit[k] = true;
                    dire = Some(if k == 0 && l.eau { "L'eau est glacée : sors-en vite" } else { mot });
                } else if v < 0.05 {
                    c.peau.dit[k] = false;
                }
            }
            if let Some(t) = dire {
                self.info(id, t);
            }
            // Le gel vient par `kori` (voir `tick` : `gele_dehors`) ; le reste blesse ici, toutes les quatre secondes.
            if self.tick / TPS as u64 % 4 == 0 {
                for (v, d) in [(peau.chaud, blessure::Dmg::Canicule), (peau.manque, blessure::Dmg::Altitude)] {
                    if v >= 1.0 && !(vrai && d == blessure::Dmg::Canicule) {
                        self.hurt(id, 1.0, d, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                    }
                }
            }
        }
    }

    /// Y a-t-il un toit au-dessus de ce point ? Le feuillage et la neige qu'il porte n'en sont pas un.
    pub(crate) fn sous_un_toit(&self, q: [i32; 3]) -> bool {
        self.world.column_find(q[0], q[2], |b, _| b != blocks::AIR && b != blocks::SNOW_LAYER && !shared::woods::is_leaves(b)).is_some_and(|t| t > q[1])
    }

    /// Le froid de l'air ou de l'eau a-t-il fini de gagner ce joueur ?
    pub(crate) fn gele_dehors(&self, c: &Client) -> bool {
        c.dim == GLOBE && c.peau.froid >= 1.0
    }

    /// Le courant de la mer en ce point, en metres par seconde dans la grille du monde : rien hors de l'eau de mer.
    pub(crate) fn courant_marin(&self, p: Vec3) -> [f64; 2] {
        if self.dim != GLOBE || p.y > 1.0 || !self.world.water([p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]) {
            return [0.0; 2];
        }
        shared::planete::courants::poussee(p.x, p.y, p.z, &self.ciel_terre())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(lat: f64, lon: f64, y: f64, mois: u32, h: f64) -> Air {
        climat::air_en(globe::direction_latlon(lat, lon), y, &shared::planete::astres::Ciel::du(shared::planete::astres::julien(2027, mois, 15, h)))
    }

    const NU: Lieu = Lieu { dehors: true, feu: false, eau: false, pluie: false, soleil: 0.0, laine: 0, chapeau: false };

    /// Un arbre n'est ni un toit ni une grotte ; une dalle de pierre en est un.
    #[test]
    fn un_arbre_n_est_pas_un_toit() {
        let (mut srv, [x, y, z]) = crate::champs::essai::champ(shared::terre::USA, shared::usa::contrees::HERBES_HAUTES);
        let q = [x, y + 1, z];
        assert!(!srv.sous_un_toit(q));
        for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            srv.world.set([x + a, y + 5, z + b], shared::woods::leaves(shared::woods::CHENE_BLANC), 0);
        }
        assert!(!srv.dehors(x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5) && !srv.sous_un_toit(q));
        assert!(srv.light_levels(q, true, 0).0 > 0, "sous un arbre, il fait jour");
        srv.world.set([x, y + 6, z], blocks::STONE, 0);
        assert!(srv.sous_un_toit(q));
    }

    /// Le vrai froid gele, le manteau et le feu en gardent ; le Sahara accable au soleil ; l'air de l'Everest manque.
    #[test]
    fn l_air_fait_ce_qu_il_doit() {
        let iakoutsk = en(62.0, 129.7, 100.0, 1, 0.0);
        assert!(pas(&iakoutsk, NU)[0] > 0.02, "{iakoutsk:?}");
        assert!(pas(&iakoutsk, Lieu { laine: 4, ..NU })[0] < pas(&iakoutsk, NU)[0] / 2.0);
        assert!(pas(&iakoutsk, Lieu { feu: true, ..NU })[0] < 0.0);
        // Un ete de France ne fait rien a personne, un hiver de Paris non plus a qui a un manteau.
        for m in [1, 4, 7, 10] {
            let a = en(48.85, 2.35, 40.0, m, 12.0);
            let p = pas(&a, Lieu { laine: 1, soleil: 0.5, ..NU });
            assert!(p.iter().all(|v| *v <= 0.0), "{m} {p:?} {a:?}");
        }
        let sahara: Vec<Air> = (1..=28).map(|_| en(24.0, 1.0, 300.0, 7, 14.0)).collect();
        assert!(pas(&sahara[0], Lieu { soleil: 1.0, ..NU })[1] > 0.0, "{:?}", sahara[0]);
        assert!(pas(&sahara[0], Lieu { soleil: 1.0, eau: true, ..NU })[1] < 0.0);
        let (camp, sommet, haut) = (en(27.99, 86.9, 5_300.0, 5, 8.0), en(27.99, 86.9, 8_849.0, 5, 8.0), en(27.99, 86.9, 16_000.0, 5, 8.0));
        assert!(pas(&camp, NU)[2] < 0.0);
        let t = 1.0 / pas(&sommet, NU)[2];
        assert!((200.0..3_000.0).contains(&t), "{t} s au sommet");
        assert!(1.0 / pas(&haut, NU)[2] < 30.0);
        // L'eau du pole en une minute, celle des tropiques jamais.
        let (nord, sud) = (en(75.0, 0.0, 0.0, 2, 12.0), en(5.0, -30.0, 0.0, 2, 12.0));
        assert!(pas(&nord, Lieu { eau: true, ..NU })[0] > 0.012 && pas(&sud, Lieu { eau: true, ..NU })[0] <= 0.0, "{} {}", nord.mer, sud.mer);
    }
}

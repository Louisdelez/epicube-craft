//! Le ciel des pays (lot F5 du plan de la Suisse) : chaque pays donne son temps, ses tempetes et ses couleurs (`Ciel`,
//! dans sa fiche). Rien ici ne tient d'etat : le serveur et les joueurs calculent la meme chose de la graine, du jour, de
//! l'heure et de la meteo du pays, sans se parler. Le Japon n'a que sa pluie, sa neige et son orage.
use crate::gen::{Pays, Seed};
use crate::terre::{nation, Terre};
use crate::util::hash;

/// Ce qu'un pays met dans son ciel.
pub struct Ciel {
    /// Le temps d'une contree : ce qui tombe y est-il de la neige, pleut-il, l'orage gronde-t-il, l'heure, le jour.
    pub temps: fn(Pays, bool, bool, bool, f64, u64) -> Temps,
    /// Les tornades a `r` blocs d'un point (x, z), ce jour et a cette heure, sous un orage.
    pub tornades: fn(Seed, f64, f64, f64, u64, f64, f64) -> Vec<Tornade>,
    /// Le grand geyser le plus proche de (x, z), a `r` blocs au plus.
    pub geyser: fn(Seed, i32, i32, i32) -> Option<[i32; 3]>,
    pub teintes: &'static Teintes,
    /// Ses montagnes ont des couloirs d'avalanche (`suisse::avalanches`).
    pub avalanches: bool,
}

/// Ce monde a-t-il des avalanches ?
pub fn avalanches(d: Terre) -> bool {
    ciel(d).is_some_and(|c| c.avalanches)
}

/// Les couleurs d'un ciel : la brume de chaque temps, les draperies de l'aurore de bas en haut, la poussiere qui vole.
pub struct Teintes {
    pub blizzard: [f32; 3],
    pub poussiere: [f32; 3],
    pub brume: [f32; 3],
    pub geant: [f32; 3],
    pub ouragan: [f32; 3],
    pub aurore: [[f32; 3]; 4],
    pub grain: [u8; 3],
}

/// Le ciel de ce monde, s'il en a un a lui.
pub fn ciel(d: Terre) -> Option<&'static Ciel> {
    if d == crate::terre::GLOBE {
        return Some(&LA_TERRE);
    }
    nation(d)?.ciel
}

/// Le ciel de la vraie Terre : son temps se lit du lieu et de l'instant (`planete::climat::tempete`), pas de la contree.
static LA_TERRE: Ciel = Ciel { temps: |_, _, _, _, _, _| Temps::default(), tornades: tornades_de_la_terre, geyser: |_, _, _, _| None, teintes: &crate::usa::ciel::TEINTES, avalanches: false };

/// Les tornades de la Terre : dans l'allee des tornades, de mars a aout, l'apres-midi, sous un orage geant.
fn tornades_de_la_terre(graine: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64) -> Vec<Tornade> {
    use crate::planete::{astres, climat, globe};
    let (lat, lon) = globe::latlon_de(x, z);
    if !(28.0..49.0).contains(&lat) || !(-104.0..-82.0).contains(&lon) {
        return Vec::new();
    }
    let ici = astres::maintenant(jour, heure);
    if !(3..=8).contains(&astres::date(ici.jd).1) {
        return Vec::new();
    }
    let a = climat::air_ici(x, 300.0, z, &ici);
    if climat::tempete(&a, globe::direction(x, z), crate::planete::milieu::GRANDES_PLAINES, a.temps.pluie, a.temps.orage, &ici).geant < 0.4 {
        return Vec::new();
    }
    crate::usa::ciel::semees(graine, x, z, r, jour, ici.heure_solaire(lon), echelle)
}

/// Le temps en une contree de ce monde. `neige` : ce qui tombe ici est de la neige. `heure` : 0 a l'aube, 0,25 a midi,
/// 0,5 au coucher, 0,75 a minuit.
pub fn temps(d: Terre, p: Pays, neige: bool, pluie: bool, orage: bool, heure: f64, jour: u64) -> Temps {
    ciel(d).map_or(Temps::default(), |c| (c.temps)(p, neige, pluie, orage, heure, jour))
}

/// Les tornades a `r` blocs d'un point de ce monde ; `echelle` : combien de secondes du monde passent en une vraie seconde.
pub fn tornades(d: Terre, seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64) -> Vec<Tornade> {
    ciel(d).map_or(Vec::new(), |c| (c.tornades)(seed, x, z, r, jour, heure, echelle))
}

/// Le grand geyser le plus proche d'un point de ce monde.
pub fn geyser(d: Terre, seed: Seed, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    (ciel(d)?.geyser)(seed, x, z, r)
}

/// Le temps qu'il fait en un lieu : chaque force va de 0 (rien) a 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Temps {
    /// L'orage geant des plaines : le ciel noir et vert, les eclairs en nappe.
    pub geant: f32,
    /// La grele, par averses, au coeur de l'orage geant.
    pub grele: f32,
    /// Le blizzard : on ne voit plus a dix blocs ; s'abriter ou geler.
    pub blizzard: f32,
    /// La tempete de poussiere : un mur brun, une lumiere orange.
    pub poussiere: f32,
    /// Le brouillard de mer, le matin.
    pub brume: f32,
    /// L'aurore, la nuit, au nord.
    pub aurore: f32,
    /// L'ouragan : la pluie couchee et le vent ; nul dans l'oeil.
    pub ouragan: f32,
    /// L'oeil de l'ouragan : l'accalmie du milieu.
    pub oeil: f32,
    /// La mer de brouillard, le matin : tout est gris sous `MER` blocs au-dessus des lacs, clair au-dessus.
    pub mer: f32,
    /// Le foehn : un vent chaud et sec ; l'air est limpide, la neige fond, le feu court.
    pub foehn: f32,
    /// La bise : un vent froid du nord-est ; l'eau gele au bord des quais.
    pub bise: f32,
    /// L'orage de montagne : il eclate vite sur les aretes, l'apres-midi, meme sous un ciel du matin bleu.
    pub orage: f32,
    /// L'embrasement : la roche des cimes rosit au coucher du soleil. Sans effet, seulement beau.
    pub embrase: f32,
}

/// Le haut de la mer de brouillard, en blocs au-dessus des lacs.
pub const MER: f32 = 60.0;

/// 1 entre `a` et `b`, 0 dehors, en glissant sur `d`.
pub fn creneau(v: f64, a: f64, b: f64, d: f64) -> f32 {
    (((v - a) / d).clamp(0.0, 1.0) * ((b - v) / d).clamp(0.0, 1.0)) as f32
}

impl Temps {
    /// Jusqu'ou l'on voit, en blocs ; None si l'air est clair.
    pub fn vue(&self) -> Option<f32> {
        let mut v = f32::INFINITY;
        for (force, loin) in [(self.blizzard, 10.0), (self.poussiere, 30.0), (self.brume, 46.0), (self.grele, 70.0), (self.ouragan, 56.0)] {
            if force > 0.01 {
                // Le voile arrive de loin : de 400 blocs jusqu'au bout.
                v = v.min(400.0 * (loin / 400.0f32).powf(force));
            }
        }
        v.is_finite().then_some(v)
    }

    /// Jusqu'ou l'on voit dans la mer de brouillard, a `haut` blocs au-dessus des lacs ; None au-dessus, ou sans elle.
    /// Le bord est net : un bloc et demi de passage.
    pub fn dans_la_mer(&self, haut: f32) -> Option<f32> {
        let k = self.mer * ((MER - haut) / 1.5).clamp(0.0, 1.0);
        (k > 0.01).then(|| 400.0 * (18.0 / 400.0f32).powf(k))
    }

    /// De quoi la brume est faite : sa couleur dans ce pays, et sa part.
    pub fn voile(&self, t: &Teintes) -> ([f32; 3], f32) {
        [(self.blizzard, t.blizzard), (self.poussiere, t.poussiere), (self.brume, t.brume), (self.geant, t.geant), (self.ouragan, t.ouragan), (self.orage * 0.8, t.geant)]
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(([0.0; 3], 0.0), |(f, c)| (c, f))
    }

    /// La force du vent : il pousse ce qui est dehors, et couche la pluie.
    pub fn vent(&self) -> f32 {
        (self.ouragan).max(self.blizzard * 0.7).max(self.poussiere * 0.7).max(self.geant * 0.35).max(self.bise * 0.45).max(self.foehn * 0.4).max(self.orage * 0.5)
    }

    /// Vers l'autre, de `k` (0 a 1) : un temps ne change pas d'un coup.
    pub fn vers(self, b: Temps, k: f32) -> Temps {
        let m = |a: f32, b: f32| if (a - b).abs() < 0.002 { b } else { a + (b - a) * k };
        Temps {
            geant: m(self.geant, b.geant),
            grele: m(self.grele, b.grele),
            blizzard: m(self.blizzard, b.blizzard),
            poussiere: m(self.poussiere, b.poussiere),
            brume: m(self.brume, b.brume),
            aurore: m(self.aurore, b.aurore),
            ouragan: m(self.ouragan, b.ouragan),
            oeil: m(self.oeil, b.oeil),
            mer: m(self.mer, b.mer),
            foehn: m(self.foehn, b.foehn),
            bise: m(self.bise, b.bise),
            orage: m(self.orage, b.orage),
            embrase: m(self.embrase, b.embrase),
        }
    }
}

/// D'ou vient le vent ce jour-la : un vecteur d'un bloc, qui tourne un peu avec l'heure.
pub fn rose(jour: u64, heure: f64) -> [f32; 2] {
    let a = (hash(jour as i32, 0x4010, 0, 0x5EED) % 628) as f32 / 100.0 + (heure * 25.0).sin() as f32 * 0.4;
    [a.cos(), a.sin()]
}

/// Jusqu'ou elle attrape ce qui est au sol.
pub const PRISE: f64 = 13.0;
/// La hauteur de l'entonnoir.
pub const ENTONNOIR: f64 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tornade {
    /// Le pied de l'entonnoir (x, z).
    pub x: f64,
    pub z: f64,
    /// Sa force, de 0 (elle nait ou meurt) a 1.
    pub force: f64,
    pub grain: u32,
}

impl Tornade {
    /// Le rayon de l'entonnoir a cette hauteur au-dessus du sol.
    pub fn rayon(&self, h: f64) -> f64 {
        (2.2 + 15.0 * (h.max(0.0) / ENTONNOIR).powf(1.35)) * (0.5 + 0.5 * self.force)
    }

    /// Le vent de la tornade en un point, `h` blocs au-dessus de son pied : il tourne, aspire et souleve (blocs par
    /// seconde). None hors de sa prise.
    pub fn vent(&self, x: f64, z: f64, h: f64) -> Option<[f64; 3]> {
        let (dx, dz) = (x - self.x, z - self.z);
        let d = (dx * dx + dz * dz).sqrt().max(0.2);
        if d > PRISE + h.max(0.0) * 0.12 || !(-6.0..34.0).contains(&h) || self.force < 0.25 {
            return None;
        }
        let k = self.force * (1.0 - d / (PRISE + 8.0));
        let (tour, aspire) = (13.0 * k, if d > 3.0 { 7.0 * k } else { -2.0 });
        // Elle souleve pres de l'axe, et relache en haut.
        let leve = 11.0 * k * (1.0 - h / 30.0) * (1.0 - (d / PRISE).powi(2) * 0.8);
        Some([(-dz * tour - dx * aspire) / d, leve, (dx * tour - dz * aspire) / d])
    }
}

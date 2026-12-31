//! Les machines qui fabriquent ce que l'on batit a l'atelier. Chacune a sa finesse (le plus petit cube qu'elle sait faire), sa
//! grandeur (le plus grand ouvrage qu'elle porte), ses matieres, ce qu'elle prend de courant, et la place qu'elle tient. Les chiffres
//! et leurs sources sont dans docs/plan-ateliers.md ; ici, un cube vaut le plus petit detail que la vraie machine tient a coup sur.
use crate::apport as ap;
use crate::blocks::B;
use crate::science::matieres::Nature;
use crate::science::ouvrage::Ouvrage;
use crate::science::plan::{cube, Corps, Echelle, Forme};
use crate::sortes::{self, Sorte};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub use crate::departs::{departs, DEPART};

pub struct Machine {
    pub bloc: B,
    pub nom: &'static str,
    /// Ce qu'elle fait, en une phrase.
    pub metier: &'static str,
    /// Le plus petit cube, celui par ou l'on commence (nm), et le plus grand ouvrage (nm).
    pub fin: u32,
    pub defaut: u32,
    pub grand: u64,
    /// Sa puissance (W) ; ce que prend la preparation d'une fabrication, puis chaque kilo (J).
    pub watts: f64,
    pub prepare: f64,
    pub par_kilo: f64,
    /// Combien de chassis doivent la toucher : la place que tient la vraie.
    pub chassis: usize,
    /// Comment elle s'y prend, dans l'ordre.
    pub procede: &'static [&'static str],
}

/// Un joule par gramme de copeaux : couper un millimetre cube d'acier en prend trois, et une piece en perd le double de ce qu'elle pese.
const COUPER: f64 = 1.2e6;
const M: u64 = 1_000_000_000;
const CM: u64 = M / 100;
const MM: u32 = 1_000_000;

/// Les mains n'ont pas de bloc : on les a toujours sur soi.
pub const SANS_BLOC: B = B::MAX;
/// Ou elles se rangent dans `MACHINES`.
pub const MAINS: usize = 10;

/// De la plus simple a la plus fine, puis les tres grandes ; puis, a la suite, les mains et les metiers du village (leur rang s'ecrit
/// dans les fiches des schemas : on n'en change pas l'ordre).
pub static MACHINES: [Machine; 15] = [
    Machine {
        bloc: ap::ATELIER, nom: "Atelier de montage", metier: "Tout ce qui se fait à la main, pièce par pièce.",
        fin: 5 * MM, defaut: 62_500_000, grand: 8 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Tracer les cotes sur la matière.", "Scier et limer chaque pièce.", "Percer et tarauder.", "Assembler, visser ou souder.", "Vérifier au pied à coulisse."],
    },
    Machine {
        bloc: ap::TOUR_HORLOGER, nom: "Tour d'horloger", metier: "De toutes petites pièces de métal, tournées sous la loupe.",
        fin: MM / 10, defaut: MM / 2, grand: 10 * CM, watts: 90.0, prepare: 2e4, par_kilo: COUPER, chassis: 0,
        procede: &["Serrer la barre dans la pince.", "Tourner à la loupe, passe après passe.", "Tailler les dents à la fraise.", "Polir les pivots.", "Monter à la brucelle."],
    },
    Machine {
        bloc: ap::CENTRE_USINAGE, nom: "Centre d'usinage", metier: "Des pièces précises, taillées dans la masse par une fraise que guide un programme.",
        fin: MM, defaut: 10 * MM, grand: 2 * M, watts: 1.5e4, prepare: 3e5, par_kilo: COUPER, chassis: 6,
        procede: &["Brider le brut sur la table.", "Ébaucher à grande fraise.", "Finir à petite fraise, sous l'arrosage.", "Palper et corriger les cotes.", "Ébavurer et assembler."],
    },
    Machine {
        bloc: ap::GRAVEUSE_CARTES, nom: "Graveuse de cartes", metier: "Des cartes et leurs pistes de cuivre, et les composants qu'on y soude.",
        fin: MM / 10, defaut: MM, grand: 60 * CM, watts: 2e3, prepare: 2e5, par_kilo: 1e6, chassis: 2,
        procede: &["Insoler le vernis à travers le dessin des pistes.", "Dissoudre le cuivre de trop.", "Percer et métalliser les trous.", "Poser les composants.", "Souder au four."],
    },
    Machine {
        bloc: ap::ALIGNEUR, nom: "Aligneur de masques", metier: "Une lampe à mercure et un masque posé sur le silicium : des traits d'un micron, les puces des années 1980.",
        fin: 1_000, defaut: MM, grand: 10 * CM, watts: 2e3, prepare: 4e5, par_kilo: 0.0, chassis: 4,
        procede: &["Oxyder la plaquette au four.", "Étaler la résine en tournant.", "Aligner le masque et l'éclairer à 365 nanomètres.", "Graver, doper, recuire.", "Recommencer pour chaque couche.", "Déposer les fils et découper."],
    },
    Machine {
        // Une couche d'une plaquette : la puissance de la machine, partagee entre les plaquettes d'une heure (ordre de grandeur).
        bloc: ap::SCANNER_DUV, nom: "Scanner à immersion", metier: "Un laser de 193 nanomètres à travers une goutte d'eau : des traits de 40 nanomètres.",
        fin: 40, defaut: MM, grand: 33 * MM as u64, watts: 1.5e5, prepare: 6e6, par_kilo: 0.0, chassis: 12,
        procede: &["Polir la plaquette à l'atome près.", "Étaler la résine en tournant.", "Balayer le masque au laser de 193 nanomètres, sous l'eau.", "Graver au plasma, doper par faisceau d'ions.", "Recommencer pour chaque couche.", "Empiler les fils de cuivre et découper."],
    },
    Machine {
        bloc: ap::SCANNER_EUV, nom: "Scanner EUV", metier: "Une lumière de 13,5 nanomètres, née de gouttes d'étain, dans le vide : le plus fin que l'on sache graver.",
        fin: 13, defaut: MM, grand: 33 * MM as u64, watts: 1e6, prepare: 2.2e7, par_kilo: 0.0, chassis: 24,
        procede: &["Faire le vide dans toute la machine.", "Frapper des gouttes d'étain au laser, cinquante mille fois par seconde.", "Renvoyer la lumière par des miroirs, sur le masque puis la plaquette.", "Graver au plasma, doper par faisceau d'ions.", "Recommencer pour chaque couche fine.", "Empiler les fils de cuivre et découper."],
    },
    Machine {
        bloc: ap::PRESSE_PNEUS, nom: "Presse à pneus géants", metier: "De la gomme crue, une carcasse d'acier, un moule chaud : les pneus des plus gros engins.",
        fin: 25 * MM, defaut: 62_500_000, grand: 5 * M, watts: 2e5, prepare: 5e6, par_kilo: 1e6, chassis: 16,
        procede: &["Mélanger la gomme, le noir de carbone et le soufre.", "Enrouler les nappes de câbles d'acier.", "Poser la bande de roulement.", "Fermer le moule et cuire à la vapeur.", "Démouler et laisser refroidir."],
    },
    Machine {
        bloc: ap::FONDERIE, nom: "Fonderie", metier: "De grosses pièces de métal, coulées dans le sable puis reprises.",
        fin: 10 * MM, defaut: 62_500_000, grand: 8 * M, watts: 1e6, prepare: 5e6, par_kilo: 1.4e6, chassis: 12,
        procede: &["Tasser le sable autour du modèle.", "Fondre le métal au four à arc.", "Couler d'un trait, sans arrêt.", "Laisser refroidir et casser le moule.", "Reprendre les portées à la fraise."],
    },
    Machine {
        bloc: ap::CHANTIER_NAVAL, nom: "Chantier naval", metier: "Ce qui ne tient dans aucun atelier : des blocs soudés sous un portique, puis assemblés.",
        fin: 250 * MM, defaut: M as u32, grand: 128 * M, watts: 2e6, prepare: 2e7, par_kilo: 3e5, chassis: 40,
        procede: &["Découper les tôles au plasma.", "Souder les blocs au sol.", "Les lever au portique et les accoster.", "Souder les joints et les radiographier.", "Équiper, peindre, livrer."],
    },
    Machine {
        bloc: SANS_BLOC, nom: "Mains nues", metier: "Fendre, casser, lier, pétrir, empiler : ce que l'on fait n'importe où, sans outil ni table.",
        fin: 5 * MM, defaut: 25 * MM, grand: 3 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Choisir les morceaux.", "Fendre au coin, casser à la pierre.", "Assembler et lier."],
    },
    Machine {
        bloc: crate::blocks::CRAFT, nom: "Établi", metier: "Le bois à la scie et au rabot, la tôle à la cisaille, et tout ce qui s'assemble à la main.",
        fin: MM, defaut: 62_500_000, grand: 4 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Tracer les cotes sur le bois.", "Scier et raboter chaque pièce.", "Percer, coller, cheviller.", "Poncer et finir."],
    },
    Machine {
        bloc: crate::blocks::KAJIBA, nom: "Forge", metier: "Le fer et l'acier, chauffés au rouge puis martelés sur l'enclume.",
        fin: MM, defaut: 25 * MM, grand: 4 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Porter le métal au jaune, vers mille deux cents degrés.", "L'étirer et le plier au marteau, avant qu'il ne noircisse.", "Le réchauffer, et recommencer.", "Tremper, puis affûter.", "Emmancher."],
    },
    Machine {
        bloc: crate::blocks::ISHIKIRI, nom: "Taille de pierre", metier: "La pierre, la brique et la tuile : dégrossies au ciseau, puis dressées à la meule.",
        fin: 5 * MM, defaut: 125 * MM, grand: 4 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Tracer sur la pierre.", "Dégrossir au ciseau et à la massette.", "Dresser les faces à la meule.", "Graver le dessin."],
    },
    Machine {
        bloc: crate::blocks::LOOM, nom: "Métier à tisser", metier: "Les étoffes, les tapis et ce que l'on coud.",
        fin: MM, defaut: 62_500_000, grand: 4 * M, watts: 0.0, prepare: 0.0, par_kilo: 0.0, chassis: 0,
        procede: &["Tendre la chaîne.", "Passer la trame, et la tasser au peigne.", "Teindre.", "Couper et coudre."],
    },
];

pub fn machine(b: B) -> Option<&'static Machine> {
    rang(b).map(|k| &MACHINES[k])
}
/// Le rang de la machine qu'est ce bloc ; l'etabli d'horloger est un etabli.
pub fn rang(b: B) -> Option<usize> {
    let b = if b == ap::ETABLI_HORLOGER { crate::blocks::CRAFT } else { b };
    MACHINES.iter().position(|m| m.bloc == b)
}

/// Pourquoi une machine refuse un corps ou un ouvrage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refus {
    TropFin,
    TropGrand,
    Matiere,
    Forme,
    Trait,
    Vide,
    /// Une piece de metal ou de gomme trop longue pour des mains.
    ALaMain,
    /// Trop fin, ou trop lourd, pour des mains sans outil.
    SansOutil,
    /// Du fer ou de l'acier massif : il lui faut le feu.
    AuFeu,
}
impl Refus {
    pub fn dit(self) -> &'static str {
        match self {
            Refus::TropFin => "Ses cubes sont trop fins pour cette machine.",
            Refus::TropGrand => "C'est trop grand pour cette machine.",
            Refus::Matiere => "Cette machine ne travaille pas cette matière.",
            Refus::Forme => "Cette machine ne sait pas faire cette forme.",
            Refus::Trait => "Ce trait est trop fin pour cette machine.",
            Refus::Vide => "Il n'y a rien à fabriquer.",
            Refus::ALaMain => "À la main, une pièce de métal ou de gomme ne passe pas deux mètres.",
            Refus::SansOutil => "À mains nues, on fait de petites choses, ou l'on fend et l'on empile de gros morceaux ; le reste demande un établi.",
            Refus::AuFeu => "Le fer et l'acier se forgent au feu ; ici, on ne travaille que la tôle et le petit métal.",
        }
    }
}

/// Le bit de la meta d'une machine qui travaille.
pub const TRAVAILLE: u8 = 8;
/// Une plaquette est plate : avec ses billes, ce qui sort d'une machine a graver ne passe pas quatre millimetres (nm).
const EPAIS: u64 = 4_000_000;

/// La plus longue piece de metal ou de gomme que l'on forme sans machine (nm).
const A_LA_MAIN: u64 = 2 * M;
/// Ce que des mains nues portent et faconnent en petits morceaux, et le metal que l'on travaille a froid sur un etabli (kg).
const DANS_LA_MAIN: f64 = 6.0;
const A_FROID: (f64, f64) = (0.6, 6.0);
/// Les gros morceaux que l'on fend et que l'on empile sans outil (nm).
const GROS: u32 = 250 * MM;
const PIERRES: u32 = 125 * MM;
/// Le jaune du fer que l'on bat (degres Celsius) : il se forge de la vers mille deux cent cinquante ; en dessous, il casse sous le marteau.
pub const FORGEABLE: f64 = 900.0;
/// Ce qui ne se forme qu'au feu.
fn se_forge(c: &Corps) -> bool {
    // Une tole de trois millimetres se plie encore a froid ; une lame plus epaisse se bat au rouge.
    (c.forme == Forme::Massif || c.forme == Forme::Feuille && c.mesure > 3_000) && matches!(c.m().mot, "fer" | "acier" | "fonte" | "titane" | "tungstene")
}
/// Cet ouvrage demande-t-il le feu ? Un clou, une charniere se font a froid.
pub fn au_feu(o: &Ouvrage) -> bool {
    pese(o, &se_forge) > A_FROID.0
}
/// Le poids de ce qui verifie cela (kg).
fn pese(o: &Ouvrage, f: &dyn Fn(&Corps) -> bool) -> f64 {
    o.compte().iter().map(|((_, c), n)| (o.corps[*c as usize - 1], *n)).filter(|x| f(&x.0)).map(|(c, n)| n as f64 * sortes::kilos_du_cube(o.pas, &c)).sum()
}
/// Un corps de metal ou de gomme, d'un seul tenant, plus long que cela.
fn trop_long(o: &Ouvrage, max: u64) -> Option<Corps> {
    let lourd: Vec<bool> = std::iter::once(false).chain(o.corps.iter().map(|c| c.forme == Forme::Massif && (c.m().nature == Nature::Metal || c.m().mot == "caoutchouc"))).collect();
    let mut vu = vec![false; o.cases.len()];
    let mut file = Vec::new();
    for i in 0..o.cases.len() {
        let c = o.cases[i];
        if vu[i] || !lourd[c as usize] {
            continue;
        }
        vu[i] = true;
        file.push(i);
        let (mut a, mut b) = (o.p(i), o.p(i));
        while let Some(j) = file.pop() {
            let p = o.p(j);
            for k in 0..3 {
                (a[k], b[k]) = (a[k].min(p[k]), b[k].max(p[k]));
                for d in [-1i32, 1] {
                    let mut q = p.map(|x| x as i32);
                    q[k] += d;
                    if let Some(j) = o.dedans(q).filter(|j| !vu[*j] && o.cases[*j] == c) {
                        vu[j] = true;
                        file.push(j);
                    }
                }
            }
        }
        if (0..3).any(|k| (b[k] - a[k] + 1) as u64 * o.pas as u64 > max) {
            return o.corps.get(c as usize - 1).copied();
        }
    }
    None
}

impl Machine {
    /// Y assemble-t-on des puces deja gravees ?
    pub fn assemble(&self) -> bool {
        matches!(self.bloc, ap::ATELIER | ap::GRAVEUSE_CARTES)
    }
    /// Les mains et les metiers du village.
    pub fn simple(&self) -> bool {
        matches!(self.bloc, SANS_BLOC | crate::blocks::CRAFT | crate::blocks::KAJIBA | crate::blocks::ISHIKIRI | crate::blocks::LOOM)
    }
    /// Grave-t-elle le silicium ?
    pub fn grave(&self) -> bool {
        matches!(self.bloc, ap::ALIGNEUR | ap::SCANNER_DUV | ap::SCANNER_EUV)
    }
    /// Fait-elle ce corps, avec des cubes de ce cote ?
    pub fn accepte(&self, c: &Corps) -> Result<(), Refus> {
        // Une puce deja gravee se soude sur sa carte (`composants`).
        if c.forme == Forme::Grave && self.assemble() {
            return Ok(());
        }
        let m = c.m();
        let metal = m.nature == Nature::Metal;
        let semi = matches!(m.nature, Nature::SemiN | Nature::SemiP);
        // Un transistor seul se scie dans un cristal et se soude a la main, comme les premiers, en 1947 et en 1954 ; en graver des
        // milliers sur une plaque demande les machines a graver (`Forme::Grave`).
        let silicium = semi && m.mot.starts_with("silicium");
        let bon = match self.bloc {
            ap::ATELIER => true,
            SANS_BLOC => !semi && !metal && m.nature != Nature::Electrolyte && !matches!(m.mot, "verre" | "porcelaine" | "beton" | "brique" | "silice" | "caoutchouc"),
            crate::blocks::CRAFT => !semi,
            crate::blocks::KAJIBA => !semi,
            crate::blocks::ISHIKIRI => m.pierre() || matches!(m.mot, "pigment" | "laque" | "cire" | "platre" | "beton" | "verre" | "piece" | "or"),
            crate::blocks::LOOM => m.souple() && m.mot != "caoutchouc" || matches!(m.mot, "corde" | "paille" | "feuillage" | "plume" | "pigment" | "laque" | "cire" | "piece"),
            ap::TOUR_HORLOGER => metal || matches!(m.mot, "verre" | "silice" | "mica" | "ferrite" | "ferrite_douce" | "lame_d_air" | "vide" | "air" | "chene" | "porcelaine"),
            ap::CENTRE_USINAGE => !semi && !matches!(m.mot, "coton" | "papier" | "glace" | "charbon_grains" | "propergol"),
            ap::GRAVEUSE_CARTES => !silicium && !matches!(m.mot, "chene" | "pin" | "brique" | "granite" | "coton" | "cuir" | "charbon" | "charbon_bois" | "glace" | "propergol") && m.nature != Nature::Electrolyte,
            ap::ALIGNEUR | ap::SCANNER_DUV | ap::SCANNER_EUV => semi || metal || matches!(m.mot, "verre" | "silice" | "titanate" | "porcelaine" | "mica" | "lame_d_air" | "vide" | "caoutchouc"),
            ap::PRESSE_PNEUS => matches!(m.mot, "caoutchouc" | "acier" | "coton" | "fer" | "air" | "lame_d_air"),
            ap::FONDERIE => metal || m.nature == Nature::Electrolyte || matches!(m.mot, "brique" | "porcelaine" | "granite"),
            _ => !semi,
        };
        if !bon {
            return Err(Refus::Matiere);
        }
        // Un aimant, un bobinage, un piston, une carte : l'atelier de montage, et les machines. Une dalle, une planche qui glissent entre
        // deux rebords, un doigt de jeu : tout le monde sait faire.
        let porte = c.forme == Forme::Coulisse && !metal && c.mesure >= 1000;
        if self.simple() && !porte && !matches!(c.forme, Forme::Massif | Forme::Fil | Forme::Feuille | Forme::Perce) {
            return Err(Refus::Forme);
        }
        match c.forme {
            // Une feuille battue ou laminee se pose a la main : le batteur d'or descend au dixieme de micron, le reste au micron. Plus
            // fin, c'est un depot sous vide. L'oxyde de silicium, lui, pousse tout seul dans un four chaud.
            Forme::Film if !self.grave() && (c.mesure as u32) < if m.mot == "silice" { 10 } else if metal { 100 } else { 1000 } => Err(Refus::Forme),
            Forme::Grave if !self.grave() => Err(Refus::Forme),
            Forme::Grave if (c.mesure as u32) < self.fin => Err(Refus::Trait),
            Forme::Imprime if !matches!(self.bloc, ap::ATELIER | ap::GRAVEUSE_CARTES) => Err(Refus::Forme),
            Forme::Bobine | Forme::Fil if self.bloc == ap::PRESSE_PNEUS && m.mot != "acier" => Err(Refus::Forme),
            _ => Ok(()),
        }
    }
    /// Sait-elle faire cet ouvrage ? Sinon, pourquoi, et le corps qui l'arrete.
    pub fn sait(&self, o: &Ouvrage) -> Result<(), (Refus, Option<Corps>)> {
        let Some((a, b)) = o.bornes() else { return Err((Refus::Vide, None)) };
        if o.pas < self.fin {
            return Err((Refus::TropFin, None));
        }
        if (0..3).any(|k| (b[k] - a[k] + 1) as u64 * o.pas as u64 > self.grand) {
            return Err((Refus::TropGrand, None));
        }
        if self.grave() && (b[1] - a[1] + 1) as u64 * o.pas as u64 > EPAIS {
            return Err((Refus::TropGrand, None));
        }
        let mut sert = [false; 256];
        o.cases.iter().for_each(|c| sert[*c as usize] = true);
        for (_, c) in o.corps.iter().enumerate().filter(|x| sert[x.0 + 1]) {
            self.accepte(c).map_err(|r| (r, Some(*c)))?;
        }
        if self.bloc == SANS_BLOC {
            // Des pierres ramassees, de la terre, du sable : cela s'empile. Du bois se fend en gros quartiers ; le reste tient dans la main.
            let tas = |c: &Corps| matches!(c.m().mot, "argile" | "terre" | "sable" | "neige" | "paille" | "charbon" | "charbon_bois" | "feuillage" | "sel" | "corde" | "laine") || c.m().pierre() && (matches!(c.sorte(), crate::craft::ANY_STONE) || c.forme == Forme::Coulisse || c.sorte() == crate::blocks::COBBLE as crate::items::Id);
            let gros = |c: &Corps| o.pas >= GROS || o.pas >= PIERRES && tas(c);
            if pese(o, &|c| !gros(c)) > DANS_LA_MAIN {
                return Err((Refus::SansOutil, o.corps.iter().copied().find(|c| !gros(c))));
            }
        }
        if matches!(self.bloc, crate::blocks::CRAFT | crate::blocks::LOOM | crate::blocks::ISHIKIRI) {
            let massif = |c: &Corps| c.forme == Forme::Massif && c.m().nature == Nature::Metal;
            let la = |f: &dyn Fn(&Corps) -> bool| o.corps.iter().copied().find(|c| f(c));
            if au_feu(o) {
                return Err((Refus::AuFeu, la(&se_forge)));
            }
            if pese(o, &massif) > A_FROID.1 {
                return Err((Refus::AuFeu, la(&massif)));
            }
        }
        // Ce qu'une enclume porte.
        if self.bloc == crate::blocks::KAJIBA && pese(o, &|c| c.m().nature == Nature::Metal) > 200.0 {
            return Err((Refus::TropGrand, None));
        }
        if matches!(self.bloc, ap::ATELIER | crate::blocks::CRAFT | crate::blocks::KAJIBA) && (0..3).any(|k| (b[k] - a[k] + 1) as u64 * o.pas as u64 > A_LA_MAIN) {
            // A la forge, une barre de quatre metres se bat bout par bout ; un pneu, non.
            if let Some(c) = trop_long(o, A_LA_MAIN).filter(|c| self.bloc != crate::blocks::KAJIBA || c.m().mot == "caoutchouc") {
                return Err((Refus::ALaMain, Some(c)));
            }
        }
        Ok(())
    }
    /// Combien de cubes de cote un terrain peut avoir ici, avec ce pas.
    pub fn cote_max(&self, pas: u32) -> usize {
        ((self.grand / pas as u64) as usize).clamp(1, crate::science::ouvrage::COTE_MAX)
    }
    /// Ce que prend la fabrication de cet ouvrage (J).
    pub fn energie(&self, o: &Ouvrage) -> f64 {
        self.energie_de(o, 1)
    }
    /// Celle de `n` exemplaires : la machine ne se prepare qu'une fois.
    pub fn energie_de(&self, o: &Ouvrage, n: u32) -> f64 {
        self.prepare + self.par_kilo * masse(o) * n as f64
    }
    /// Sous 240 volts, ce qu'elle oppose au courant quand elle travaille (ohms).
    pub fn ohms(&self) -> f64 {
        VOLTS * VOLTS / self.watts.max(1.0)
    }
}
pub const VOLTS: f64 = 240.0;

/// Les machines, de la plus simple a la plus lourde.
pub const DU_PLUS_SIMPLE: [usize; 15] = [MAINS, 14, 13, 11, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
/// La machine la plus simple qui sait faire cet ouvrage.
pub fn pour(o: &Ouvrage) -> Option<usize> {
    let sait = |k: &usize| MACHINES[*k].sait(o).is_ok();
    // Du silicium a graver : d'abord les machines a graver.
    let grave = o.compte().keys().any(|c| matches!(o.corps[c.1 as usize - 1].forme, Forme::Grave | Forme::Film));
    let mut l = DU_PLUS_SIMPLE.to_vec();
    l.sort_by_key(|k| grave && !MACHINES[*k].grave());
    l.into_iter().find(sait)
}

/// Une puce qu'un ouvrage attend toute faite : ce qui y est grave, le trait (nm), si elle est sur du verre, combien il en faut.
#[derive(Clone, Debug, PartialEq)]
pub struct Composant {
    pub gravure: crate::science::plan::Gravure,
    pub trait_: u16,
    pub verre: bool,
    pub n: u32,
}
impl Composant {
    /// Comment on l'appelle : le nom que dit son circuit, et son trait.
    pub fn nom(&self) -> String {
        let nom = self.gravure.circuit.lines().find_map(|l| l.trim().strip_prefix("puce ")).unwrap_or("?").trim().to_string();
        crate::usa::dits::dit("puce « {} » de {}", &[&nom, &crate::science::grandeur(self.trait_ as f64 * 1e-9, "m")])
    }
}
/// Les puces de cet ouvrage.
pub fn puces(o: &Ouvrage) -> Vec<Composant> {
    let mut l: Vec<Composant> = Vec::new();
    for (m, g) in &o.gravures {
        let p = o.module(*m);
        let Some(c) = p.corps.iter().find(|c| c.forme == Forme::Grave) else { continue };
        let x = Composant { gravure: g.clone(), trait_: c.mesure, verre: matches!(c.m().mot, "verre" | "silice"), n: 1 };
        match l.iter_mut().find(|y| y.gravure == x.gravure && y.trait_ == x.trait_ && y.verre == x.verre) {
            Some(y) => y.n += 1,
            None => l.push(x),
        }
    }
    l
}
impl Machine {
    /// Celles qu'il faut avoir gravees d'abord : une machine qui grave les fait elle-meme.
    pub fn composants(&self, o: &Ouvrage) -> Vec<Composant> {
        if self.grave() { Vec::new() } else { puces(o) }
    }
}
/// Prend dans le sac les puces qu'il faut a `n` exemplaires ; ce qui manque, sinon.
pub fn prendre_puces(inv: &mut [Option<crate::items::Stack>], voulues: &[Composant], n: u32) -> Result<(), Vec<Composant>> {
    let mut neuf = inv.to_vec();
    let mut manque = Vec::new();
    for v in voulues {
        let mut reste = v.n * n;
        for s in &mut neuf {
            let Some(st) = s.filter(|s| reste > 0 && s.id == ap::OUVRAGE) else { continue };
            // Une puce nue, sortie d'une machine a graver.
            let Some(o) = connu(st.art).filter(|o| machine_grave(o)) else { continue };
            let par = puces(&o).iter().filter(|x| x.gravure == v.gravure && x.trait_ == v.trait_ && x.verre == v.verre).map(|x| x.n).sum::<u32>();
            if par == 0 {
                continue;
            }
            let pris = reste.div_ceil(par).min(st.n as u32);
            reste = reste.saturating_sub(pris * par);
            *s = (st.n as u32 > pris).then(|| crate::items::Stack { n: st.n - pris as u8, ..st });
        }
        if reste > 0 {
            manque.push(Composant { n: reste, ..v.clone() });
        }
    }
    if manque.is_empty() {
        inv.copy_from_slice(&neuf);
        Ok(())
    } else {
        Err(manque)
    }
}
/// Celle qui convient a cette finesse et cette grandeur (nm), sans rien savoir du reste.
pub fn pour_taille(pas: u32, grand: u64) -> Option<usize> {
    DU_PLUS_SIMPLE.into_iter().find(|k| *k != MAINS && MACHINES[*k].fin <= pas && grand <= MACHINES[*k].grand)
}

/// Le poids d'un ouvrage (kg).
pub fn masse(o: &Ouvrage) -> f64 {
    o.compte().iter().map(|((_, c), n)| *n as f64 * sortes::kilos_du_cube(o.pas, &o.corps[*c as usize - 1])).sum()
}
/// Ses vraies dimensions (m) : de ce qui est bati.
pub fn taille(o: &Ouvrage) -> [f64; 3] {
    let _e = Echelle::de(o.pas);
    o.bornes().map_or([0.0; 3], |(a, b)| std::array::from_fn(|k| (b[k] - a[k] + 1) as f64 * o.pas as f64 * 1e-9))
}
/// Le cote d'un cube (m).
pub fn cote(o: &Ouvrage) -> f64 {
    let _e = Echelle::de(o.pas);
    if o.pas > crate::science::plan::PAS { o.pas as f64 * 1e-9 } else { cube() }
}

/// Ce que coutent `n` exemplaires : chaque sorte de matiere et ses kilos. Une puce si legere qu'elle ne se pese pas coute sa plaquette.
pub fn cout(o: &Ouvrage, n: u32) -> Vec<(Sorte, f64)> {
    let grave = machine_grave(o);
    let plaquette = if grave { PLAQUETTE_KG } else { 0.0 };
    let mut kg: std::collections::BTreeMap<Sorte, f64> = Default::default();
    for ((_, k), combien) in o.compte() {
        let c = &o.corps[k as usize - 1];
        // Assemble ailleurs, il recoit ses puces toutes faites : leur silicium est deja paye. Une lame d'air ne coute rien.
        if (grave || c.forme != Forme::Grave) && c.m().mot != "lame_d_air" {
            *kg.entry(Sorte::from(c)).or_default() += combien as f64 * sortes::kilos_du_cube(o.pas, c);
        }
    }
    let l: Vec<(Sorte, f64)> = kg.into_iter().map(|(s, kg)| (s, kg * n as f64 + if s.mot().starts_with("silicium") { plaquette } else { 0.0 })).collect();
    let gros: Vec<(Sorte, f64)> = l.iter().copied().filter(|x| x.1 > if x.0.n == 0 { crate::lots::GRAIN } else { 1e-5 }).collect();
    if !gros.is_empty() {
        return gros;
    }
    l.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| (x.0, 1.01 * crate::lots::GRAIN)).into_iter().collect()
}
/// Une plaquette de cent millimetres, epaisse d'un demi : neuf grammes de silicium. Une seule suffit a toute une serie.
const PLAQUETTE_KG: f64 = 0.009;
fn machine_grave(o: &Ouvrage) -> bool {
    pour(o).is_some_and(|k| MACHINES[k].grave())
}

/// Ce que le sac permet encore de poser d'un schema que l'on monte : les kilos de chaque matiere, une fois compte ce qui est deja en
/// place, et les puces qu'il faut avoir gravees avant de les souder.
#[derive(Clone, Debug, Default)]
pub struct Reserve {
    kg: std::collections::BTreeMap<Sorte, f64>,
    /// Le poids d'un cube de chaque corps.
    cubes: std::collections::HashMap<Corps, f64>,
    pub puces: Vec<Composant>,
    grave: bool,
}
impl Reserve {
    pub fn du_sac(sac: &[Option<crate::items::Stack>], pose: &Ouvrage, schema: &Ouvrage) -> Reserve {
        let grave = machine_grave(schema);
        let faut = cout(schema, 1);
        let mut total: std::collections::BTreeMap<Sorte, f64> = Default::default();
        for ((_, k), n) in schema.compte() {
            let c = &schema.corps[k as usize - 1];
            *total.entry(Sorte::from(c)).or_default() += n as f64 * sortes::kilos_du_cube(schema.pas, c);
        }
        let mut reste = sac.to_vec();
        let mut kg = std::collections::BTreeMap::new();
        // Une puce soudee est deja payee : seul ce qui n'en est pas se compte ici.
        let mut deja: std::collections::BTreeMap<Sorte, f64> = Default::default();
        for ((_, k), n) in pose.compte() {
            let c = pose.corps[k as usize - 1];
            if grave || c.forme != Forme::Grave {
                *deja.entry(Sorte::from(&c)).or_default() += n as f64 * sortes::kilos_du_cube(pose.pas, &c);
            }
        }
        for (m, f) in &faut {
            // La plaquette ou la puce se grave compte des le premier cube.
            let en_plus = (f - total.get(m).copied().unwrap_or(0.0)).max(0.0);
            let pris = deja.get(m).copied().unwrap_or(0.0) + en_plus;
            let avant = sortes::dans_le_sac(&reste, *m);
            let grain = m.grain(*f);
            let x = match sortes::payer(&mut reste, vec![(*m, pris)]) {
                Err(_) => 0.0,
                // Le serveur ne reclame pas le dernier grain : le montage non plus, si l'on a deja de cette matiere.
                Ok(_) if avant <= 0.0 => 0.0,
                Ok(chutes) => {
                    let chutes: Vec<_> = chutes.into_iter().map(Some).collect();
                    sortes::dans_le_sac(&reste, *m) + sortes::dans_le_sac(&chutes, *m) + grain - (pris - avant).max(0.0)
                }
            };
            kg.insert(*m, x);
        }
        let voulues = if grave { Vec::new() } else { puces(schema) };
        let puces = prendre_puces(&mut sac.to_vec(), &voulues, 1).err().unwrap_or_default();
        Reserve { kg, cubes: schema.corps.iter().map(|c| (*c, sortes::kilos_du_cube(schema.pas, c))).collect(), puces, grave }
    }
    /// Combien de cubes de ce corps on peut encore poser ; None : autant qu'on veut, sa matiere ne se compte pas.
    pub fn assez(&self, c: &Corps) -> Option<u32> {
        if c.forme == Forme::Grave && !self.grave {
            return (!self.puces.is_empty()).then_some(0);
        }
        let un = self.cubes.get(c).copied().unwrap_or(0.0);
        self.kg.get(&Sorte::from(c)).filter(|_| un > 0.0).map(|r| (r / un + 1e-6).min(1e9) as u32)
    }
    pub fn poser(&mut self, c: &Corps) {
        let un = self.cubes.get(c).copied().unwrap_or(0.0);
        if let Some(r) = self.kg.get_mut(&Sorte::from(c)).filter(|_| self.grave || c.forme != Forme::Grave) {
            *r -= un;
        }
    }
    pub fn kilos(&self, s: Sorte) -> Option<f64> {
        self.kg.get(&s).copied()
    }
}

/// Les ouvrages que ce jeu connait, par leur cle : un objet n'en porte que la cle.
static CONNUS: RwLock<Option<HashMap<u64, Arc<Ouvrage>>>> = RwLock::new(None);
/// La cle d'un ouvrage : celle du noyau, sans le bit de l'eau, ni ceux de l'orientation.
pub fn cle(o: &Ouvrage) -> u64 {
    (o.cle() & !31 & !crate::mizu::WET).max(32)
}
pub fn apprendre(o: Ouvrage) -> u64 {
    let k = cle(&o);
    CONNUS.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).entry(k).or_insert_with(|| Arc::new(o));
    k
}
pub fn connu(cle: u64) -> Option<Arc<Ouvrage>> {
    CONNUS.read().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&(cle & !31)).cloned()
}
/// L'objet que l'on tient : `n` exemplaires de cet ouvrage.
pub fn objet(cle: u64, n: u8) -> crate::items::Stack {
    crate::items::Stack { art: cle, ..crate::items::Stack::new(ap::OUVRAGE, n) }
}

// ---- Ce qui se dit entre le jeu et le serveur ----

/// Ce qu'une machine est en train de faire, pour qui l'a ouverte.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EtatMachine {
    pub pos: [i32; 3],
    /// Son rang dans `MACHINES`.
    pub quoi: u8,
    /// Les chassis qui la touchent.
    pub chassis: u16,
    /// Les watts qu'elle recoit.
    pub watts: f32,
    /// Le feu le plus chaud a portee de pince (degres Celsius) : la forge en a besoin.
    pub feu: f32,
    /// Combien de fois plus vite que le joueur va son horloge : celle du soleil.
    pub vite: f32,
    /// Ce qu'elle fabrique : son nom, ce qui est fait et ce qu'il faut (J), combien il en reste.
    pub travail: Option<(String, f64, f64, u8)>,
}

/// Ce que l'on demande a une machine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ordre {
    /// Fabriquer tant d'exemplaires de cet ouvrage (`Ouvrage::ecrire`).
    Fabriquer { ouvrage: Vec<u8>, n: u8 },
    /// Arreter ce qu'elle fait : la matiere revient.
    Arreter,
    /// On la quitte : elle n'a plus a se dire.
    Quitter,
    /// Se mettre au travail ici, a mains nues s'il n'y a pas de machine.
    Ouvrir,
    /// Finir une chose deja faite (`finitions`) : les cases du sac qu'elle prend, l'objet qu'elle donne.
    Finir { prend: Vec<(u8, u8)>, sort: crate::items::Id },
}

/// Les categories de la bibliotheque.
pub const CATEGORIES: [&str; 9] = ["Mécanique", "Électricité", "Électronique", "Informatique", "Fluides et chaleur", "Véhicules", "Outils", "Architecture", "Autre"];
/// Ce que l'auteur dit de son schema.
pub const GENRES: [&str; 3] = ["Terminé", "Besoin d'aide", "Ébauche"];
/// Ce que l'on dit d'un schema.
pub const PROPOS: [&str; 3] = ["Commentaire", "Question", "Conseil"];
pub const DESCRIPTION_MAX: usize = 1200;
pub const PROPOS_MAX: usize = 500;
/// Les schemas du jeu ont les premiers numeros : ils sont dans le jeu lui-meme (`departs`), le service n'en garde que ce qu'on en dit.
pub const A_NOUS: u32 = 1000;
/// Les rayons de la bibliotheque mondiale, avant les categories : tout, « a l'aide », les siens, ceux que l'on aime.
pub const RAYONS: usize = 4;
/// Le rayon des moderateurs : ce que les joueurs ont signale.
pub const RAYON_SIGNALES: usize = RAYONS + CATEGORIES.len();

/// Un schema publie, sans ses cubes. Il voyage en JSON entre le jeu et le service : un champ de plus ne casse pas les anciens jeux.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fiche {
    pub id: u32,
    /// Monte d'un a chaque nouvelle version : ce que l'on en a garde est alors a relire.
    pub version: u32,
    pub nom: String,
    pub auteur: String,
    /// Quand : secondes depuis 1970.
    pub quand: u64,
    pub genre: u8,
    pub categorie: u8,
    pub description: String,
    pub machine: u8,
    pub pas: u32,
    /// Ses dimensions (nm), ses cubes, son poids (kg), ses etapes.
    pub taille: [u64; 3],
    pub cubes: u32,
    pub kilos: f64,
    pub etapes: u8,
    /// Le schema dont il est une version amelioree.
    pub de: Option<u32>,
    pub aiment: u32,
    pub propos: u32,
    pub montages: u32,
    /// Quand quelqu'un d'autre que l'auteur y a ecrit pour la derniere fois.
    pub dernier: u64,
    /// Celui qui lit : est-il de lui, l'aime-t-il ?
    pub mien: bool,
    pub jaime: bool,
    /// Assez de joueurs l'ont signale : il attend qu'on le relise, et ne se montre plus qu'a son auteur.
    pub cache: bool,
    /// Combien l'ont signale, et pourquoi (pour les moderateurs seulement).
    pub signalements: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Propos {
    pub n: u32,
    pub auteur: String,
    pub quand: u64,
    pub genre: u8,
    pub texte: String,
    pub mien: bool,
}
/// Une page de la bibliotheque.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub fiches: Vec<Fiche>,
    pub total: usize,
    /// Combien il y en a dans chaque rayon, puis dans chaque categorie, puis de signales.
    pub comptes: Vec<usize>,
    pub moderateur: bool,
}
/// Ce que l'on dit d'un schema, et ses autres versions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Detail {
    pub fiche: Fiche,
    pub propos: Vec<Propos>,
    pub versions: Vec<Fiche>,
}
/// Ce que l'on demande a la bibliotheque mondiale.
#[derive(Clone, Debug, PartialEq)]
pub enum Demande {
    Publier { ouvrage: Vec<u8>, genre: u8, categorie: u8, description: String, de: Option<u32> },
    Dire { id: u32, genre: u8, texte: String },
    /// Oter ce que l'on a dit (ou, chez soi, ce qu'un autre a dit).
    Taire { id: u32, n: u32 },
    Aimer { id: u32, aime: bool },
    /// Changer ce que l'on dit de son propre schema.
    Marquer { id: u32, genre: u8 },
    Retirer { id: u32 },
    /// On a fini de le monter.
    Monter { id: u32 },
    /// Ce schema, ou ce propos, n'a rien a faire la.
    Signaler { id: u32, n: Option<u32>, raison: String },
    /// Un moderateur l'a relu : il n'y a rien a redire.
    Blanchir { id: u32 },
}

/// La fiche d'un ouvrage que l'on publie.
pub fn fiche(o: &Ouvrage) -> Fiche {
    let (a, b) = o.bornes().unwrap_or(([0; 3], [0; 3]));
    Fiche {
        nom: o.nom.clone(),
        machine: pour(o).unwrap_or(0) as u8,
        pas: o.pas,
        taille: std::array::from_fn(|k| (b[k] - a[k] + 1) as u64 * o.pas as u64),
        cubes: o.pleins() as u32,
        kilos: masse(o),
        etapes: o.etapes.len() as u8,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::science::matieres::rang as m;

    /// On monte avec ce qu'on a : ce qui est pose se deduit du sac, et ce que le montage admet est ce que le serveur fera payer.
    #[test]
    fn on_monte_avec_ses_materiaux() {
        use crate::items::Stack;
        let l = crate::departs::departs();
        let o = |nom: &str| l.iter().find(|d| d.ouvrage.nom == nom).unwrap().ouvrage.clone();
        for nom in ["Pile de Volta", "Micro à charbon", "Charrette de poupée", "Puce Clignotant", "Roue d'horloge à trente dents"] {
            let s = o(nom);
            let vide = Ouvrage { cases: vec![0; s.cases.len()], ..s.clone() };
            // Rien dans le sac : aucun cube dont la matiere se compte.
            let r = Reserve::du_sac(&[None], &vide, &s);
            assert!(s.corps.iter().any(|c| r.assez(c) == Some(0)), "{nom}");
            // Juste ce qu'il faut : tout se pose, puis il ne reste rien et le serveur est paye.
            let mut sac: Vec<Option<Stack>> = Vec::new();
            for (k, kg) in cout(&s, 1) {
                match crate::science::alliage(k.m) {
                    Some(c) => sac.push(crate::lots::objet(crate::lots::apprendre(c), kg * 1.0001)),
                    None => {
                        let (id, un) = crate::science::tenant_lieu(k.mot())
                            .or_else(|| [crate::blocks::GLASS as crate::items::Id, crate::items::CHARCOAL, crate::apport::GRAPHITE].iter().find_map(|id| Some((*id, crate::science::vaut(k.m, &Stack::new(*id, 1))?))))
                            .unwrap_or_else(|| panic!("{nom} : {} ne se trouve pas", k.mot()));
                        sac.extend((0..(kg / un).ceil() as u32).map(|_| Some(Stack::new(id, 1))));
                    }
                }
            }
            let r = Reserve::du_sac(&sac, &vide, &s);
            for ((_, k), n) in s.compte() {
                let c = s.corps[k as usize - 1];
                assert!(r.assez(&c).is_none_or(|x| x >= n), "{nom} : {c:?} {:?} {n}", r.assez(&c));
            }
            let fini = Reserve::du_sac(&sac, &s, &s);
            let reste = |m: u8| fini.kilos(Sorte { m, n: 0 }).unwrap_or(0.0) < 2.5 * crate::lots::GRAIN + masse(&s) * 1e-3;
            assert!(s.corps.iter().filter(|c| crate::science::alliage(c.matiere).is_some()).all(|c| reste(c.matiere)), "{nom} {fini:?}");
            assert!(sortes::payer(&mut sac, cout(&s, 1)).is_ok(), "{nom}");
        }
        // Une puce ne se pose pas sur sa carte avant d'etre gravee.
        let s = o("Carte Clignotant");
        let vide = Ouvrage { cases: vec![0; s.cases.len()], ..s.clone() };
        let grave = *s.corps.iter().find(|c| c.forme == Forme::Grave).unwrap();
        assert_eq!(Reserve::du_sac(&[None], &vide, &s).assez(&grave), Some(0));
        let puce = objet(apprendre(o("Puce Clignotant")), 1);
        assert_eq!(Reserve::du_sac(&[Some(puce)], &vide, &s).assez(&grave), None);
    }

    /// Quelle machine fait chacun des modeles du jeu.
    #[test]
    fn chaque_modele_a_sa_machine() {
        let mut sans = Vec::new();
        for p in crate::science::exemples::tous() {
            let o = Ouvrage::de_plan(&p);
            match pour(&o) {
                Some(k) => println!("{} : {}", p.nom, MACHINES[k].nom),
                None => sans.push(format!("{} : {:?}", p.nom, MACHINES[0].sait(&o).unwrap_err())),
            }
        }
        assert!(sans.is_empty(), "{}", sans.join("\n"));
    }

    #[test]
    fn a_chacune_son_ouvrage() {
        let un = |mot: &str, pas: u32, dims: [usize; 3]| {
            let mut o = Ouvrage::neuf("x", pas, dims);
            o.remplir(Corps::massif(m(mot).unwrap()), 0, |_| true);
            o
        };
        let nom = |o: &Ouvrage| pour(o).map(|k| MACHINES[k].nom);
        assert_eq!(nom(&un("acier", 62_500_000, [16; 3])), Some("Atelier de montage"));
        assert_eq!(nom(&un("laiton", 500_000, [20, 20, 4])), Some("Tour d'horloger"));
        // Un barreau de deux millimetres pres : au marteau. Un millieme de quoi que ce soit d'autre que du metal : a la fraise.
        assert_eq!(nom(&un("acier", 2 * MM, [100, 20, 20])), Some("Forge"));
        // Un pneu de quatre metres ne se fait ni a l'etabli, ni a la fonderie.
        assert_eq!(nom(&un("caoutchouc", 62_500_000, [64, 64, 24])), Some("Presse à pneus géants"));
        assert_eq!(nom(&un("fonte", 62_500_000, [96, 40, 40])), Some("Fonderie"));
        assert_eq!(nom(&un("acier", 1_000_000_000, [128, 20, 20])), Some("Chantier naval"));
        // Le silicium : la plus simple des trois qui sait ce trait.
        let puce = |trait_: u16| {
            let mut o = Ouvrage::neuf("puce", MM, [16, 2, 16]);
            o.remplir(Corps { matiere: m("silicium_p_leger").unwrap(), forme: Forme::Grave, mesure: trait_, axe: 0, taille: (0, 0) }, 0, |_| true);
            o
        };
        assert_eq!([3000, 100, 40, 13].map(|t| nom(&puce(t))), ["Aligneur de masques", "Scanner à immersion", "Scanner à immersion", "Scanner EUV"].map(Some));
        // Un trait que personne ne sait graver : l'etabli ne ferait qu'y souder une puce qui n'existe pas.
        assert_eq!(MACHINES[6].sait(&puce(12)).unwrap_err().0, Refus::Trait);
        assert_eq!(nom(&un("silicium_n", 13, [16; 3])), Some("Scanner EUV"));
        assert_eq!(MACHINES[0].sait(&puce(3000)).unwrap_err().0, Refus::TropFin);
        // Chaque machine commence par un cube qu'elle sait faire, et que l'on sait choisir.
        for x in &MACHINES {
            assert!(x.fin <= x.defaut && x.cote_max(x.defaut) >= 16, "{}", x.nom);
            let cotes = crate::science::ouvrage::cotes();
            assert!(cotes.contains(&x.fin) && cotes.contains(&x.defaut), "{}", x.nom);
            assert!(x.fin as u64 <= x.grand / 16);
        }
        // Une couche EUV prend six kilowattheures a une machine d'un megawatt : vingt-deux secondes.
        let e = &MACHINES[6];
        assert!((e.prepare / e.watts - 22.0).abs() < 1.0);
    }
}

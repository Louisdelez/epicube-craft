//! Les mondes d'une partie : le Japon, son Yomi, son Takamagahara, et autant d'autres pays qu'on veut. Un « pays » du
//! code (`gen::Pays`) est une contree d'un monde (un biome) ; un monde entier s'appelle ici une `Terre`.
//!
//! Le reste du jeu ne demande pas « est-ce le monde 0 ? » mais « y fait-il jour ? », « l'eau y bout-elle ? » : un
//! monde de plus repond a ces questions dans sa fiche. Les numeros ne s'ecrivent qu'ici (voir le test
//! `aucun_numero_de_monde_ailleurs`) ; ce qui n'appartient qu'au Japon (ses villages, ses yokai) compare a `JAPON`.
use serde::{Deserialize, Serialize};

/// Le numero d'un monde.
pub type Terre = u32;

/// Le Japon : le premier monde, celui des anciennes parties.
pub const JAPON: Terre = 0;
/// Yomi, le monde souterrain de roche ardente et de lave.
pub const YOMI: Terre = 1;
/// Takamagahara, les iles flottantes dans le vide, repaire du Ryujin.
pub const TAKAMA: Terre = 2;
/// Reserve a la fusee (l'espace).
pub const ASTRAL: Terre = 3;
/// Les USA : le premier pays d'apres le Japon.
pub const USA: Terre = 4;
/// Les mondes que numerote la partie elle-meme (mods, paquets) : a partir d'ici.
pub const LIBRES: Terre = crate::registre::LIBRE;

/// Ce qu'est un monde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fiche {
    /// Un ciel ou le jour et la nuit se suivent.
    pub jour: bool,
    /// La pluie, la neige et l'orage y tombent.
    pub meteo: bool,
    /// On y dort, et on y renait.
    pub lits: bool,
    /// L'eau s'y evapore, la lave y court (ultraWarm).
    pub chaud: bool,
    /// Un plafond de roche le ferme (hasCeiling) : les cartes s'y brouillent.
    pub plafond: bool,
    /// Des iles dans le vide : ni sol ni mer.
    pub vide: bool,
    /// Combien de blocs du Japon vaut un bloc d'ici (coordinate_scale).
    pub echelle: i32,
}

/// Un pays a la surface de la Terre.
pub const SURFACE: Fiche = Fiche { jour: true, meteo: true, lits: true, chaud: false, plafond: false, vide: false, echelle: 1 };
const SOUTERRAIN: Fiche = Fiche { jour: false, meteo: false, lits: false, chaud: true, plafond: true, vide: false, echelle: 8 };
const CELESTE: Fiche = Fiche { jour: false, meteo: false, lits: false, chaud: false, plafond: false, vide: true, echelle: 1 };

/// Le sol d'un pays qui n'est pas le Japon : son generateur, et ce que le reste du jeu demande a une colonne.
#[derive(Clone, Copy)]
pub struct Sol {
    pub chunk: fn(crate::gen::Seed, i32, i32) -> crate::chunk::Chunk,
    /// La hauteur du sol et la contree d'une colonne.
    pub colonne: fn(crate::gen::Seed, i32, i32) -> (i32, crate::pays::Pays),
    /// Le dessus de la colonne (x, z) au sol `h` dans cette contree (en pente raide ou non), son remplissage et son
    /// epaisseur.
    pub dessus: fn(crate::gen::Seed, i32, i32, i32, crate::pays::Pays, bool) -> (crate::blocks::B, crate::blocks::B, i32),
    /// Les arbres d'une contree : essais pour dix mille colonnes, et leurs formes (forme, poids) ; pour le lointain.
    pub arbres: fn(crate::pays::Pays) -> (u32, &'static [(crate::trees::Forme, u32)]),
    /// Qui habite ses villages.
    pub habitant: crate::mobs::Espece,
    /// Le village le plus proche de (x, z), a `r` blocs au plus.
    pub village: fn(crate::gen::Seed, i32, i32, i32) -> Option<[i32; 3]>,
    /// Les boites des batiments qui touchent un rectangle (x0, z0, x1, z1).
    pub boites: fn(crate::gen::Seed, [i32; 4]) -> Vec<([i32; 3], [i32; 3])>,
    /// Les betes que portent les villages d'un chunk.
    pub betes: fn(crate::gen::Seed, i32, i32) -> Vec<([f64; 3], crate::mobs::Espece)>,
}

/// La fiche d'un pays (le Japon, les USA...). Ajouter un pays, c'est ajouter une ligne a `NATIONS` et son contenu.
pub struct Nation {
    pub terre: Terre,
    /// Le mot des fichiers et des commandes.
    pub mot: &'static str,
    /// Son nom seul (« Japon »), et dans une phrase (« le Japon »).
    pub nom: &'static str,
    pub avec_article: &'static str,
    /// Le sceau qui ouvre un portail vers lui, et le voile de ce portail (voir `portail`).
    pub sceau: crate::items::Id,
    pub voile: crate::blocks::B,
    /// Ses couleurs : le fond du voile, ses remous, ses eclats.
    pub couleurs: [u32; 3],
    /// Son avance sur l'heure du Japon, en jours.
    pub decalage: f64,
    /// On peut y vivre : il entre dans le tirage du pays de naissance. Un pays en chantier n'y est pas.
    pub pret: bool,
    /// Son relief ; None : celui du Japon (`gen`).
    pub sol: Option<Sol>,
    /// Ses contrees (celles du Japon sont `pays::ALL`).
    pub contrees: &'static [crate::pays::Contree],
}

/// Les pays du jeu.
pub static NATIONS: &[Nation] = &[
    Nation {
        terre: JAPON,
        mot: "japon",
        nom: "Japon",
        avec_article: "le Japon",
        sceau: crate::portail::SCEAU_JAPON,
        voile: crate::portail::VOILE_JAPON,
        couleurs: [0xB8202A, 0xE8505A, 0xFFF4EC],
        decalage: 0.0,
        pret: true,
        sol: None,
        contrees: &[],
    },
    Nation {
        terre: USA,
        mot: "usa",
        nom: "USA",
        avec_article: "les USA",
        sceau: crate::portail::SCEAU_USA,
        voile: crate::portail::VOILE_USA,
        couleurs: [0x22408E, 0x4A78D0, 0xF4F6FF],
        decalage: 0.5,
        pret: true,
        sol: Some(Sol { chunk: crate::usa::chunk, colonne: crate::usa::colonne, dessus: crate::usa::dessus, arbres: |p| crate::usa::contrees::terrain(p).arbres, habitant: crate::usa::betes::HABITANT, village: crate::usa::villages::chercher, boites: crate::usa::villages::boites, betes: crate::usa::villages::habitants }),
        contrees: crate::usa::contrees::CONTREES,
    },
];

/// La fiche de ce pays ; None pour un monde qui n'en est pas un (Yomi, Takamagahara, le monde d'un mod).
pub fn nation(d: Terre) -> Option<&'static Nation> {
    NATIONS.iter().find(|n| n.terre == d)
}

/// Le relief propre a ce monde, s'il n'est pas celui du Japon.
#[inline]
pub fn sol(d: Terre) -> Option<&'static Sol> {
    if d == JAPON { None } else { nation(d)?.sol.as_ref() }
}

/// Le pays dont ce monde a le ciel : son heure et sa meteo. Chaque pays a les siennes ; Yomi, Takamagahara et les
/// mondes des mods suivent le Japon.
pub fn ciel(d: Terre) -> Terre {
    nation(d).map_or(JAPON, |n| n.terre)
}

/// L'avance de ce monde sur l'heure du Japon, en jours.
pub fn decalage(d: Terre) -> f64 {
    nation(d).map_or(0.0, |n| n.decalage)
}

/// Le pays ou commence une partie neuve dont personne n'a choisi le depart : l'un de `pays`, tous a chances egales ; la
/// meme graine donne toujours le meme.
pub fn tirer(graine: i64, pays: &[Terre]) -> Terre {
    let g = graine as u64;
    // Multiplier plutot que prendre le reste : toutes les chances se valent.
    let h = crate::util::hash(g as i32, (g >> 32) as i32, 0x9a7, 0x4e17) as u64;
    pays.get((h * pays.len() as u64 >> 32) as usize).copied().unwrap_or(JAPON)
}

/// Le fichier de la partie ou s'ecrit le mot de son pays de depart.
pub const PAYS_DEPART: &str = "pays_depart";

/// Le pays de depart que demande ce mot (« japon », « usa ») ; None : au hasard.
pub fn depart(mot: &str) -> Option<Terre> {
    let mot = mot.trim().to_lowercase();
    NATIONS.iter().find(|n| n.mot == mot).map(|n| n.terre)
}

/// Le pays ou nait une partie de graine `graine` quand le joueur a demande `choix`.
pub fn naissance(graine: i64, choix: Option<Terre>) -> Terre {
    let prets: Vec<Terre> = NATIONS.iter().filter(|n| n.pret).map(|n| n.terre).collect();
    choix.filter(|d| nation(*d).is_some()).unwrap_or_else(|| tirer(graine, &prets))
}

/// Un monde ajoute par un pays ou un mod.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TerreDef {
    pub id: Terre,
    /// Nom complet : « usa », « mod:monde ».
    pub key: String,
    pub name: String,
    pub jour: bool,
    pub meteo: bool,
    pub lits: bool,
    pub chaud: bool,
    pub plafond: bool,
    pub echelle: i32,
    /// Ses couches de bas en haut (bloc, epaisseur), pour un monde plat ; vide : le relief du Japon, sur une autre
    /// graine et sans ses lieux.
    pub couches: Vec<(crate::blocks::B, u16)>,
}

impl Default for TerreDef {
    fn default() -> TerreDef {
        TerreDef { id: 0, key: String::new(), name: String::new(), jour: true, meteo: true, lits: true, chaud: false, plafond: false, echelle: 1, couches: Vec::new() }
    }
}

impl TerreDef {
    pub fn fiche(&self) -> Fiche {
        Fiche { jour: self.jour, meteo: self.meteo, lits: self.lits, chaud: self.chaud, plafond: self.plafond, vide: false, echelle: self.echelle.max(1) }
    }
}

/// La fiche d'un monde. Un monde inconnu (celui d'un mod retire) se lit comme une surface.
#[inline]
pub fn fiche(d: Terre) -> Fiche {
    match d {
        JAPON => SURFACE,
        YOMI => SOUTERRAIN,
        TAKAMA => CELESTE,
        _ if nation(d).is_some() => SURFACE,
        _ => crate::mods::with_terre(d, TerreDef::fiche).unwrap_or(SURFACE),
    }
}

/// Le jour et la nuit s'y suivent-ils ?
#[inline]
pub fn jour(d: Terre) -> bool {
    d == JAPON || fiche(d).jour
}

/// Y pleut-il ?
#[inline]
pub fn meteo(d: Terre) -> bool {
    d == JAPON || fiche(d).meteo
}

/// Peut-on y dormir et y renaitre ?
#[inline]
pub fn lits(d: Terre) -> bool {
    d == JAPON || fiche(d).lits
}

/// L'eau s'y evapore-t-elle ?
#[inline]
pub fn chaud(d: Terre) -> bool {
    d == YOMI || (d != JAPON && fiche(d).chaud)
}

/// Un plafond de roche le ferme-t-il ?
#[inline]
pub fn plafond(d: Terre) -> bool {
    d == YOMI || (d != JAPON && fiche(d).plafond)
}

/// Des iles dans le vide ?
#[inline]
pub fn vide(d: Terre) -> bool {
    d == TAKAMA
}

/// Combien de blocs du Japon vaut un bloc d'ici.
pub fn echelle(d: Terre) -> i32 {
    fiche(d).echelle
}

/// Ce monde existe-t-il dans la partie ?
pub fn existe(d: Terre) -> bool {
    d <= TAKAMA || nation(d).is_some() || crate::mods::with_terre(d, |_| ()).is_some()
}

/// Les mondes de la partie : ceux du Japon, les autres pays, puis ceux des mods.
pub fn toutes() -> Vec<Terre> {
    [JAPON, YOMI, TAKAMA].into_iter().chain(NATIONS.iter().map(|n| n.terre).filter(|d| *d > TAKAMA)).chain(crate::mods::content().terres.iter().map(|t| t.id)).collect()
}

/// Le nom affiche d'un monde : « Japon », « USA », « Yomi ».
pub fn nom(d: Terre) -> String {
    match d {
        YOMI => "Yomi".into(),
        TAKAMA => "Takamagahara".into(),
        _ => match nation(d) {
            Some(n) => n.nom.into(),
            None => crate::mods::with_terre(d, |t| t.name.clone()).unwrap_or_else(|| "ce monde".into()),
        },
    }
}

/// Le nom d'un monde dans une phrase (« Vous entrez dans... ») : « le Japon », « les USA », « Yomi, le pays des morts ».
pub fn nom_long(d: Terre) -> String {
    match d {
        YOMI => "Yomi, le pays des morts".into(),
        TAKAMA => "Takamagahara, la plaine céleste".into(),
        _ => nation(d).map_or_else(|| nom(d), |n| n.avec_article.into()),
    }
}

/// Le mot qui designe un monde dans un fichier ou une commande.
pub fn mot(d: Terre) -> String {
    match d {
        JAPON => "surface".into(),
        YOMI => "yomi".into(),
        TAKAMA => "takama".into(),
        _ => match nation(d) {
            Some(n) => n.mot.into(),
            None => crate::mods::with_terre(d, |t| t.key.clone()).unwrap_or_else(|| d.to_string()),
        },
    }
}

/// Le monde que designe ce mot (ceux de Minecraft aussi).
pub fn du_mot(mot: &str) -> Option<Terre> {
    match mot {
        "surface" | "japon" | "overworld" => Some(JAPON),
        "yomi" | "the_nether" => Some(YOMI),
        "takama" | "takamagahara" | "the_end" => Some(TAKAMA),
        _ => depart(mot).or_else(|| crate::mods::content().terres.iter().find(|t| t.key == mot).map(|t| t.id)),
    }
}

/// Le debut du nom des fichiers d'un monde dans le dossier de la partie : rien pour le Japon, comme toujours.
pub fn prefixe(d: Terre) -> String {
    if d == JAPON { String::new() } else { format!("d{d}_") }
}

/// Le monde ou mene un torii dresse dans ce monde-ci.
pub fn jumeau(d: Terre) -> Option<Terre> {
    match d {
        JAPON => Some(YOMI),
        YOMI => Some(JAPON),
        _ => None,
    }
}

/// Le sel de la graine d'un monde : zero pour les trois premiers, dont le relief ne change pas.
pub fn sel(d: Terre) -> u32 {
    if d <= TAKAMA { 0 } else { crate::util::hash(d as i32, 0x7e44, 0, 0x5a1e) | 1 }
}

/// La graine de ce monde, dans une partie de graine `base` : la meme pour les trois premiers ; chaque autre a la sienne,
/// qui dit aussi de quel monde elle est (`Seed::terre`). Son nombre change avec lui : plusieurs memoires du generateur
/// se rangent par ce seul nombre (`shukuba`, `jingu`), et deux pays s'y melangeraient.
pub fn graine(base: crate::gen::Seed, d: Terre) -> crate::gen::Seed {
    if d <= TAKAMA {
        return base;
    }
    let s = crate::gen::Seed::new64((base.full ^ (sel(d) as u64) << 32 ^ sel(d) as u64) as i64, crate::gen::GEN).de(d);
    if crate::mods::with_terre(d, |t| !t.couches.is_empty()) == Some(true) { s.with_kind(crate::sekai::TATAMI) } else { s }
}

/// A faire avant de generer ce monde, ou d'en lire les contrees : pose ses couches, s'il est plat.
pub fn preparer(base: crate::gen::Seed, d: Terre) {
    if let Some(c) = crate::mods::with_terre(d, |t| t.couches.clone()).filter(|c| !c.is_empty()) {
        crate::sekai::set_couches(graine(base, d), &c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_premiers_mondes_gardent_leurs_regles() {
        assert!(jour(JAPON) && meteo(JAPON) && lits(JAPON) && !chaud(JAPON) && !plafond(JAPON) && !vide(JAPON));
        assert!(!jour(YOMI) && !meteo(YOMI) && !lits(YOMI) && chaud(YOMI) && plafond(YOMI) && !vide(YOMI));
        assert!(!jour(TAKAMA) && !meteo(TAKAMA) && !lits(TAKAMA) && !chaud(TAKAMA) && !plafond(TAKAMA) && vide(TAKAMA));
        assert_eq!([JAPON, YOMI, TAKAMA].map(echelle), [1, 8, 1]);
        assert_eq!([JAPON, YOMI, TAKAMA].map(prefixe), ["", "d1_", "d2_"]);
        for d in [JAPON, YOMI, TAKAMA] {
            assert_eq!((du_mot(&mot(d)), sel(d)), (Some(d), 0));
        }
        // Les USA, un pays comme un autre.
        assert!(jour(USA) && meteo(USA) && lits(USA) && !chaud(USA) && !vide(USA) && echelle(USA) == 1 && existe(USA));
        assert_eq!((mot(USA).as_str(), du_mot("usa"), prefixe(USA).as_str(), nom(USA).as_str()), ("usa", Some(USA), "d4_", "USA"));
        let (base, usa) = (crate::gen::Seed::current(7), graine(crate::gen::Seed::current(7), USA));
        assert_eq!((graine(base, JAPON), usa.terre), (base, USA));
        assert!(usa.n != base.n && usa.full != base.full);
        assert_eq!([JAPON, YOMI, TAKAMA, USA, 1000].map(ciel), [JAPON, JAPON, JAPON, USA, JAPON]);
        assert!(!existe(ASTRAL) && !existe(1000) && sel(1000) != 0 && sel(1000) != sel(1001));
    }

    /// L'empreinte d'un tirage de chunks (les seize octets de tete de leur SHA-256).
    fn empreinte(base: crate::gen::Seed, d: Terre, n: usize) -> String {
        let mut rng = crate::util::Rng::new(0x9a15 ^ d as u64);
        let spots: Vec<(i32, i32)> = (0..n).map(|_| (rng.range(-3000, 3000), rng.range(-3000, 3000))).collect();
        preparer(base, d);
        let parts: Vec<Vec<u8>> = std::thread::scope(|s| {
            let fils: Vec<_> = spots
                .chunks(n.div_ceil(8))
                .map(|l| s.spawn(move || l.iter().flat_map(|&(x, z)| crate::mods::hash_of(&crate::gen::generate(d, graine(base, d), x, z).encode())).collect::<Vec<u8>>()))
                .collect();
            fils.into_iter().map(|f| f.join().unwrap()).collect()
        });
        crate::mods::hex(&crate::mods::hash_of(&parts.concat()))[..32].to_string()
    }

    /// Le Japon passe par sa fiche sans qu'un bloc y change : mille chunks tires au hasard, dans les generations qui
    /// se jouent encore, ont l'empreinte relevee avant les pays (decembre 2026).
    #[test]
    fn mille_chunks_du_japon_n_ont_pas_bouge() {
        use crate::gen::Seed;
        let vues = [
            empreinte(Seed::current(7), JAPON, 600),
            empreinte(Seed::new64(-4_815_162_342, 4), JAPON, 200),
            empreinte(Seed::new(11, 3), JAPON, 100),
            empreinte(Seed::new(11, 1), JAPON, 100),
            empreinte(Seed::current(7), YOMI, 60),
            empreinte(Seed::current(7), TAKAMA, 60),
        ];
        assert_eq!(vues, [
            "4e28839ccf201705753b76b8314ce32e",
            "d805ff38640cb7468480bd77b1db077f",
            "40ba4a050e382cbcbc44606d7506a3e3",
            "9847b172738713ac876bf53e333ae322",
            "d317a2330b58945a679cf993b5c9fb1a",
            "3fcd42bf4bc181b0624531036ece0ed2",
        ]);
    }

    /// Chaque pays disponible sort a parts egales, la meme graine donne le meme, et un pays choisi sort toujours.
    #[test]
    fn le_pays_de_naissance_se_tire_au_hasard() {
        for n in 1..=5u32 {
            let pays: Vec<Terre> = (0..n).map(|k| 10 + k).collect();
            let mut compte = vec![0; n as usize];
            for g in 0..1000i64 {
                // Des graines qui se suivent, et d'autres sur 64 bits.
                let g = if g % 2 == 0 { g } else { g.wrapping_mul(-7_046_029_254_386_353_131) };
                let d = tirer(g, &pays);
                assert_eq!(d, tirer(g, &pays));
                compte[(d - 10) as usize] += 1;
            }
            let part = 1000 / n as i32;
            assert!(compte.iter().all(|c: &i32| (c - part).abs() < 70), "{n} pays : {compte:?}");
        }
        assert_eq!(tirer(5, &[]), JAPON);
        for g in 0..200 {
            assert_eq!((naissance(g, Some(USA)), naissance(g, Some(JAPON))), (USA, JAPON));
            // Un pays en chantier ne sort pas au hasard.
            assert!(nation(naissance(g, None)).is_some_and(|n| n.pret));
            assert!(nation(naissance(g, Some(YOMI))).is_some(), "Yomi n'est pas un pays");
        }
        assert_eq!((depart("USA"), depart(" japon "), depart("aleatoire"), depart("yomi")), (Some(USA), Some(JAPON), None, None));
    }

    /// Plus aucun numero de monde ecrit en dur hors de ce fichier.
    #[test]
    fn aucun_numero_de_monde_ailleurs() {
        fn lire(dir: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    lire(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") && p.file_name().is_some_and(|n| n != "terre.rs") {
                    let texte = std::fs::read_to_string(&p).unwrap();
                    // Les essais peuvent ecrire leurs numeros.
                    let jeu = texte.find("#[cfg(test)]\nmod ").map_or(&texte[..], |i| &texte[..i]);
                    for (n, l) in jeu.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//")) {
                        let l = l.replace(' ', "");
                        let fautif = ["dim==", "dim!=", "dim>", "dim<"].iter().any(|op| l.match_indices(op).any(|(i, _)| l[i + op.len()..].trim_start_matches('=').starts_with(|c: char| c.is_ascii_digit())))
                            || l.contains("fordimin0..");
                        if fautif {
                            out.push(format!("{}:{}", p.display(), n + 1));
                        }
                    }
                }
            }
        }
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut fautes = Vec::new();
        for d in ["shared/src", "server/src", "client/src"] {
            lire(&racine.join(d), &mut fautes);
        }
        assert!(fautes.is_empty(), "numeros de monde ecrits en dur : {fautes:#?}");
    }
}

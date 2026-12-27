//! Ce que chaque pays fait vivre au serveur (lot F3 du plan de la Suisse) : ses betes, ses monstres, ses eaux, ses airs
//! et ses legendes. Le reste du serveur demande ici, et ne nomme aucun pays : l'essai `aucun_pays_en_dur` y veille. Un
//! pays de plus ajoute une ligne a `VIVANTS` et ses fichiers (`mobs::amerique`, `mobs::legendes`).
//!
//! Ce qui ne tient pas d'etat (les creatures, les metiers, les fetes, le carnet, le ciel) est dans `shared::terre::Nation`.
use super::*;
use crate::mobs::amerique::{self, Naissance};
use crate::mobs::{suisse_faune, suisse_nuits};
use shared::gen::Pays;
use shared::mobs::Espece;
use shared::terre::{Terre, SUISSE, USA};

pub(crate) struct Vivant {
    /// Les animaux d'une contree ; ses monstres ; ceux du fond de la terre.
    pub betes: fn(Pays) -> Vec<Naissance>,
    pub monstres: fn(Pays) -> Vec<Naissance>,
    pub fond: fn() -> Vec<Naissance>,
    /// Les nageuses d'une contree, puis ses poissons.
    pub eaux: fn(Pays) -> (Vec<Naissance>, Vec<Naissance>),
    /// Celles qui volent, le jour ou la nuit : l'espece, la part des essais, son groupe, sa hauteur.
    pub volantes: fn(Pays, bool) -> Vec<(Espece, f64, i32, f64)>,
    /// Cette espece ne nait plus ici, pour un temps : on l'a trop chassee.
    pub partie: fn(&Server, Espece, Vec3) -> bool,
    /// Le suivi des betes, a chaque tour des naissances ; celui des legendes, a chaque tick.
    pub suivi: fn(&mut Server),
    pub legendes: fn(&mut Server),
    /// Ce qu'un joueur dit tout haut : quelqu'un ecoute peut-etre.
    pub ecouter: fn(&mut Server, u32, &str),
    /// Ce point est dans un parc : rien ne s'y chasse ni ne s'y coupe.
    pub parc: fn(&Server, Vec3) -> bool,
}

/// Ce que dit le parc a qui veut y chasser ou y couper.
pub(crate) const PARC: &str = suisse_faune::PARC;

static VIVANTS: &[(Terre, Vivant)] = &[(
    USA,
    Vivant {
        betes: amerique::betes_de,
        monstres: amerique::monstres_de,
        fond: amerique::monstres_du_fond,
        eaux: amerique::eaux_de,
        volantes: amerique::volantes_de,
        partie: |s, e, p| e == shared::usa::betes::BISON && s.sans_bisons(p),
        suivi: Server::suivi_des_bisons,
        legendes: Server::tick_legendes,
        ecouter: Server::ecouter,
        parc: |_, _| false,
    },
), (
    SUISSE,
    // Ses betes de ferme et ses chiens (B4, B6), ses sauvages, ses eaux et ses airs (B7 a B10), ses creatures de la
    // nuit (B11) ; la harde des bouquetins et le parc (B7) ; ses legendes (B12 a B14).
    Vivant {
        betes: suisse_faune::betes_de,
        monstres: suisse_nuits::monstres_de,
        fond: suisse_nuits::monstres_du_fond,
        eaux: suisse_faune::eaux_de,
        volantes: suisse_faune::volantes_de,
        partie: Server::partie_suisse,
        suivi: Server::suivi_suisse,
        legendes: Server::tick_rares,
        ecouter: Server::ecouter_les_alpes,
        parc: Server::parc_suisse,
    },
)];

/// Ce que ce monde fait vivre, s'il est un pays qui a ses propres betes.
pub(crate) fn vivant(d: Terre) -> Option<&'static Vivant> {
    VIVANTS.iter().find(|v| v.0 == d).map(|v| &v.1)
}

impl Server {
    /// Ce point du monde ou l'on est est-il dans un parc ?
    pub(crate) fn protege(&self, p: Vec3) -> bool {
        vivant(self.dim).is_some_and(|v| (v.parc)(self, p))
    }

    /// Ce bloc est un arbre d'un parc : il ne se coupe pas.
    pub(crate) fn coupe_interdite(&self, q: [i32; 3]) -> bool {
        self.world.get(q).is_some_and(|(b, _)| shared::woods::is_log(b) || shared::woods::is_leaves(b)) && self.protege(Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5))
    }

    /// Chaque tick d'un monde : la barre de vie des grands monstres, puis les legendes du pays.
    pub(crate) fn tick_du_pays(&mut self) {
        self.barre_des_boss();
        // Les meules en cave rattrapent leur affinage (le fromage peut voyager : toutes les terres en ont).
        self.tick_caves();
        if let Some(v) = vivant(self.dim) {
            (v.legendes)(self);
        }
    }
}

#[cfg(test)]
mod tests {
    /// F3 : le code commun du serveur ne nomme aucun pays. Ces fichiers-ci sont a un pays, ou disent ce qu'il a a lui.
    const A_UN_PAYS: &[&str] = &["pays.rs", "mobs/amerique.rs", "mobs/legendes.rs", "mobs/boss_usa.rs", "mobs/suisse_ferme.rs", "mobs/suisse_nuits.rs", "mobs/suisse_faune.rs", "mobs/suisse_legendes.rs", "mobs/boss_suisse.rs", "donjons_suisses.rs", "suisse_objets.rs", "fromage.rs", "suisse_alpage.rs", "passeurs.rs", "astral.rs"];
    /// Celui-ci n'est que des essais.
    const ESSAIS: &str = "equilibre.rs";

    /// Un nom de pays ecrit en dur : son numero, son mot, ou l'une de ses tables que `shared` sait donner pour tous.
    fn fautes(texte: &str) -> Vec<(usize, String)> {
        let jeu = texte.find("#[cfg(test)]\nmod ").or(texte.find("#[cfg(test)]\n#[path")).map_or(texte, |i| &texte[..i]);
        let mut mots: Vec<String> = ["usa", "suisse"].iter().flat_map(|p| ["betes::{", "metiers", "villages", "carnet", "donjons", "coffres", "ciel", "ouvrages::FETES", "ouvrages::PROJETS"].map(|t| format!("{p}::{t}"))).collect();
        for n in shared::terre::NATIONS.iter().filter(|n| n.terre != shared::terre::JAPON) {
            mots.extend([format!("terre::{}", n.mot.to_uppercase()), format!("\"{}\"", n.mot)]);
        }
        jeu.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//") && mots.iter().any(|m| l.contains(m.as_str()))).map(|(n, l)| (n + 1, l.trim().to_string())).collect()
    }

    #[test]
    fn aucun_pays_en_dur() {
        fn lire(racine: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                let nom = p.strip_prefix(racine).unwrap().to_string_lossy().replace('\\', "/");
                if p.is_dir() {
                    lire(racine, &p, out);
                } else if nom.ends_with(".rs") && !nom.ends_with("_essais.rs") && nom != ESSAIS && !A_UN_PAYS.contains(&nom.as_str()) {
                    out.extend(fautes(&std::fs::read_to_string(&p).unwrap()).into_iter().map(|(n, l)| format!("{nom}:{n} : {l}")));
                }
            }
        }
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut out = Vec::new();
        lire(&racine, &racine, &mut out);
        assert!(out.is_empty(), "des pays ecrits en dur : {out:#?}");
        // Et l'essai voit bien une faute.
        assert_eq!(fautes("fn a() {}\nif self.dim == shared::terre::USA {}\n// terre::USA\n#[cfg(test)]\nmod tests { terre::USA }").len(), 1);
        assert_eq!(fautes("let v = shared::usa::villages::villes(s);").len(), 1);
    }
}

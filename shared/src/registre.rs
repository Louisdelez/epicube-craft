//! Le registre : le nom ecrit de chaque chose du jeu (« tronc_sugi », « usa:brique_rouge », « monmod:rubis ») et son
//! numero, une table par sorte. Le nom est la vraie identite ; le numero n'est qu'un raccourci, sur 32 bits : autant
//! de blocs, d'objets, de creatures et de mondes qu'on veut.
//!
//! Les numeros :
//!   0 a 65 535                le jeu d'origine (ils ne bougent jamais ; dedans, l'ancienne place des mods) ;
//!   65 536 a 0x1FFF_FFFF      les pays, chacun a la suite de l'autre ;
//!   a partir de 0x2000_0000   ce que le monde numerote lui-meme : les mods, les paquets (leurs objets qui ne sont
//!                             pas des blocs, a partir de 0x4000_0000 : voir `mods::MORE_ITEMS`).
//!
//! Chaque monde garde sa table (le fichier `registre` de son dossier) : un nom nouveau s'y ajoute, un nom disparu (celui
//! d'un mod retire) y garde sa place, pour le jour ou il revient. Les numeros du jeu et des pays sont figes : un monde
//! se relit donc toujours tel quel, sans rien traduire.
use std::collections::{BTreeMap, HashMap};

/// Premier numero des pays (blocs, objets, creatures).
pub const PAYS: u32 = 0x1_0000;
/// Premier numero donne par un monde (mods, paquets).
pub const LIBRE: u32 = 0x2000_0000;
/// Fin (exclue) des numeros de blocs : les cartes gardent l'ombre d'un point dans les deux bits du haut.
pub const BLOCS_END: u32 = 0x4000_0000;

/// Les sortes de choses numerotees.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Sorte {
    Bloc,
    Objet,
    Creature,
    Monde,
}

pub const SORTES: [Sorte; 4] = [Sorte::Bloc, Sorte::Objet, Sorte::Creature, Sorte::Monde];

impl Sorte {
    pub fn mot(self) -> &'static str {
        match self {
            Sorte::Bloc => "bloc",
            Sorte::Objet => "objet",
            Sorte::Creature => "creature",
            Sorte::Monde => "monde",
        }
    }

    fn du_mot(mot: &str) -> Option<Sorte> {
        SORTES.into_iter().find(|s| s.mot() == mot)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Table {
    numeros: HashMap<String, u32>,
    noms: BTreeMap<u32, String>,
}

/// Les tables « nom, numero », une par sorte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registre {
    tables: [Table; SORTES.len()],
}

impl Registre {
    /// Inscrit `nom` sous `numero`. Refuse un nom ou un numero deja pris par un autre.
    pub fn inscrire(&mut self, sorte: Sorte, nom: &str, numero: u32) -> Result<(), String> {
        if nom.is_empty() || nom.contains(|c: char| c.is_whitespace() || c == '=') {
            return Err(format!("nom impossible : « {nom} »"));
        }
        let t = &mut self.tables[sorte as usize];
        match (t.numeros.get(nom), t.noms.get(&numero)) {
            (Some(n), _) if *n == numero => Ok(()),
            (Some(n), _) => Err(format!("{} en double : « {nom} » ({n} et {numero})", sorte.mot())),
            (None, Some(autre)) => Err(format!("{} {numero} en double : « {autre} » et « {nom} »", sorte.mot())),
            (None, None) => {
                t.numeros.insert(nom.to_string(), numero);
                t.noms.insert(numero, nom.to_string());
                Ok(())
            }
        }
    }

    pub fn numero(&self, sorte: Sorte, nom: &str) -> Option<u32> {
        self.tables[sorte as usize].numeros.get(nom).copied()
    }

    pub fn nom(&self, sorte: Sorte, numero: u32) -> Option<&str> {
        self.tables[sorte as usize].noms.get(&numero).map(String::as_str)
    }

    pub fn len(&self, sorte: Sorte) -> usize {
        self.tables[sorte as usize].noms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tables.iter().all(|t| t.noms.is_empty())
    }

    /// Le numero de `nom` ; s'il n'en a pas, le premier apres tous ceux deja donnes a partir de `debut`.
    pub fn donner(&mut self, sorte: Sorte, nom: &str, debut: u32) -> Result<u32, String> {
        if let Some(n) = self.numero(sorte, nom) {
            return Ok(n);
        }
        let dernier = self.tables[sorte as usize].noms.range(debut..).next_back().map(|(n, _)| *n);
        let n = dernier.map_or(Some(debut), |n| n.checked_add(1)).ok_or("plus aucun numero")?;
        self.inscrire(sorte, nom, n)?;
        Ok(n)
    }

    /// Une ligne par nom : « bloc tronc_sugi=2300 ».
    pub fn ecrire(&self) -> String {
        let mut out = String::new();
        for s in SORTES {
            for (n, nom) in &self.tables[s as usize].noms {
                out += &format!("{} {nom}={n}\n", s.mot());
            }
        }
        out
    }

    /// Relit `ecrire`. Une ligne abimee, ou d'une sorte inconnue, est passee.
    pub fn lire(texte: &str) -> Registre {
        let mut r = Registre::default();
        for l in texte.lines() {
            let Some((sorte, (nom, n))) = l.split_once(' ').and_then(|(s, r)| Some((Sorte::du_mot(s)?, r.rsplit_once('=')?))) else { continue };
            if let Ok(n) = n.trim().parse() {
                let _ = r.inscrire(sorte, nom, n);
            }
        }
        r
    }

    /// Ajoute a cette table les noms du jeu. Rend ce qui ne s'accorde pas : un nom du monde dont le numero a change
    /// depuis (cela n'arrive pas, la table du jeu est figee : voir l'essai `les_numeros_du_jeu_sont_figes`).
    pub fn accorder(&mut self, jeu: &Registre) -> Vec<String> {
        let mut ecarts = Vec::new();
        for s in SORTES {
            for (n, nom) in &jeu.tables[s as usize].noms {
                if let Err(e) = self.inscrire(s, nom, *n) {
                    ecarts.push(e);
                }
            }
        }
        ecarts
    }

    /// Les numeros de `plage` que personne n'a pris.
    pub fn libres(&self, sorte: Sorte, plage: std::ops::RangeInclusive<u32>) -> Vec<u32> {
        plage.filter(|n| !self.tables[sorte as usize].noms.contains_key(n)).collect()
    }
}

/// Un petit numero (creature, monde) ecrit sur un octet, comme il l'a toujours ete ; a partir de 255, l'octet 255 puis
/// le numero sur 32 bits. Les anciennes sauvegardes se relisent telles quelles (`#[serde(with = "registre::court")]`,
/// pour bincode seulement).
pub mod court {
    use serde::de::{Error, SeqAccess, Visitor};
    use serde::ser::SerializeTuple;

    pub fn serialize<S: serde::Serializer>(n: &u32, s: S) -> Result<S::Ok, S::Error> {
        if *n < 255 {
            return s.serialize_u8(*n as u8);
        }
        let mut t = s.serialize_tuple(2)?;
        t.serialize_element(&255u8)?;
        t.serialize_element(n)?;
        t.end()
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = u32;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("un numero")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<u32, A::Error> {
                let manque = || A::Error::custom("numero tronque");
                match seq.next_element::<u8>()?.ok_or_else(manque)? {
                    255 => seq.next_element()?.ok_or_else(manque),
                    n => Ok(n as u32),
                }
            }
        }
        d.deserialize_tuple(2, V)
    }
}

/// Le registre du jeu, une ligne par chose : « objet baton=256 ». Une ligne ne change plus jamais, meme si le nom
/// affiche change ; une chose nouvelle s'ajoute avec l'essai `ecrire_le_registre`.
const NOMS: &str = include_str!("registre_noms.txt");

/// Une reponse par bloc, rangee d'avance pour le jeu d'origine (lue des millions de fois) et demandee a `f` au-dela : les
/// numeros sont trop nombreux pour une table entiere.
pub fn rangee(table: &std::sync::OnceLock<Vec<bool>>, b: u32, f: fn(u32) -> bool) -> bool {
    if b < PAYS { table.get_or_init(|| (0..PAYS).map(f).collect())[b as usize] } else { f(b) }
}

/// Le registre du jeu, sans les mods.
pub fn jeu() -> &'static Registre {
    static JEU: std::sync::OnceLock<Registre> = std::sync::OnceLock::new();
    JEU.get_or_init(|| construire().unwrap_or_else(|e| panic!("registre du jeu : {e}")))
}

fn construire() -> Result<Registre, String> {
    let mut r = Registre::default();
    for l in NOMS.lines().filter(|l| !l.is_empty()) {
        let (sorte, (nom, n)) = l.split_once(' ').and_then(|(s, x)| Some((Sorte::du_mot(s)?, x.split_once('=')?))).ok_or_else(|| format!("ligne illisible : {l}"))?;
        r.inscrire(sorte, nom, n.parse().map_err(|_| format!("numero illisible : {l}"))?)?;
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nom_et_un_numero_ne_servent_qu_une_fois() {
        let mut r = Registre::default();
        assert_eq!(r.inscrire(Sorte::Bloc, "usa:brique", 70_000), Ok(()));
        assert_eq!(r.inscrire(Sorte::Bloc, "usa:brique", 70_000), Ok(()));
        assert!(r.inscrire(Sorte::Bloc, "usa:brique", 70_001).is_err());
        assert!(r.inscrire(Sorte::Bloc, "usa:pierre", 70_000).is_err());
        // Une autre sorte a ses propres numeros.
        assert_eq!(r.inscrire(Sorte::Creature, "usa:bison", 70_000), Ok(()));
        assert!(r.inscrire(Sorte::Bloc, "un nom", 1).is_err() && r.inscrire(Sorte::Bloc, "", 1).is_err());
        assert_eq!((r.numero(Sorte::Bloc, "usa:brique"), r.nom(Sorte::Creature, 70_000)), (Some(70_000), Some("usa:bison")));
    }

    /// Ce que le jeu connait aujourd'hui : (sorte, numero, nom voulu).
    fn choses() -> Vec<(Sorte, u32, String)> {
        let mut v = Vec::new();
        for b in crate::blocks::base_ids() {
            v.push((Sorte::Bloc, b, crate::props::key(b).map_or_else(|| format!("bloc_{b}"), str::to_string)));
        }
        for id in crate::commands::all_items().into_iter().filter(|id| !crate::blocks::is_block_item(*id) && *id < PAYS) {
            v.push((Sorte::Objet, id, crate::commands::item_word(id)));
        }
        for (mot, kind) in crate::commands::MOBS {
            v.push((Sorte::Creature, kind, mot.to_string()));
        }
        for (e, b) in crate::betes::toutes().filter_map(|e| Some((e, crate::betes::fiche(e)?))) {
            v.push((Sorte::Creature, e, b.mot.to_string()));
        }
        // Ce qui s'accroche aux murs n'a pas de nom de commande ; il se garde dans les mondes comme une creature.
        for (mot, kind) in [("kakejiku", crate::kakeru::KAKEJIKU), ("tokonoma", crate::kakeru::TOKONOMA), ("cadre_de_hotaru", crate::kakeru::HOTARU)] {
            v.push((Sorte::Creature, kind, mot.to_string()));
        }
        for t in crate::terre::toutes().into_iter().filter(|t| *t < LIBRE) {
            v.push((Sorte::Monde, t, crate::terre::mot(t)));
        }
        v
    }

    /// Chaque chose du jeu est au registre. Un numero qui bougerait abimerait les mondes : un bloc porte le nom de sa
    /// fiche, et le fichier ne change que par des lignes en plus.
    #[test]
    fn les_numeros_du_jeu_sont_figes() {
        let r = jeu();
        for (s, n, mot) in choses() {
            let nom = r.nom(s, n);
            assert!(nom.is_some(), "{} {n} ({mot}) manque au registre : lancer l'essai `ecrire_le_registre`", s.mot());
            if s == Sorte::Bloc {
                assert_eq!(nom, Some(mot.as_str()), "le bloc {n} a change de nom");
            }
        }
        assert_eq!((r.numero(Sorte::Bloc, "pierre"), r.numero(Sorte::Monde, "surface")), (Some(crate::blocks::STONE), Some(0)));
    }

    /// Ajoute au registre les choses nouvelles. A lancer quand on en ajoute :
    /// `cargo test -p shared -- --ignored ecrire_le_registre`.
    #[test]
    #[ignore]
    fn ecrire_le_registre() {
        let mut r = construire().unwrap();
        for (s, n, mot) in choses() {
            if r.nom(s, n).is_some() {
                continue;
            }
            // Deux objets du meme nom : le second porte son numero.
            if r.inscrire(s, &mot, n).is_err() {
                r.inscrire(s, &format!("{mot}_{n}"), n).unwrap();
            }
        }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/registre_noms.txt"), r.ecrire()).unwrap();
    }

    #[test]
    fn la_table_s_ecrit_et_se_relit() {
        let r = jeu();
        assert_eq!(&Registre::lire(&r.ecrire()), r);
        assert!(Registre::lire("bloc\nbloc x\nautre y=3\nbloc z=beaucoup\n").is_empty());
    }

    /// Un octet jusqu'a 254, l'octet 255 et 32 bits au-dela ; ce qui suit se relit a sa place.
    #[test]
    fn les_petits_numeros_gardent_leur_octet() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct N(#[serde(with = "court")] u32, u8);
        assert_eq!(bincode::serialize(&N(17, 3)).unwrap(), bincode::serialize(&(17u8, 3u8)).unwrap());
        for n in [0, 254, 255, 256, 100_000, u32::MAX] {
            let o = bincode::serialize(&N(n, 9)).unwrap();
            assert_eq!((o.len(), bincode::deserialize::<N>(&o).unwrap()), (if n < 255 { 2 } else { 6 }, N(n, 9)));
        }
        assert!(bincode::deserialize::<N>(&[255, 1, 0]).is_err());
    }

    #[test]
    fn un_monde_ancien_s_accorde_au_jeu() {
        let mut monde = Registre::lire("bloc a=10\nbloc mod:c=160\n");
        let jeu = Registre::lire("bloc a=10\nbloc neuf=20\n");
        assert!(monde.accorder(&jeu).is_empty());
        assert_eq!((monde.numero(Sorte::Bloc, "neuf"), monde.numero(Sorte::Bloc, "mod:c")), (Some(20), Some(160)));
        assert_eq!(monde.libres(Sorte::Bloc, 159..=162), [159, 161, 162]);
        // Un numero qui aurait change est signale.
        assert_eq!(monde.accorder(&Registre::lire("bloc a=11\n")).len(), 1);
    }

    #[test]
    fn les_numeros_se_suivent_dans_la_plage_libre() {
        let mut r = Registre::default();
        for k in 0..1000 {
            assert_eq!(r.donner(Sorte::Objet, &format!("mod:{k}"), LIBRE), Ok(LIBRE + k));
        }
        assert_eq!(r.donner(Sorte::Objet, "mod:7", LIBRE), Ok(LIBRE + 7));
    }
}

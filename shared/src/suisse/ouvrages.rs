//! La vie des villages suisses (lots G10, G12, G14) : ce que la reunion vote a main levee, le bisse que tout le village
//! repare au printemps, les huit fetes, les recits du soir et ceux qui demandent un service. Le serveur fait vivre tout
//! cela (`server::commune`, `server::fetes`, `server::fetes_alpes`, `server::contes`).
use super::airs;
use super::bourgs::b;
use crate::usa::bourgs::meuble;
use super::haltes;
use crate::apport::*;
use crate::blocks::*;
use crate::fetes::{Commune, Conte, Fete, Jeu, Montage, Parler, CLOCHETTES, CUIVRE};
use crate::ishi::*;
use crate::util::hash;
use crate::villages::{Maquette, MZ, X, Z};
use crate::woods as w;

// ------------------------------------------------------------------------------------------------ les projets

/// Le dernier est la corvee du printemps : on ne le vote pas, tout le village s'y met.
pub static PROJETS: [&str; 6] = ["une fontaine", "un kiosque à musique", "un four à pain", "un grenier", "un moulin", "le bisse du village"];
const CORVEE: usize = 5;
/// Entre le bonhomme de neige qui brule et la montee du troupeau.
const JOUR_DE_CORVEE: u64 = 27;

pub fn projet(k: usize, g: u32) -> Maquette {
    let q = match k {
        0 => return fontaine_neuve(g),
        1 => haltes::kiosque_a_musique(g, 0),
        2 => haltes::four(g, 0),
        3 => super::bourgs::grenier(w::EPICEA, w::planks(w::EPICEA), TAVILLONS),
        4 => haltes::moulin(g, 0),
        _ => return bisse_du_village(),
    };
    let mut q = std::rc::Rc::try_unwrap(q).unwrap_or_else(|q| (*q).clone());
    // Un batiment du village n'a pas de coffre a piller.
    q.cases.iter_mut().filter(|c| c.is_some_and(|c| c.0 == CHEST)).for_each(|c| *c = Some((TARU, 0)));
    q
}

fn fontaine_neuve(g: u32) -> Maquette {
    let mut q = Maquette::new(9, 9, 9);
    q.plein([0, 0, 0], [8, 0, 8], b(MOLASSE_TAILLEE));
    q.plein([0, 1, 0], [8, 8, 8], AIR);
    super::villages::fontaine(&mut q, 4, 4, g);
    meuble(&mut q, 4, 1, 0, BANC, Z);
    meuble(&mut q, 4, 1, 8, BANC, MZ);
    q
}

/// Le bisse : l'eau d'un reservoir de pierre court sur des chevalets de meleze jusqu'a un bassin et son jardin.
fn bisse_du_village() -> Maquette {
    let (l, p) = (19, 7);
    let mut q = Maquette::new(l, 7, p);
    q.plein([0, 1, 0], [l - 1, 6, p - 1], AIR);
    q.plein([0, 0, 0], [l - 1, 0, p - 1], GRASS);
    // Le reservoir, trois blocs plus haut.
    q.plein([0, 0, 1], [4, 3, 5], b(PIERRE_SECHE));
    q.plein([1, 3, 2], [3, 3, 4], WATER);
    // Le canal sur ses chevalets.
    for x in 4..=14 {
        q.mets(x, 3, 3, BISSE);
        q.mets(x, 2, 3, w::planks(w::MELEZE));
        if x % 3 == 0 {
            for z in [2, 4] {
                q.mets(x, 1, z, w::fence(w::MELEZE));
                q.mets(x, 2, z, w::planks(w::MELEZE));
            }
        }
    }
    // Le bassin, et le jardin qu'il arrose.
    q.plein([15, 0, 1], [18, 1, 5], b(PIERRE_SECHE));
    q.plein([16, 1, 2], [17, 1, 4], WATER);
    q.plein([15, 2, 3], [15, 3, 3], w::log(w::MELEZE));
    q
}

// ------------------------------------------------------------------------------------------------ les huit fetes

pub const VISITEURS: usize = 0;
pub const CARNAVAL: usize = 1;
pub const CHALANDAMARZ: usize = 2;
pub const BONHOMME: usize = 3;
pub const POYA: usize = 4;
pub const PREMIER_AOUT: usize = 5;
pub const BERGERS: usize = 6;
pub const DESALPE: usize = 7;

/// Les huit, dans l'ordre de l'annee : une pleine lune tous les huit jours. La poya tombe le trente-deuxieme jour du
/// cycle, la desalpe le cinquante-sixieme : ce sont ceux ou les troupeaux se mettent en route (`alpage`).
pub static FETES: [Fete; 8] = [
    Fete { nom: "Silvesterchläuse", mot: "Cette nuit, des gens coiffés de maisons et de cloches passent de porte en porte. Ouvrez-leur, ils chantent la bonne année.", dons: &[(PAIN_ANIS, 2), (GATEAU_ROIS, 1)], air: Some((airs::NUIT, CLOCHETTES)), jeu: Jeu::Visiteurs, decor: |g| decor(VISITEURS, g), memoire: None },
    Fete { nom: "Carnaval", mot: "À quatre heures du matin, toutes les lampes s'éteignent. Gardez ce lampion, et suivez les fifres.", dons: &[(LAMPION as crate::items::Id, 1), (SOUPE_LEGUMES, 1)], air: Some((airs::FIFRES, CLOCHETTES)), jeu: Jeu::Lanternes, decor: |g| decor(CARNAVAL, g), memoire: None },
    Fete { nom: "Chalandamarz", mot: "L'hiver s'accroche à la place. Prenez une cloche et sonnez près de la neige : il déteste ça.", dons: &[(SONNAILLE as crate::items::Id, 1), (BISCOME, 1)], air: Some((airs::HIVER, CLOCHETTES)), jeu: Jeu::Cloches, decor: |g| decor(CHALANDAMARZ, g), memoire: None },
    Fete { nom: "Le Böögg", mot: "Le bonhomme de neige est plein de pétards. À six heures du soir, on allume. Plus sa tête saute vite, plus la saison sera belle.", dons: &[(PAIN, 1), (JUS_RAISIN, 1)], air: Some((airs::GUILDES, CUIVRE)), jeu: Jeu::Bonhomme, decor: |g| decor(BONHOMME, g), memoire: None },
    Fete { nom: "La poya", mot: "Le troupeau monte à l'alpage, fleuri, la reine devant. Suivez-le : là-haut, on partage le premier fromage.", dons: &[(SERAC_GRILLE, 2)], air: Some((airs::RANZ, CUIVRE)), jeu: Jeu::Troupeau { monte: true }, decor: |g| decor(POYA, g), memoire: None },
    Fete { nom: "Premier août", mot: "Ce soir, un feu sur chaque hauteur. La soupe est chaude, les lampions sont prêts.", dons: &[(SOUPE_AOUT, 1), (LAMPION as crate::items::Id, 1)], air: Some((airs::VALSE, CUIVRE)), jeu: Jeu::Feux(&[14, 0, 1]), decor: |g| decor(PREMIER_AOUT, g), memoire: None },
    Fete { nom: "La fête des bergers", mot: "Le rond de sciure est prêt, la pierre aussi. Tapez /jeu pour voir à quoi l'on joue.", dons: &[(PIERRE_BERGER, 1), (PLANCHETTE, 1), (MACARONIS, 1)], air: Some((airs::ROND, CUIVRE)), jeu: Jeu::Bergers, decor: |g| decor(BERGERS, g), memoire: None },
    Fete { nom: "Désalpe et vendanges", mot: "Le troupeau redescend, fleuri, et le raisin est rentré. On partage les fromages de l'été.", dons: &[(ALPAGE_MI_VIEILLE, 1), (RAISIN, 3), (JUS_RAISIN, 1)], air: Some((airs::RANZ, CUIVRE)), jeu: Jeu::Troupeau { monte: false }, decor: |g| decor(DESALPE, g), memoire: None },
];

/// Ou se dresse le bucher du bonhomme autour du milieu de la place, et la hauteur de sa tete.
pub const BUCHER: [i32; 2] = [4, -5];
pub const TETE: i32 = 6;
/// Le rayon du rond de sciure, et son milieu.
pub const ROND: i32 = 3;
pub const AU_ROND: [i32; 2] = [-5, 5];

/// Un mat et son fanion de deux couleurs, un lampion au bout les jours ou l'on veille.
fn mat(a: [i32; 2], haut: B, bas: B, lampion: bool) -> Montage {
    let f = w::fence(w::EPICEA);
    let mut blocs = vec![([0, 0, 0], f, 0), ([0, 1, 0], f, 0), ([0, 2, 0], bas, 0), ([0, 3, 0], haut, 0)];
    if lampion {
        blocs[2] = ([0, 2, 0], f, 0);
        blocs.push(([0, 4, 0], LAMPION, 0));
    }
    Montage { a, blocs }
}

/// Une longue table, ses bancs, et ce qu'on y pose.
fn table(a: [i32; 2], dessus: (B, u8)) -> Montage {
    Montage { a, blocs: vec![([0, 0, 0], TABLE_FERME, 0), ([1, 0, 0], TABLE_FERME, 0), ([0, 0, 1], BANC, MZ), ([1, 0, 1], BANC, MZ), ([0, 0, -1], BANC, Z), ([1, 0, -1], BANC, Z), ([0, 1, 0], dessus.0, dessus.1)] }
}

/// Ce qui habille la place ce jour-la. Le tour de la place est en rayon 7 : on y laisse passer les gens.
pub fn decor(f: usize, g: u32) -> Vec<Montage> {
    let laine = |c: u8| crate::dyes::wool(c);
    let [a, c] = [[13u8, 0], [11, 1], [0, 11], [0, 15], [13, 4], [14, 4], [4, 12], [10, 13]][f];
    let veille = matches!(f, VISITEURS | CARNAVAL | PREMIER_AOUT);
    let mut v: Vec<Montage> = [[-7, -7], [7, -7], [-7, 7], [7, 7], [0, -8], [0, 8]].into_iter().enumerate().map(|(k, p)| if k % 2 == 0 { mat(p, laine(a), laine(c), veille) } else { mat(p, laine(c), laine(a), veille) }).collect();
    match f {
        CHALANDAMARZ => {
            // L'hiver : des plaques de neige sur toute la place.
            for k in 0..60 {
                let p = [(hash(k, 1, 0xC1A1, g) % 25) as i32 - 12, (hash(k, 2, 0xC1A1, g) % 25) as i32 - 12];
                v.push(Montage { a: p, blocs: vec![([0, 0, 0], SNOW_LAYER, (hash(k, 3, 0xC1A1, g) % 3) as u8)] });
            }
        }
        BONHOMME => {
            // Le bucher de fagots, et le bonhomme dessus : trois boules, un chapeau.
            let mut s = Vec::new();
            for y in 0..3 {
                let r = 1 - y / 2;
                for z in -r..=r {
                    for x in -r..=r {
                        s.push(([x, y, z], RONDINS, 0));
                    }
                }
            }
            s.extend([([0, 3, 0], SNOW_BLOCK, 0), ([0, 4, 0], SNOW_BLOCK, 0), ([0, 5, 0], SNOW_BLOCK, 0), ([0, TETE, 0], SNOW_BLOCK, 0), ([0, TETE + 1, 0], laine(15), 0)]);
            v.push(Montage { a: BUCHER, blocs: s });
        }
        BERGERS => {
            // Le rond de sciure, la rampe du hornuss, la pomme sur son poteau.
            for z in -ROND..=ROND {
                for x in -ROND..=ROND {
                    if x * x + z * z <= ROND * ROND + 1 {
                        v.push(Montage { a: [AU_ROND[0] + x, AU_ROND[1] + z], blocs: vec![([0, 0, 0], crate::dyes::carpet(4), 0)] });
                    }
                }
            }
            v.push(Montage { a: [9, -9], blocs: vec![([0, 0, 0], RAMPE_HORNUSS, 0)] });
            v.push(Montage { a: [-9, -9], blocs: vec![([0, 0, 0], POTEAU_POMME, 0)] });
            v.push(Montage { a: [6, 2], blocs: vec![([0, 0, 0], TABLE_JASS, 0), ([1, 0, 0], BANC, crate::villages::MX), ([-1, 0, 0], BANC, X)] });
        }
        DESALPE => {
            for p in [[-5, 2], [5, -2]] {
                v.push(Montage { a: p, blocs: vec![([0, 0, 0], TARU, 0), ([0, 1, 0], KABOCHA, 0)] });
            }
            v.push(table([-5, -5], (DEMI_MEULE, 0)));
        }
        POYA => v.push(Montage { a: [-5, -4], blocs: vec![([0, 0, 0], BOTTE_FOIN, 0), ([1, 0, 0], BOTTE_FOIN, 0), ([0, 0, 1], BOILLE, 0)] }),
        _ => {}
    }
    if f != BERGERS {
        v.push(table([4, 5], (FESTIN, 0)));
    }
    v
}

// ------------------------------------------------------------------------------------------------ les recits

/// Les quatre recits du soir. La derniere phrase lance le defi.
pub static CONTES: [Conte; 4] = [
    Conte { defi: 6, phrases: &[
        "« Un chapeau sur une perche, et il fallait le saluer. Tell a gardé les mains dans ses poches. »",
        "« Le bailli n'aimait ni les poches, ni Tell. Il a posé une pomme sur la tête de l'enfant. Cinquante pas, un carreau. »",
        "« L'enfant n'a pas bougé. Moi, je dis que c'est lui, le plus courageux de l'histoire. »",
        "« La pomme est tombée en deux. Et le second carreau, sous la veste ? Il n'était pas pour la pomme. »",
        "« Un vieux livre raconte ça, vers 1470. Les savants disent que Tell n'a jamais existé. Les pommes, elles, s'en souviennent. »",
        "« Une pomme sur un poteau, cinquante pas, un seul trait. Qui manque recommence demain. »",
    ] },
    Conte { defi: 7, phrases: &[
        "« La gorge était si raide que les chèvres faisaient demi-tour. Trois ponts, trois crues, plus de pont. »",
        "« Le diable passait par là. Il a dit : je le bâtis cette nuit. Mais la première âme qui le traverse est à moi. »",
        "« Au matin, le pont était là. Une arche, droite comme un défi. Personne n'osait. »",
        "« Alors les gens ont poussé devant eux… une chèvre. Le diable n'a jamais autant détesté les chèvres. »",
        "« Il a pris un rocher pour tout casser. Une vieille lui a demandé s'il n'était pas fatigué. Il l'a posé. Il ne l'a jamais repris. »",
        "« Une nuit, quarante blocs au-dessus du vide. Et n'oublie pas la chèvre. »",
    ] },
    Conte { defi: 8, phrases: &[
        "« Dans le temps, le bouquetin marchait sur toutes nos arêtes. On l'a chassé jusqu'au dernier. »",
        "« Il n'en restait que de l'autre côté de la montagne, bien gardés. »",
        "« En 1906, trois cabris sont arrivés chez nous. On ne dit pas trop comment. Disons : la nuit, dans une hotte. »",
        "« On les a nourris au biberon. Ils ont regardé en bas, puis en haut. Ils ont choisi le haut. »",
        "« Leurs petits y sont encore, à se moquer de nous depuis les rochers. »",
        "« Trois cabris nés là-haut, et une montagne n'est plus vide. »",
    ] },
    Conte { defi: 9, phrases: &[
        "« Une dame de chez nous, Johanna Spyri, a écrit ça en 1880. Moi, je le tiens de ma grand-mère, qui le racontait mieux. »",
        "« Une petite monte chez son grand-père, tout là-haut, avec toutes ses robes sur le dos. Il faisait chaud. Elle est arrivée en chemise. »",
        "« Elle dormait dans le foin, elle buvait à la chèvre, et le vieux s'est remis à sourire. Ça ne lui allait pas mal. »",
        "« Puis on l'a envoyée en ville, pour son bien. De la fenêtre, on ne voyait que des fenêtres. »",
        "« Elle ne se plaignait pas. Elle marchait la nuit, dans la maison, en cherchant la porte de la montagne. »",
        "« Il y en a une comme elle, au village. Si tu montes à l'alpage, elle connaît le chemin par cœur. »",
    ] },
];

// ------------------------------------------------------------------------------------- ceux qui demandent un service

/// Quelqu'un qui demande un service, d'un pays a l'autre : son nom, les sortes de villages ou il vit, ou il se tient
/// autour de la place, s'il est du Japon, et les quetes qu'il confie l'une apres l'autre.
pub struct Passeur {
    pub nom: &'static str,
    pub sortes: &'static [&'static str],
    pub a: [i32; 2],
    pub du_japon: bool,
    pub quetes: &'static [u8],
}

pub const CHAUDRON: u8 = 10;
pub const HEURE: u8 = 11;
pub const REFUGE: u8 = 12;
pub const MONTAGNE: u8 = 13;
pub const HUIT_VACHES: u8 = 14;

/// Des gens inventes. Celui de l'arete s'inspire d'un vrai alpiniste, et ne porte pas son nom.
pub static PASSEURS: [Passeur; 4] = [
    Passeur { nom: "Anneli", sortes: &["bourg_a_arcades", "hameau_de_l_emmental", "village_de_chalets"], a: [3, -4], du_japon: false, quetes: &[CHAUDRON, HUIT_VACHES] },
    Passeur { nom: "Maître Aubin", sortes: &["bourg_a_arcades", "village_d_horlogers", "grande_ville"], a: [-4, -3], du_japon: false, quetes: &[HEURE] },
    Passeur { nom: "Shin'ichi", sortes: &["station_de_montagne", "village_de_chalets", "village_engadinois"], a: [-3, 4], du_japon: true, quetes: &[REFUGE] },
    Passeur { nom: "Hanae", sortes: &["station_de_montagne", "bourg_a_arcades", "port_du_lac"], a: [5, 3], du_japon: true, quetes: &[MONTAGNE] },
];

/// Ce que vivent les villages de Suisse.
pub static COMMUNE: Commune = Commune {
    projets: &PROJETS,
    projet,
    cirque: false,
    veillees: true,
    fetes: &FETES,
    entre_fetes: 8,
    main_levee: true,
    corvee: Some((CORVEE, JOUR_DE_CORVEE)),
    contes: &CONTES,
    merci: TOURTE_NOIX,
    prix: &[(FRANC, 12), (CHOCOLAT_LAIT, 2)],
    parler: Some(&PARLER),
};

static PARLER: Parler = Parler {
    salut: |seed, x, z, heure, g| {
        let (l, autre) = super::langues::parlees(seed, x, z, g);
        // Qui parle deux langues salue tantot dans l'une, tantot dans l'autre.
        let l = autre.filter(|_| hash(g as i32, (heure / 1200.0) as i32, 0, 11) % 2 == 0).unwrap_or(l);
        super::langues::salut(l, super::colonne(seed, x, z).1, heure, g)
    },
    salut_au: |lieu, heure, g| {
        // Berne et l'Emmental ont leur salut.
        let p = if lieu.region == *b"BE" { super::contrees::EMMENTAL } else { super::contrees::ALPAGE };
        super::langues::salut(crate::planete::bourgs::langue(lieu), p, heure, g)
    },
    village: super::langues::nom_du_village,
    enseigne: |seed, x, z, fr| super::langues::enseigne(super::langues::ici(seed, x, z), fr),
};

#[cfg(test)]
mod tests {
    use super::*;

    /// G10 : chaque projet se batit avec des blocs qu'on peut poser, et tient dans un terrain de village.
    #[test]
    fn les_projets_tiennent_au_village() {
        for (k, nom) in PROJETS.iter().enumerate() {
            let q = projet(k, 5);
            assert!(q.dim[0] <= 20 && q.dim[2] <= 20, "{nom} : {:?}", q.dim);
            assert!(crate::villages::blocs(&q, [0, 0], 100, 0).len() > 60, "{nom}");
        }
        assert_eq!(COMMUNE.votables(), 5);
        assert!((1..=64).filter(|j| COMMUNE.jour_de_corvee(*j)).eq([27]));
    }

    /// G12 : un cycle de soixante-quatre jours passe les huit fetes, chacune son decor ; la poya et la desalpe tombent
    /// quand les troupeaux marchent.
    #[test]
    fn huit_fetes_dans_l_annee() {
        let mut vues = Vec::new();
        for jour in 1..=64u64 {
            if let Some(k) = COMMUNE.rang_de_la_fete(jour) {
                vues.push(k);
                let d = decor(k, 9);
                assert!(d.len() >= 6 && d.iter().all(|m| m.a[0].abs() <= 12 && m.a[1].abs() <= 12 && m.blocs[0].0 == [0, 0, 0] || k == BONHOMME), "{}", FETES[k].nom);
                let s = super::super::alpage::saison(jour);
                assert_eq!(k == POYA, s == super::super::alpage::Saison::Poya && jour % 8 == 0);
                assert_eq!(k == DESALPE, s == super::super::alpage::Saison::Desalpe && jour % 8 == 0);
            }
        }
        vues.sort();
        assert_eq!(vues, (0..8).collect::<Vec<_>>());
        for f in &FETES {
            assert!(f.air.is_some() && !f.dons.is_empty());
        }
    }

    /// Les airs tiennent dans les vingt-cinq notes, et durent assez pour qu'on les reconnaisse.
    #[test]
    fn les_airs_se_jouent() {
        for a in &airs::AIRS {
            assert!(a.notes.iter().all(|n| (n.0 <= 24 || n.0 == airs::TU) && n.1 > 0));
            let long: u64 = a.notes.iter().map(|n| n.1 as u64 * a.pas).sum();
            assert!((100..1200).contains(&long), "{} : {long}", a.nom);
        }
    }

    /// Les passeurs habitent des sortes de villages qui existent.
    #[test]
    fn les_passeurs_ont_leur_village() {
        for p in &PASSEURS {
            assert!(p.sortes.iter().all(|m| super::super::villages::SORTES.iter().any(|s| s.mot() == *m)), "{}", p.nom);
        }
    }
}

//! Ce que les gens d'Amerique batissent sous les yeux du joueur (lots H12 a H14) : le chapiteau du cirque, les batiments
//! que la reunion du village vote, le decor des huit fetes. Le serveur pose ces blocs un par un, dans l'air seulement, et
//! ne reprend que les siens (voir `server/src/commune.rs` et `server/src/fetes.rs`).
use super::airs;
use super::villages::{self, Maquette, MZ, X, Z};
use crate::apport::*;
use crate::blocks::*;
use crate::fetes::{Commune, Conte, Fete, Jeu, Montage, BANJO_VOIX, CLOCHETTES, CUIVRE};
use crate::util::hash;
use crate::woods as w;

const ROUGE: usize = 14;

// ---------------------------------------------------------------------------------------------- le cirque

/// La moitie de la largeur du chapiteau.
pub const CHAPITEAU: i32 = 13;
/// Le rayon de la piste.
pub const PISTE: f64 = 4.5;

/// Le chapiteau : une tente ronde rayee de rouge et de blanc, deux mats, la piste et ses gradins, les lanternes, un
/// comptoir de gourmandises.
pub fn chapiteau() -> Maquette {
    let n = CHAPITEAU * 2 + 1;
    let mut q = Maquette::new(n, 17, n);
    let (rouge, blanc) = (crate::dyes::wool(ROUGE as u8), crate::dyes::wool(0));
    let c = CHAPITEAU as f64;
    for z in 0..n {
        for x in 0..n {
            let (dx, dz) = (x as f64 - c, z as f64 - c);
            let d = dx.hypot(dz);
            let raie = ((dz.atan2(dx) / std::f64::consts::TAU * 16.0).floor() as i32).rem_euclid(2) == 0;
            let toile = if raie { rouge } else { blanc };
            // Quatre entrees, une par cote.
            let entree = dx.abs() <= 1.0 || dz.abs() <= 1.0;
            if (11.5..12.6).contains(&d) {
                for y in 1..=5 {
                    if !entree || y >= 4 {
                        q.mets(x, y, z, toile);
                    }
                }
            }
            // Le toit, en pente douce puis raide, jusqu'au faite.
            if d < 13.2 {
                let y = 5 + ((13.2 - d) * 0.72) as i32;
                q.mets(x, y, z, if d > 12.3 { if raie { blanc } else { rouge } } else { toile });
            }
            // La piste : une margelle basse, ouverte aux quatre vents.
            if (4.6..5.6).contains(&d) && !entree {
                q.mets(x, 1, z, w::slab(w::HICKORY));
            }
            // Deux rangs de gradins.
            if !entree {
                let dir = if dx.abs() > dz.abs() { if dx > 0.0 { 0 } else { 1 } } else if dz > 0.0 { 2 } else { 3 };
                if (7.6..8.6).contains(&d) {
                    q.met(x, 1, z, w::stairs(w::PIN_LONG), dir);
                } else if (9.2..10.2).contains(&d) {
                    q.mets(x, 1, z, w::planks(w::PIN_LONG));
                    q.met(x, 2, z, w::stairs(w::PIN_LONG), dir);
                }
            }
        }
    }
    let m = CHAPITEAU;
    // Le grand mat, son drapeau, les lanternes.
    q.plein([m, 1, m], [m, 14, m], w::fence(w::HICKORY));
    q.mets(m, 15, m, crate::dyes::wool(4));
    q.mets(m + 1, 15, m, crate::dyes::wool(4));
    for (x, z) in [(4, 4), (4, -4), (-4, 4), (-4, -4), (8, 0), (-8, 0), (0, 8), (0, -8)] {
        let d = (x as f64).hypot(z as f64);
        let toit = 5 + ((13.2 - d) * 0.72) as i32;
        q.mets(m + x, toit - 1, m + z, IRON_CHAIN);
        q.met(m + x, toit - 2, m + z, LANTERN, 1);
    }
    // Le comptoir, pres d'une entree.
    q.met(m + 3, 1, 2, PLAN_CUISINE, MZ);
    q.met(m + 4, 1, 2, PLAN_CUISINE, MZ);
    q.met(m + 5, 1, 3, FRITEUSE, MZ);
    q
}

// ------------------------------------------------------------------------------------ ce que vote la reunion

/// Le kiosque a musique : un plancher a six pans, huit poteaux, un toit pointu, une lanterne.
fn kiosque() -> Maquette {
    let mut q = Maquette::new(9, 9, 9);
    let blanc = w::fence(w::BOULEAU_PAPIER);
    for z in 0..9i32 {
        for x in 0..9i32 {
            let d = (x - 4).abs().max((z - 4).abs()).max(((x - 4).abs() + (z - 4).abs()) * 2 / 3);
            if d <= 4 {
                q.mets(x, 1, z, w::slab(w::BOULEAU_PAPIER));
            }
            if d == 4 && !(x == 4 && z < 4) {
                q.mets(x, 2, z, blanc);
            }
            if d <= 4 {
                q.mets(x, 6 + (4 - d) / 2, z, if d == 4 { w::slab(w::SEQUOIA) } else { w::planks(w::SEQUOIA) });
            }
        }
    }
    for (x, z) in [(1, 1), (7, 1), (1, 7), (7, 7), (0, 4), (8, 4), (4, 8)] {
        q.plein([x, 2, z], [x, 5, z], blanc);
    }
    q.met(4, 7, 4, LANTERN, 1);
    q.mets(4, 8, 4, w::planks(w::SEQUOIA));
    for (x, m) in [(2, X), (6, 1)] {
        q.met(x, 2, 5, BANC, m);
    }
    q
}

/// Ce que la reunion du village peut voter : le nom dit a tous, en francais (voir `dits`).
pub const PROJETS: [&str; 5] = ["une grange", "un kiosque à musique", "une maison", "une éolienne", "un château d'eau"];

pub fn projet(k: usize, g: u32) -> Maquette {
    match k {
        0 => villages::grange(),
        1 => kiosque(),
        2 => villages::maison([0u8, 4, 3, 8, 5, 11, 13][(g % 7) as usize], g),
        3 => villages::eolienne(),
        _ => villages::chateau_d_eau(),
    }
}

// ------------------------------------------------------------------------------------------- les huit fetes

pub const MARDI_GRAS: usize = 0;
pub const FOIRE: usize = 1;
pub const JUNETEENTH: usize = 2;
pub const QUATRE_JUILLET: usize = 3;
pub const MOISSONS: usize = 4;
pub const HALLOWEEN: usize = 5;
pub const THANKSGIVING: usize = 6;
pub const NOEL: usize = 7;

/// Les huit, dans l'ordre ou elles reviennent : une pleine lune tous les huit jours.
pub static FETES: [Fete; 8] = [
    Fete { nom: "Mardi gras", mot: "Le défilé passe ! Des colliers pleuvent des balcons : attrapez-les.", dons: &[(COLLIER_PERLES, 1), (BEIGNETS, 2)], air: Some((airs::SAINTS, CUIVRE)), jeu: Jeu::Defile(COLLIER_PERLES), decor: |g| decor(MARDI_GRAS, g), memoire: None },
    Fete { nom: "Foire du comté", mot: "Trois concours à la coupe : la plus grosse courge, la meilleure tarte, la plus belle vache.", dons: &[(POMME_AMOUR, 1)], air: Some((airs::MATCH, BANJO_VOIX)), jeu: Jeu::Foire, decor: |g| decor(FOIRE, g), memoire: None },
    Fete { nom: "Juneteenth", mot: "On fête la liberté, dite au Texas le 19 juin 1865. La table est mise pour tous.", dons: &[(TRAVERS, 2), (SODA, 1)], air: Some((airs::SAINTS, CUIVRE)), jeu: Jeu::Repas, decor: |g| decor(JUNETEENTH, g), memoire: None },
    Fete { nom: "4 Juillet", mot: "Fanfare et barbecue ; à la tombée du soir, levez les yeux.", dons: &[(HOT_DOG, 2)], air: Some((airs::YANKEE, CUIVRE)), jeu: Jeu::Artifice(&[14, 0, 11]), decor: |g| decor(QUATRE_JUILLET, g), memoire: None },
    Fete { nom: "Fête des moissons", mot: "Maïs, haricot et courge ont poussé ensemble. Ce soir, on danse.", dons: &[(SOUPE_TROIS_SOEURS, 1)], air: Some((airs::CLEMENTINE, BANJO_VOIX)), jeu: Jeu::Repas, decor: |g| decor(MOISSONS, g), memoire: None },
    // Halloween : le vent et les rires suffisent.
    Fete { nom: "Halloween", mot: "Frappez aux portes : les habitants ont des bonbons. Gare aux monstres, ils se déguisent aussi.", dons: &[(BONBONS, 3)], air: None, jeu: Jeu::Masques, decor: |g| decor(HALLOWEEN, g), memoire: None },
    Fete {
        nom: "Thanksgiving",
        mot: "La table est longue : asseyez-vous et partagez la dinde.",
        dons: &[(DINDE_ROTIE, 1), (TARTE_COURGE, 1)],
        air: Some((airs::SIMPLE, BANJO_VOIX)),
        jeu: Jeu::Repas,
        decor: |g| decor(THANKSGIVING, g),
        // Ce que ce jour a de triste pour les Wampanoag : leur voix ne parle qu'une fois relue par eux (voir `nations`).
        memoire: Some((super::nations::ouvertes, "Un voisin wampanoag vous dit : « Pour beaucoup des miens, ce jour est un jour de deuil. Nous étions là avant ce repas, et nous sommes encore là. »")),
    },
    Fete { nom: "Noël", mot: "Joyeux Noël ! Un paquet vous attend sous le sapin.", dons: &[(BONBONS, 4), (DOLLAR, 4)], air: Some((airs::CLOCHES, CLOCHETTES)), jeu: Jeu::Repas, decor: |g| decor(NOEL, g), memoire: None },
];

/// Les quatre recits des grandes plaines et des grands bois. La derniere phrase lance le defi.
pub static CONTES: [Conte; 4] = [
    Conte { defi: 0, phrases: &[
        "« John Henry était né un marteau à la main. C'est ce que disait sa mère, et elle avait mal aux bras rien que d'en parler. »",
        "« Un homme noir, libre, le plus fort du chemin de fer. Quand il frappait, on remettait sa montre à l'heure trois vallées plus loin. »",
        "« Un jour, la compagnie apporte une foreuse à vapeur. Le contremaître dit : plus besoin d'hommes. John Henry dit : on verra. »",
        "« Du lever au coucher, la machine d'un côté, lui de l'autre. La montagne en a perdu une dent. »",
        "« Il a gagné. Et il s'est couché là, le marteau contre lui, fatigué pour toujours. Les trains passent encore dans son tunnel. »",
        "« Et toi ? La machine perce cent vingt blocs en cinq minutes. Tu fais mieux ? »",
    ] },
    Conte { defi: 1, phrases: &[
        "« Paul Bunyan ? Il a fallu cinq cigognes pour le livrer. Il se peignait la barbe avec un pin. »",
        "« Son bœuf Babe était bleu, parce que cet hiver-là, la neige aussi était bleue. Ses pas ont fait les dix mille lacs. »",
        "« Le matin, il faisait ses crêpes sur une poêle si grande qu'on la graissait en patins, un jambon sous chaque pied. »",
        "« Il a coupé le Dakota en une semaine. Le lundi, il avait un peu mal à la tête. »",
        "« Il fait moins froid depuis, mais les arbres ont gardé la peur : écoutez-les craquer. »",
        "« Soixante-quatre troncs de géants, et je dirai ton nom après le sien. »",
    ] },
    Conte { defi: 2, phrases: &[
        "« Johnny Appleseed marchait pieds nus, une casserole sur la tête, un sac de pépins sur l'épaule. »",
        "« Celui-là a vraiment vécu : il s'appelait John Chapman, il venait du Massachusetts. »",
        "« Il plantait, il faisait une barrière, il repartait. Dix ans après, quelqu'un ouvrait sa porte sur un verger. »",
        "« On dit qu'il a éteint son feu une nuit, parce que les moustiques s'y brûlaient. »",
        "« Ses pommes étaient aigres comme tout. On en faisait du cidre, et personne ne s'en est plaint. »",
        "« Dix pommiers. Pas pour toi : pour celui qui passera. »",
    ] },
    Conte { defi: 3, phrases: &[
        "« Pecos Bill est tombé du chariot à un an. Les coyotes l'ont élevé. Il a cru longtemps qu'il en était un. »",
        "« Son fouet était un serpent à sonnette. Vivant, oui. Ils s'entendaient bien. »",
        "« Une année de sécheresse, il a pris une tornade au lasso et l'a chevauchée jusqu'à ce qu'elle pleure. »",
        "« Ça a fait le golfe de Californie. Enfin, c'est ce qu'il a dit, et qui allait le contredire ? »",
        "« Son cheval s'appelait Faiseur-de-veuves. Personne d'autre n'est resté dessus assez longtemps pour le raconter. »",
        "« Deux montures sauvages, à toi tout seul, et je te compte parmi les siens. »",
    ] },
];

/// Ce que vivent les villes d'Amerique.
pub static COMMUNE: Commune = Commune { projets: &PROJETS, projet, cirque: true, veillees: true, fetes: &FETES, entre_fetes: 8, main_levee: false, corvee: None, contes: &CONTES, merci: TARTE_POMMES, prix: &[(DOLLAR, 12), (TARTE_PECANS, 2)], parler: None };

/// Le rang de la fete de ce jour, s'il y en a une.
pub fn fete(jour: u64) -> Option<usize> {
    COMMUNE.rang_de_la_fete(jour)
}

/// Un mat et son fanion de deux couleurs.
fn mat(a: [i32; 2], haut: B, bas: B) -> Montage {
    let f = w::fence(w::HICKORY);
    Montage { a, blocs: vec![([0, 0, 0], f, 0), ([0, 1, 0], f, 0), ([0, 2, 0], bas, 0), ([0, 3, 0], haut, 0)] }
}

/// Une table servie, et ses bancs.
fn table(a: [i32; 2], plat: bool) -> Montage {
    let mut b = vec![([0, 0, 0], TABLE_FERME, 0), ([1, 0, 0], TABLE_FERME, 0), ([0, 0, 1], BANC, MZ), ([1, 0, 1], BANC, MZ), ([0, 0, -1], BANC, Z), ([1, 0, -1], BANC, Z)];
    b.push(if plat { ([0, 1, 0], FESTIN, 0) } else { ([0, 1, 0], LAMPE_PETROLE, 0) });
    Montage { a, blocs: b }
}

/// Ce qui habille la place ce jour-la. Le tour de la place est en rayon 7 : on y laisse passer les gens.
pub fn decor(f: usize, g: u32) -> Vec<Montage> {
    let laine = |c: u8| crate::dyes::wool(c);
    // Les couleurs des fanions de chaque fete.
    let [a, b] = [[10u8, 4], [14, 0], [14, 15], [14, 11], [1, 12], [1, 15], [12, 1], [13, 14]][f];
    let mut v: Vec<Montage> = [[-6, -6], [6, -6], [-6, 6], [6, 6], [0, -7], [0, 7]].into_iter().enumerate().map(|(k, p)| if k % 2 == 0 { mat(p, laine(a), laine(b)) } else { mat(p, laine(b), laine(a)) }).collect();
    match f {
        FOIRE => {
            v.push(Montage { a: [-5, -3], blocs: vec![([0, 0, 0], PLAN_CUISINE, X), ([0, 0, 1], PLAN_CUISINE, X), ([0, 0, 2], PLAN_CUISINE, X), ([0, 1, 1], COUPE, 0)] });
            v.push(Montage { a: [5, 3], blocs: vec![([0, 0, 0], BOTTE_BLE, 0), ([0, 1, 0], KABOCHA, 0)] });
        }
        HALLOWEEN => {
            for k in 0..10 {
                let t = k as f64 / 10.0 * std::f64::consts::TAU;
                v.push(Montage { a: [(t.cos() * 7.5) as i32, (t.sin() * 7.5) as i32], blocs: vec![([0, 0, 0], KABOCHA_LANTERN, (hash(k, 0xA110, 0, g) % 4) as u8)] });
            }
            v.push(Montage { a: [-4, 4], blocs: vec![([0, 0, 0], EPOUVANTAIL, X), ([0, 1, 0], EPOUVANTAIL, X | DOOR_UPPER)] });
        }
        MOISSONS => {
            for p in [[-5, 2], [5, -2], [-2, 5]] {
                v.push(Montage { a: p, blocs: vec![([0, 0, 0], BOTTE_BLE, 0), ([0, 1, 0], KABOCHA, 0)] });
            }
        }
        NOEL => {
            // Le sapin, ses lanternes, la neige sur la place.
            let mut s = vec![([0, 0, 0], w::log(w::SUGI), 0)];
            for (y, r) in [(1, 2i32), (2, 2), (3, 1), (4, 1), (5, 0)] {
                for z in -r..=r {
                    for x in -r..=r {
                        if x.abs() + z.abs() <= r + (y % 2) && (x, z) != (0, 0) {
                            s.push(([x, y, z], w::leaves(w::SUGI), 0));
                        }
                    }
                }
                s.push(([0, y, 0], if y == 5 { w::leaves(w::SUGI) } else { w::log(w::SUGI) }, 0));
            }
            for (x, z) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
                s.push(([x, 3, z], LANTERN, 0));
            }
            s.push(([0, 6, 0], ENSEIGNE_DOREE, 0));
            v.push(Montage { a: [-4, 4], blocs: s });
            for k in 0..70 {
                let (x, z) = ((hash(k, 1, 0xA0E1, g) % 25) as i32 - 12, (hash(k, 2, 0xA0E1, g) % 25) as i32 - 12);
                v.push(Montage { a: [x, z], blocs: vec![([0, 0, 0], SNOW_LAYER, 0)] });
            }
        }
        _ => {}
    }
    if f != FOIRE {
        // Un repas en commun : c'est toujours la qu'on se retrouve.
        v.push(table([4, 5], true));
        v.push(table([-5, -5], matches!(f, THANKSGIVING | JUNETEENTH)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;
    use crate::villages::{blocs, emprise, terrain_libre};

    #[test]
    fn les_ouvrages_se_posent_de_bas_en_haut() {
        for (k, nom) in PROJETS.iter().enumerate() {
            let q = projet(k, 3);
            for rot in 0..4 {
                let v = blocs(&q, [100, -40], 70, rot);
                let [l, p] = emprise(&q, rot);
                assert!(v.len() > 40, "{nom}");
                assert!(v.iter().all(|(c, b, _)| (100..100 + l).contains(&c[0]) && (-40..-40 + p).contains(&c[2]) && c[1] >= 70 && *b != AIR && *b != CHEST));
                assert!(v.windows(2).all(|a| a[0].0[1] <= a[1].0[1]));
            }
        }
        let c = chapiteau();
        let v = blocs(&c, [0, 0], 64, 0);
        // On y entre par quatre cotes, et l'on s'y tient debout.
        for p in [[13, 65, 1], [13, 66, 1], [1, 65, 13], [25, 65, 13], [13, 65, 25], [13, 65, 11]] {
            assert!(!v.iter().any(|b| b.0 == p), "{p:?}");
        }
    }

    /// H14 : le cycle fait soixante-quatre jours et passe par les huit fetes.
    #[test]
    fn huit_fetes_en_soixante_quatre_jours() {
        let vues: Vec<usize> = (1..=64).filter_map(fete).collect();
        assert_eq!(vues, vec![1, 2, 3, 4, 5, 6, 7, 0]);
        for f in 0..8 {
            let d = decor(f, 9);
            assert!(d.len() >= 7, "{}", FETES[f].nom);
            // Rien sur la cloche du milieu.
            for m in &d {
                for (p, ..) in m.blocs.iter().filter(|b| b.1 != SNOW_LAYER) {
                    assert!((m.a[0] + p[0]).abs().max((m.a[1] + p[2]).abs()) >= 2, "{} {p:?}", FETES[f].nom);
                }
            }
        }
    }

    /// Chaque ville a de la place autour d'elle pour un cirque ou une grange.
    #[test]
    fn il_y_a_de_la_place_au_bord_des_villes() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::USA);
        let villes = villages::villes(seed, -5000, -5000, 5000, 5000);
        let n = CHAPITEAU * 2 + 1;
        let (cirque, grange) = (villes.iter().filter(|v| terrain_libre(seed, v, [n, n], 1, &[]).is_some()).count(), villes.iter().filter(|v| terrain_libre(seed, v, [17, 15], 1, &[]).is_some()).count());
        assert!(villes.len() > 20 && cirque * 10 > villes.len() * 7 && grange * 10 > villes.len() * 9, "{} villes, {cirque} cirques, {grange} granges", villes.len());
    }
}

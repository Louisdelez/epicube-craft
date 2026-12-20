//! Lot F1 du plan de la Suisse : les USA sont figes. Des mondes les contiennent deja ; ce qu'on rend commun a tous les
//! pays ne doit pas y deplacer un seul bloc. Chaque ligne de `VUES` est l'empreinte (les seize chiffres de tete d'un
//! SHA-256) d'un morceau du pays : une ligne qui change dit ou regarder.
//!
//! Si l'on change les USA expres : `cargo test -p shared -- --ignored relever_les_usa --nocapture` redonne la table.
use super::villages::{self, Maquette, Village, SORTES};
use super::{donjons, grottes, haltes, merveilles};
use crate::gen::Seed;
use crate::terre::{graine, USA};
use crate::util::{en_parallele, Rng};

/// Relevees le 20 decembre 2026, avant de rendre quoi que ce soit commun.
const VUES: &[(&str, &str)] = &[
    ("relief de la graine 7", "369eed0c75a998c7"),
    ("relief de la graine -4815162342", "c7b07790e059a089"),
    ("plan : ville de la prairie", "cc78d3ddbe16c8e3"),
    ("plan : port baleinier", "6234e742c6c33a79"),
    ("plan : village de Nouvelle-Angleterre", "b057454a501008a1"),
    ("plan : hameau des Appalaches", "295d2ee54b607b08"),
    ("plan : quartier créole", "766b4aa91ff10080"),
    ("plan : ville du Far West", "23d9d6103facd1a9"),
    ("plan : camp de mineurs", "c0ed6987e050f529"),
    ("plan : rancho", "56cb2c59db38c257"),
    ("plan : village de la vallée centrale", "2690d586c42d1f6e"),
    ("plan : quartier japonais", "c2ba6cdfc6f548e5"),
    ("plan : quartier chinois", "9bc6f03499c6954e"),
    ("plan : ville art déco", "3f62da4324cfe782"),
    ("plan : village haudenosaunee", "cb58473dc2d8330b"),
    ("plan : village wampanoag", "0fe9417b42ca1607"),
    ("plan : village ojibwé", "1b1051d09a4cbbc6"),
    ("plan : ville cherokee", "9b9e51d619675384"),
    ("plan : camp séminole", "e8bf5b2e44035eb4"),
    ("plan : campement lakota", "46cd419e3449717b"),
    ("plan : campement cheyenne", "e73b7ed21562baa5"),
    ("plan : village mandan et hidatsa", "dcefad5c44801e76"),
    ("plan : village pueblo", "ecce6b2e66cff39f"),
    ("plan : foyers diné", "cc5b65b1fcd21bb1"),
    ("plan : village makah", "9b39e6dd20316b48"),
    ("plan : village chinook", "2d2b234f6d28c3c2"),
    ("maquette 3 : phare", "80d4e06b10415593"),
    ("maquette 3 : baleinier_echoue", "2cb5260bcd127a01"),
    ("maquette 3 : pont_couvert", "06ff0977388c0bb4"),
    ("maquette 3 : cabane_de_trappeur", "f0cc654e9c2d4c25"),
    ("maquette 3 : village_des_falaises", "fdbe60901f6cda80"),
    ("maquette 3 : fort_abandonne", "1cab4033d7db55ad"),
    ("maquette 3 : ranch", "e6a1d7e82b77db08"),
    ("maquette 3 : observatoire", "f5bcf74aff405970"),
    ("maquette 3 : labyrinthe_de_mais", "46d41ff34376553a"),
    ("maquette 3 : chariots_en_cercle", "4e9a33bb627cb52a"),
    ("maquette 3 : station_service", "a454c527079e46ce"),
    ("maquette 3 : moulin", "ca88af71f106e081"),
    ("maquette 3 : tour_a_eau", "ddce72a8ec21d9ff"),
    ("maquette 3 : grange", "5b9f189013b07ee8"),
    ("maquette 3 : epave", "f18be355bb490910"),
    ("maquette 3 : ville_fantome", "52572a94eac6acc4"),
    ("maquette 3 : mine_d_or", "06ae6cb768acc668"),
    ("maquette 3 : galion_des_noyes", "faa3548bbc737e26"),
    ("maquette 3 : tunnel_de_john_henry", "839437c98bdd7a58"),
    ("maquette 3 : metro_abandonne", "e866aac8fde40538"),
    ("maquette 1511459757 : phare", "80d4e06b10415593"),
    ("maquette 1511459757 : baleinier_echoue", "3ff5c80bfb8781b2"),
    ("maquette 1511459757 : pont_couvert", "06ff0977388c0bb4"),
    ("maquette 1511459757 : cabane_de_trappeur", "f0cc654e9c2d4c25"),
    ("maquette 1511459757 : village_des_falaises", "997ba01ab05189c0"),
    ("maquette 1511459757 : fort_abandonne", "c6df4a108e58858d"),
    ("maquette 1511459757 : ranch", "e6a1d7e82b77db08"),
    ("maquette 1511459757 : observatoire", "f5bcf74aff405970"),
    ("maquette 1511459757 : labyrinthe_de_mais", "4bb3891dfa8c2e39"),
    ("maquette 1511459757 : chariots_en_cercle", "4e9a33bb627cb52a"),
    ("maquette 1511459757 : station_service", "a454c527079e46ce"),
    ("maquette 1511459757 : moulin", "413fb49f5f0412ae"),
    ("maquette 1511459757 : tour_a_eau", "ddce72a8ec21d9ff"),
    ("maquette 1511459757 : grange", "5b9f189013b07ee8"),
    ("maquette 1511459757 : epave", "8839e31f7d3b2768"),
    ("maquette 1511459757 : ville_fantome", "6037efd0878fd759"),
    ("maquette 1511459757 : mine_d_or", "cbce250b348eb25f"),
    ("maquette 1511459757 : galion_des_noyes", "270323bc194f8cd7"),
    ("maquette 1511459757 : tunnel_de_john_henry", "53295b9e23dd41dc"),
    ("maquette 1511459757 : metro_abandonne", "37738ebae6d9015e"),
    ("pose en Some([-4264, -152]) : ville de la prairie", "fdfbe7397196f211"),
    ("pose en Some([88, 1272]) : port baleinier", "dac8489fdce1fa12"),
    ("pose en Some([-3432, -1560]) : village de Nouvelle-Angleterre", "443b8ef8f67777ae"),
    ("pose en Some([-2952, -248]) : hameau des Appalaches", "24cd0f9dec3d571b"),
    ("pose en Some([-3144, 1448]) : quartier créole", "b0417496d6c749b9"),
    ("pose en Some([-5256, 408]) : ville du Far West", "53f2e3713a8790b4"),
    ("pose en Some([-6312, 216]) : camp de mineurs", "5ecd59e39a6ee530"),
    ("pose en Some([-4760, 1480]) : rancho", "7963acdae8e85c02"),
    ("pose en Some([-9464, 1656]) : village de la vallée centrale", "ef92a9cbc9fb63ef"),
    ("pose en Some([-9720, 136]) : quartier japonais", "04dea14baec41c69"),
    ("pose en Some([-9384, -3784]) : quartier chinois", "4afe107c6c37eaae"),
    ("pose en Some([-4152, 1224]) : ville art déco", "938a187c38e224cb"),
    ("pose en Some([-3512, -1812]) : phare", "93198cceaec3dcf2"),
    ("pose en Some([-9912, 72]) : baleinier_echoue", "ad5fef3903ed4029"),
    ("pose en Some([-4248, 776]) : pont_couvert", "1f2e7d18927ca562"),
    ("pose en Some([-5512, -408]) : cabane_de_trappeur", "28cb244a32223374"),
    ("pose en Some([-7000, -168]) : village_des_falaises", "8ac12f6a021a5f10"),
    ("pose en Some([-4696, 296]) : fort_abandonne", "1ac8b3ec26b021f6"),
    ("pose en Some([-5112, 56]) : ranch", "4d7137c841bfbdb2"),
    ("pose en Some([-7032, -824]) : observatoire", "d55003355642633f"),
    ("pose en Some([-4504, -616]) : labyrinthe_de_mais", "f52fe7a61214232d"),
    ("pose en Some([-4920, -184]) : chariots_en_cercle", "266633c1f3b02bd5"),
    ("pose en Some([-3736, 520]) : station_service", "c7f2ddcc904875c8"),
    ("pose en Some([-2624, 664]) : moulin", "4bef4bbb47c2fbd8"),
    ("pose en Some([-4888, 104]) : tour_a_eau", "0e414f1d9ff35830"),
    ("pose en Some([-4488, 328]) : grange", "646bf35c8f9c4627"),
    ("pose en Some([-3208, -1016]) : epave", "93397578650db4f3"),
    ("pose en Some([-7800, 1560]) : ville_fantome", "2bafcd7bf96309a3"),
    ("pose en Some([-5896, 408]) : mine_d_or", "386033c5b35dfff5"),
    ("pose en Some([-3480, 2040]) : galion_des_noyes", "bb2ddb13c2b55ed7"),
    ("pose en Some([-1416, 152]) : tunnel_de_john_henry", "09c644674e2bfc71"),
    ("pose en Some([-8381, 185]) : grande_arche", "567877912ad3e9ac"),
    ("pose en Some([-6453, -183]) : grand_geyser", "ea10b233a4743a2f"),
    ("pose en Some([-1973, 4044]) : caverne", "b08b90405e44904d"),
    ("pose en Some([-5025, 165]) : tour_de_basalte", "666d05d8e918a51f"),
    ("pose en Some([-2511, -232]) : fer_a_cheval", "b259a8297613ad48"),
    ("pose en Some([-5304, 969]) : grotte", "e4963a614d45d767"),
    ("pose en Some([-8650, -2596]) : tube_de_lave", "bdf1baff860f0cb5"),
    ("pose en Some([-8637, 546]) : mine_d_or", "f304f7a2b55e8391"),
];

fn empreinte(octets: &[u8]) -> String {
    crate::mods::hex(&crate::mods::hash_of(octets))[..16].to_string()
}

/// Les octets d'une suite de chunks, chacun reduit a son empreinte.
fn chunks(seed: Seed, places: &[(i32, i32)]) -> Vec<u8> {
    en_parallele(places, |&(x, z)| crate::mods::hash_of(&crate::gen::generate(USA, seed, x, z).encode())).concat()
}

/// Les chunks a `r` chunks au plus autour d'un point.
fn autour(p: [i32; 3], r: i32) -> Vec<(i32, i32)> {
    let (cx, cz) = (p[0].div_euclid(16), p[2].div_euclid(16));
    (-r..=r).flat_map(|a| (-r..=r).map(move |b| (cx + a, cz + b))).collect()
}

fn maquette(out: &mut Vec<u8>, q: &Maquette) {
    out.extend(format!("{:?}{:?}{:?}{:?}{}{}{}", q.dim, q.textes, q.betes, q.metier, q.toit, q.creux, q.leger).bytes());
    for c in &q.cases {
        let (b, m) = c.map_or((u32::MAX, 0), |(b, m)| (b as u32, m));
        out.extend(b.to_le_bytes());
        out.push(m);
    }
}

/// Un village entier : sa place, ses rues, ses lampes, et chaque case de chaque batiment.
fn village(v: &Village) -> Vec<u8> {
    let mut out = format!("{}{:?}{:?}{:?}", v.sorte.nom, v.site, v.rues, v.lampes).into_bytes();
    for b in &v.batis {
        out.extend(format!("{:?}{}{:?}{:?}", b.pose.origin, b.pose.rot, b.pose.lo, b.pose.hi).bytes());
        maquette(&mut out, &b.maquette);
    }
    out
}

fn relever() -> Vec<(String, String)> {
    let seed = graine(Seed::current(7), USA);
    let mut v: Vec<(String, Vec<u8>)> = Vec::new();
    // Mille chunks au hasard, d'un ocean a l'autre, sur deux graines.
    for (g, n) in [(7, 700), (-4_815_162_342i64, 300)] {
        let mut rng = Rng::new(0x9a15 ^ g as u64);
        let l: Vec<(i32, i32)> = (0..n).map(|_| (rng.range(-900, 60), rng.range(-200, 200))).collect();
        v.push((format!("relief de la graine {g}"), chunks(graine(Seed::new64(g, crate::gen::GEN), USA), &l)));
    }
    // Chaque sorte de village, les nations comprises : batie d'office en deux endroits.
    let sortes: Vec<&'static villages::Sorte> = SORTES.iter().collect();
    for (s, o) in sortes.iter().zip(en_parallele(&sortes, |s| [(-3000, 40), (-7400, 900)].iter().flat_map(|&(x, z)| village(&villages::batir(seed, s, x, z))).collect::<Vec<u8>>())) {
        v.push((format!("plan : {}", s.nom), o));
    }
    // Les petits lieux et les donjons, batiment par batiment.
    for g in [3u32, 0x5A17_0BAD] {
        for (mot, q) in haltes::maquettes(g).into_iter().chain(donjons::maquettes(g)) {
            let mut o = Vec::new();
            maquette(&mut o, &q);
            v.push((format!("maquette {g} : {mot}"), o));
        }
    }
    // Puis les memes poses dans le monde, avec leur terrain, leurs fondations et leurs coffres.
    let ouverts: Vec<&'static villages::Sorte> = SORTES.iter().filter(|s| !s.nation()).collect();
    let places = en_parallele(&ouverts, |s| villages::chercher_sorte(seed, -5000, 0, 12_800, |t| std::ptr::eq(t, *s)));
    let mut poses: Vec<(String, Option<[i32; 3]>, i32)> = ouverts.iter().zip(places).map(|(s, p)| (s.nom.to_string(), p, 5)).collect();
    let mots: Vec<&'static str> = haltes::HALTES.iter().map(|h| h.mot).collect();
    poses.extend(mots.iter().zip(en_parallele(&mots, |m| haltes::chercher(seed, m, -5000, 0, 12_800))).map(|(m, p)| (m.to_string(), p, 2)));
    let mots: Vec<&'static str> = donjons::DONJONS.iter().map(|d| d.mot).collect();
    poses.extend(mots.iter().zip(en_parallele(&mots, |m| donjons::chercher(seed, m, -5000, 0, 12_800))).map(|(m, p)| (m.to_string(), p, 4)));
    poses.extend(merveilles::SORTES.iter().map(|s| (s.mot().to_string(), merveilles::chercher(seed, *s, -5000, 0), 3)));
    poses.extend(grottes::SORTES.iter().map(|s| (s.mot().to_string(), grottes::chercher(seed, *s, -5000, 0, 6000), 3)));
    for (nom, p, r) in poses {
        // Un lieu introuvable se fige aussi : il ne doit pas apparaitre tout seul.
        let o = p.map_or_else(Vec::new, |p| {
            let l = autour(p, r);
            let mut o = chunks(seed, &l);
            o.extend(l.iter().flat_map(|&(x, z)| format!("{:?}", villages::habitants(seed, x, z)).into_bytes()));
            o
        });
        v.push((format!("pose en {:?} : {nom}", p.map(|p| [p[0], p[2]])), o));
    }
    v.into_iter().map(|(n, o)| (n, empreinte(&o))).collect()
}

/// F1 : mille chunks, chaque village, chaque petit lieu, chaque donjon et chaque merveille des USA sont ceux du 20
/// decembre 2026.
#[test]
fn les_usa_n_ont_pas_bouge() {
    let vues = relever();
    let faux: Vec<String> = vues.iter().enumerate().filter(|(k, (n, e))| VUES.get(*k).is_none_or(|v| (v.0, v.1) != (n.as_str(), e.as_str()))).map(|(k, (n, e))| format!("{n} : {e}, attendu {:?}", VUES.get(k))).collect();
    assert!(faux.is_empty() && vues.len() == VUES.len(), "{} morceaux des USA ont change : {faux:#?}", faux.len());
}

/// Un seul bloc deplace se voit : dans un chunk, dans une maquette.
#[test]
fn un_seul_bloc_change_l_empreinte() {
    let seed = graine(Seed::current(7), USA);
    let mut c = crate::gen::generate(USA, seed, -300, 4);
    let avant = empreinte(&c.encode());
    let b = c.get(7, 40, 9);
    c.set(7, 40, 9, if b == crate::blocks::STONE { crate::blocks::DIRT } else { crate::blocks::STONE });
    assert_ne!(avant, empreinte(&c.encode()));
    let mut v = villages::batir(seed, &SORTES[0], -3000, 40);
    let avant = empreinte(&village(&v));
    let q = std::rc::Rc::get_mut(&mut v.batis[0].maquette).expect("une maquette a un seul proprietaire");
    let c = q.cases.iter().position(|c| c.is_some_and(|c| c.0 != crate::blocks::STONE)).unwrap();
    q.cases[c] = Some((crate::blocks::STONE, 0));
    assert_ne!(avant, empreinte(&village(&v)));
}

#[test]
#[ignore]
fn relever_les_usa() {
    for (n, e) in relever() {
        println!("    ({n:?}, {e:?}),");
    }
}

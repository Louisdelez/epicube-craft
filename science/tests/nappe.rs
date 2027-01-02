//! Les liquides a l'air libre contre les vraies lois : deversoir, orifice, vases communicants, rupture de barrage, lave, nappe de petrole.
use science::nappe::*;
use std::collections::HashMap;

struct Monde<F: Fn(P3) -> bool, R: Fn(P3) -> bool> {
    mur: F,
    reserve: R,
    eau: HashMap<P3, (f64, f64)>,
}
impl<F: Fn(P3) -> bool, R: Fn(P3) -> bool> Lieu for Monde<F, R> {
    fn case(&self, p: P3) -> Case {
        if (self.mur)(p) {
            Case::Mur
        } else if (self.reserve)(p) {
            Case::Reserve
        } else {
            self.eau.get(&p).map_or(Case::Libre, |x| Case::Repos(x.0, x.1))
        }
    }
}
fn monde<F: Fn(P3) -> bool>(mur: F) -> Monde<F, fn(P3) -> bool> {
    Monde { mur, reserve: |_| false, eau: HashMap::new() }
}
/// Ecrit dans le monde ce que la nappe montre.
fn ecrire(eau: &mut HashMap<P3, (f64, f64)>, x: &Puits, de: i32) {
    for k in 0..(de.max(x.montre) + 99) / 100 {
        let q = [x.p[0], x.p[1] + k, x.p[2]];
        match (x.montre - k * 100).clamp(0, 100) {
            0 => eau.remove(&q),
            n => eau.insert(q, (n as f64 / 100.0, x.liquide)),
        };
    }
}
fn pres(quoi: &str, x: f64, vrai: f64, a: f64) {
    println!("{quoi} : {x:.3} (vrai : {vrai:.3})");
    assert!((x / vrai - 1.0).abs() < a, "{quoi} : {x} au lieu de {vrai}");
}
fn tourner(n: &mut Nappe, m: &impl Lieu, l: &Liquide, s: f64) -> f64 {
    (0..(s / 0.05).round() as usize).map(|_| n.pas(m, l, 0.05).puise).sum()
}

/// Un etang calme, vu par ce qui flotte dessus ; autour, des berges a la cote un.
struct Etang<F: Fn(P3) -> bool> {
    niveau: std::cell::Cell<f64>,
    berge: F,
}
impl<F: Fn(P3) -> bool> Lieu for Etang<F> {
    fn case(&self, p: P3) -> Case {
        if p[1] < 1 { Case::Mur } else { Case::Libre }
    }
    fn creux(&self, p: P3) -> Option<f64> {
        (!(self.berge)(p)).then(|| p[1] as f64 - self.niveau.get())
    }
}

/// Dix metres cubes de petrole sur un lac calme s'etalent comme le dit la loi de Fay (1971), en racine quatrieme de g' V t2, ou l'eau porte
/// presque tout leur poids ; puis la nappe s'arrete, mince, et il n'en manque rien.
#[test]
fn une_nappe_de_petrole_s_etale_comme_le_dit_fay() {
    let m = Etang { niveau: 0.3.into(), berge: |_| false };
    let mut n = Nappe::default();
    (0..9).for_each(|k| assert_eq!(n.verser(&m, [k % 3, 1, k / 3], 10.0 / 9.0, 1.0), 0.0));
    let g = G * (1.0 - PETROLE.densite / EAU.densite);
    let mut t = 0.0;
    for but in [4.0, 8.0, 16.0f64] {
        tourner(&mut n, &m, &PETROLE, but - t);
        t = but;
        // Le rayon du disque egal qui aurait le meme moment.
        let r2 = n.puits.iter().map(|x| x.v * ((x.p[0] as f64 - 1.0).powi(2) + (x.p[2] as f64 - 1.0).powi(2) + 1.0 / 6.0)).sum::<f64>() / n.volume();
        pres(&format!("rayon apres {t} s"), (2.0 * r2).sqrt(), 1.14 * (g * 10.0 * t * t).powf(0.25), 0.28);
    }
    tourner(&mut n, &m, &PETROLE, 200.0);
    let haut = n.puits.iter().map(|x| x.v).fold(0.0, f64::max);
    println!("puis {:.1} cm au plus, {} actifs", haut * 100.0, n.actifs());
    assert!(haut < 0.045 && n.actifs() == 0);
    pres("volume", n.volume(), 10.0, 1e-9);
}

/// Dix centimetres de petrole sur un etang enferme entre ses berges : il n'en sort pas. L'eau monte, le souleve, et il passe par-dessus.
#[test]
fn l_eau_qui_monte_souleve_le_petrole() {
    let m = Etang { niveau: 0.4.into(), berge: |p| !(0..6).contains(&p[0]) || !(0..6).contains(&p[2]) };
    let mut n = Nappe::default();
    let dehors = |n: &Nappe| n.puits.iter().filter(|x| !(0..6).contains(&x.p[0]) || !(0..6).contains(&x.p[2])).map(|x| x.v).sum::<f64>();
    n.verser(&m, [2, 1, 3], 3.6, 1.0);
    tourner(&mut n, &m, &PETROLE, 60.0);
    let haut = n.au([0, 1, 0]).map_or(0.0, |x| x.surface());
    println!("surface a {haut:.3}, {:.3} m3 dehors", dehors(&n));
    assert!((haut - 0.5).abs() < 0.02 && dehors(&n) == 0.0);
    for k in 1..=55 {
        m.niveau.set(0.4 + k as f64 * 0.01);
        // (Le monde eveille chaque case de petrole dont l'eau a bouge.)
        (0..36).for_each(|k| n.eveiller(&m, [k % 6, 1, k / 6]));
        tourner(&mut n, &m, &PETROLE, 1.0);
    }
    tourner(&mut n, &m, &PETROLE, 120.0);
    // Il n'en reste dedans que les cinq centimetres qui tiennent sous le bord, et le film qu'un sol retient.
    let reste = n.volume() - dehors(&n);
    println!("l'eau a 0,95 : {reste:.2} m3 dedans, {:.2} dehors", dehors(&n));
    assert!((1.7..2.8).contains(&reste));
    pres("volume", n.volume(), 3.6, 1e-9);
}

/// Trois metres cubes verses dans un bassin de cent metres carres font trois centimetres, et plus rien ne bouge.
#[test]
fn un_bassin_se_remplit_de_ce_qu_on_y_verse() {
    let m = monde(|p| p[1] < 0 || !(0..10).contains(&p[0]) || !(0..10).contains(&p[2]));
    let mut n = Nappe::default();
    assert_eq!(n.verser(&m, [3, 0, 4], 3.0, 1.0), 0.0);
    tourner(&mut n, &m, &EAU, 90.0);
    pres("volume", n.volume(), 3.0, 1e-9);
    let (bas, haut) = n.puits.iter().fold((9.0f64, 0.0f64), |a, x| (a.0.min(x.v), a.1.max(x.v)));
    println!("entre {bas} et {haut}, {} puits, {} actifs", n.puits.len(), n.actifs());
    assert!(haut < 0.045 && bas > 0.015 && n.actifs() == 0);
}

/// Un seau renverse sur un sol plat ne couvre pas un pays : il laisse une flaque.
#[test]
fn un_seau_laisse_une_flaque() {
    let m = monde(|p| p[1] < 0);
    let mut n = Nappe::default();
    n.verser(&m, [0, 0, 0], 0.01, 1.0);
    n.verser(&m, [20, 0, 0], 1.0, 1.0);
    tourner(&mut n, &m, &EAU, 120.0);
    let pres_du_seau = n.puits.iter().filter(|x| x.p[0] < 8 && x.v > 0.001).count();
    let pres_du_cube = n.puits.iter().filter(|x| x.p[0] > 8 && x.v > 0.001).count();
    println!("le seau mouille {pres_du_seau} m2, le metre cube {pres_du_cube} m2 ; {} actifs", n.actifs());
    assert!(pres_du_seau <= 5 && (40..260).contains(&pres_du_cube) && n.actifs() == 0);
    pres("volume", n.volume(), 1.01, 1e-9);
}

/// Un feuillage ne tient pas l'eau : un metre cube verse sur un arbre le traverse, et finit au sol, tout entier.
#[test]
fn un_feuillage_laisse_passer_l_eau() {
    struct Arbre;
    impl Lieu for Arbre {
        fn case(&self, p: P3) -> Case {
            if p[1] < 0 || self.crible(p) || (p[0], p[2]) == (0, 0) && (0..6).contains(&p[1]) { Case::Mur } else { Case::Libre }
        }
        fn crible(&self, p: P3) -> bool {
            p[0].abs() <= 2 && p[2].abs() <= 2 && (4..7).contains(&p[1]) && ((p[0], p[2]) != (0, 0) || p[1] == 6)
        }
    }
    let mut n = Nappe::default();
    n.verser(&Arbre, [0, 7, 0], 1.0, 1.0);
    let dessus = |n: &Nappe| n.puits.iter().filter(|x| x.p[1] == 7).map(|x| x.v).sum::<f64>();
    tourner(&mut n, &Arbre, &EAU, 1.0);
    println!("apres une seconde : {:.3} m3 sur l'arbre, {} filets", dessus(&n), n.chutes.len());
    assert!(!n.chutes.is_empty() && n.chutes.iter().all(|c| c.y < 5.0));
    tourner(&mut n, &Arbre, &EAU, 30.0);
    println!("puis {:.4} m3, et {:.3} au sol", dessus(&n), n.puits.iter().filter(|x| x.p[1] == 0).map(|x| x.v).sum::<f64>());
    assert!(dessus(&n) < 0.02 && n.chutes.is_empty());
    pres("volume", n.volume(), 1.0, 1e-9);
}

/// Un grand lac passe un bord : 1,705 h^1,5 par metre de large (deversoir a seuil epais).
#[test]
fn le_bord_d_un_lac_debite_comme_un_deversoir() {
    for haut in [1, 2] {
        // Le lac tient x < 0, sa surface a la cote 10 ; le seuil est a 10 - haut, puis c'est le vide.
        let m = Monde { mur: move |p: P3| p[2] != 0 || (0..4).contains(&p[0]) && p[1] < 10 - haut || p[1] < -30 || p[0] < -3, reserve: |p| p[0] < 0 && p[1] < 10, eau: HashMap::new() };
        let mut n = Nappe::default();
        n.eveiller(&m, [0, 10 - haut, 0]);
        tourner(&mut n, &m, &EAU, 30.0);
        let q = tourner(&mut n, &m, &EAU, 10.0) / 10.0;
        // Quatre metres de seuil frottent un peu.
        pres(&format!("debit sous {haut} m"), q, 1.705 * (haut as f64 - 1.0 + RASE).powf(1.5), 0.15);
    }
}

/// Un trou d'un metre carre au pied d'une cuve : la vitesse de Torricelli, et le temps de vidange qui en decoule.
#[test]
fn une_cuve_se_vide_comme_torricelli() {
    // Cuve de 5 x 5, haute de 12, pleine sur 10 ; trou en x = 5, y = 0, z = 2 ; dehors, un vide.
    let m = monde(|p| {
        let cuve = (0..5).contains(&p[0]) && (0..5).contains(&p[2]) && p[1] >= 0;
        let trou = p[0] == 5 && p[1] == 0 && p[2] == 2;
        let dehors = p[0] > 5 && p[1] > -40;
        !(cuve || trou || dehors)
    });
    let mut n = Nappe::default();
    for x in 0..5 {
        for z in 0..5 {
            n.verser(&m, [x, 0, z], 10.0, 1.0);
        }
    }
    let dedans = |n: &Nappe| n.puits.iter().filter(|x| x.p[0] < 5).map(|x| x.v).sum::<f64>();
    tourner(&mut n, &m, &EAU, 1.0);
    let (v0, h0) = (dedans(&n), dedans(&n) / 25.0);
    tourner(&mut n, &m, &EAU, 1.0);
    let (v1, h1) = (dedans(&n), dedans(&n) / 25.0);
    let h = (h0 + h1) / 2.0 - 0.5;
    println!("de {v0:.1} a {v1:.1} m3");
    // Un trou de bord franc ne laisse passer que 60 a 80 % de ce que dit la vitesse : la veine se contracte.
    let k = (v0 - v1) / (2.0 * G * h).sqrt();
    println!("coefficient : {k:.2}");
    assert!((0.55..1.05).contains(&k));
}

/// Deux puits relies par un tunnel : l'eau monte dans le second a la hauteur du premier, sans passer par-dessus.
#[test]
fn les_vases_communicants() {
    let m = monde(|p| !(p[2] == 0 && (p[1] == 0 && (0..=6).contains(&p[0]) || (p[0] == 0 || p[0] == 6) && p[1] >= 0)));
    let mut n = Nappe::default();
    n.verser(&m, [0, 0, 0], 13.0, 1.0);
    let mut plus_haut = 0.0f64;
    for _ in 0..60 {
        tourner(&mut n, &m, &EAU, 1.0);
        plus_haut = plus_haut.max(n.au([6, 0, 0]).map_or(0.0, |x| x.v));
    }
    let (a, b) = (n.au([0, 0, 0]).unwrap().v, n.au([6, 0, 0]).unwrap().v);
    println!("{a:.3} et {b:.3}, au plus haut {plus_haut:.2}, {} actifs", n.actifs());
    pres("premier", a, 4.0, 0.02);
    pres("second", b, 4.0, 0.02);
    pres("volume", n.volume(), 13.0, 1e-9);
}

/// Un barrage cede : au droit du mur, l'eau passe aux quatre neuviemes de sa hauteur (Ritter), et le front court a moins de
/// deux racines de gh.
#[test]
fn un_barrage_cede() {
    let m = monde(|p| p[2] != 0 || p[1] < 0 || p[0] < -60);
    let mut n = Nappe::default();
    for x in -60..0 {
        n.verser(&m, [x, 0, 0], 4.0, 1.0);
    }
    tourner(&mut n, &m, &EAU, 3.0);
    let h = (n.au([-1, 0, 0]).unwrap().v + n.au([0, 0, 0]).unwrap().v) / 2.0;
    let front = n.puits.iter().filter(|x| x.v > 0.05).map(|x| x.p[0]).max().unwrap();
    println!("h au mur {h:.2}, front a {front} m apres 3 s");
    pres("hauteur au mur", h, 4.0 * 4.0 / 9.0, 0.2);
    assert!((10..38).contains(&front));
    pres("volume", n.volume(), 240.0, 1e-9);
}

/// Dix metres de chute : une seconde et demie, l'air compris.
#[test]
fn l_eau_tombe_a_la_gravite() {
    let m = monde(|p| p[1] < 0);
    let mut n = Nappe::default();
    n.verser(&m, [0, 10, 0], 0.2, 1.0);
    let mut t = 0.0;
    while n.pas(&m, &EAU, 0.05).plouf.is_empty() {
        t += 0.05;
        assert!(t < 5.0);
    }
    pres("chute", t, (2.0f64 * 10.5 / G).sqrt(), 0.1);
}

/// La lave avance au pas, garde une epaisseur, et une coulee d'un metre met des jours a figer.
#[test]
fn la_lave_est_epaisse_et_lente() {
    let sol = |p: P3| p[1] < 0 || p[2] != 0 || p[0] < 0;
    let m = monde(sol);
    let portee = |l: &Liquide, s: f64| {
        let mut n = Nappe::default();
        for x in 0..4 {
            n.verser(&m, [x, 0, 0], 0.6, 1.0);
        }
        tourner(&mut n, &m, l, s);
        pres("volume", n.volume(), 2.4, 1e-9);
        (n.puits.iter().filter(|x| x.v > 0.011).map(|x| x.p[0]).max().unwrap(), n)
    };
    let (eau, _) = portee(&EAU, 3.0);
    let (lave, _) = portee(&LAVE, 3.0);
    let (flaque, _) = portee(&EAU, 200.0);
    let (loin, n) = portee(&LAVE, 400.0);
    let front = n.puits.iter().filter(|x| x.v > 0.06).map(|x| x.v).fold(9.0, f64::min);
    println!("en 3 s : eau {eau} m, lave {lave} m ; apres 200 s : eau {flaque} m ; lave apres 400 s : {loin} m, bord {front:.2} m, {} actifs", n.actifs());
    assert!(lave < eau && loin * 3 < flaque && front > 0.05 && n.actifs() == 0);
    // La croute : huit centimetres en une heure sur le dessus (Hon et al.), le double avec le dessous.
    let une_heure = 1.0 - refroidie(1.0, 1.0, 0.0, 3600.0);
    pres("croute en une heure", une_heure, 0.132, 0.1);
    let jours = (1..).find(|j| refroidie(1.0, 1.0, 0.0, *j as f64 * 86400.0) < 0.3).unwrap();
    println!("un metre de lave fige en {jours} jours");
    assert!((1..=6).contains(&jours));
}

/// Dans un relief quelconque, rien ne se perd ni ne se cree, et tout finit par dormir ; ce que le monde montre est juste.
#[test]
fn rien_ne_se_perd() {
    let bruit = |x: i32, z: i32| ((x.wrapping_mul(73_856_093) ^ z.wrapping_mul(19_349_663)).rem_euclid(7) + (x / 5 + z / 4).rem_euclid(5)) as i32;
    let mur = move |p: P3| p[1] < bruit(p[0], p[2]) || !(0..40).contains(&p[0]) || !(0..40).contains(&p[2]) || p[1] == 14 && p[0] % 7 < 4;
    let mut m = monde(mur);
    let mut n = Nappe::default();
    for k in 0..40 {
        n.verser(&m, [3 + k % 30, 16, 5 + (k * 7) % 31], 5.0, 1.0);
    }
    let debut = std::time::Instant::now();
    let mut dit = 0;
    for t in 0..6000 {
        n.pas(&m, &EAU, 0.05);
        if t % 2 == 0 {
            let eau = &mut m.eau;
            n.montrer(4, &mut |x, de| {
                dit += 1;
                ecrire(eau, x, de)
            });
        }
    }
    let eau = &mut m.eau;
    n.rendre(|_| true, &mut |x, de| ecrire(eau, x, de));
    println!("{:.1} s de calcul pour 300 s, {dit} changements montres, {} puits restent", debut.elapsed().as_secs_f64(), n.puits.len());
    pres("volume ecrit", m.eau.values().map(|x| x.0).sum::<f64>(), 200.0, 1e-3);
    // Sous chaque case d'eau pleine ou non, il y a un sol ou de l'eau pleine.
    for (p, _) in &m.eau {
        let b = [p[0], p[1] - 1, p[2]];
        assert!((m.mur)(b) || m.eau.get(&b).is_some_and(|x| x.0 > 0.995), "de l'eau flotte en {p:?}");
    }
}

/// Un trou dans le fond d'un lac : il se vide dans la grotte, et la remplit jusqu'en haut.
#[test]
fn un_lac_perce_noie_la_grotte() {
    let grotte = |p: P3| (0..6).contains(&p[0]) && (0..3).contains(&p[1]) && (0..6).contains(&p[2]);
    let trou = |p: P3| p[0] == 2 && p[2] == 2 && (3..8).contains(&p[1]);
    let mut m = Monde { mur: move |p| !(p[1] >= 8 || grotte(p) || trou(p)), reserve: |p| (8..12).contains(&p[1]), eau: HashMap::new() };
    let mut n = Nappe::default();
    n.eveiller(&m, [2, 8, 2]);
    let q = tourner(&mut n, &m, &EAU, 5.0) / 5.0;
    pres("debit du trou", q, 0.6 * (2.0 * G * (3.0 + RASE)).sqrt(), 0.02);
    tourner(&mut n, &m, &EAU, 60.0);
    println!("{} actifs, {} puits, {:.2} m3", n.actifs(), n.puits.len(), n.volume());
    for x in n.puits.iter().filter(|x| x.actif).take(8) {
        println!("  {:?} {:.3} {:?}", x.p, x.v, x.vitesse);
    }
    let eau = &mut m.eau;
    n.rendre(|_| true, &mut |x, de| ecrire(eau, x, de));
    pres("grotte noyee", m.eau.values().map(|x| x.0).sum::<f64>(), 108.0 + 5.0, 0.01);
}

/// Une galerie au pied d'un lac emplit une chambre ouverte jusqu'au niveau du lac, puis tout s'endort.
#[test]
fn un_lac_emplit_la_chambre_voisine() {
    let chambre = |p: P3| (27..=32).contains(&p[0]) && (4..=8).contains(&p[2]) && p[1] >= 0;
    let galerie = |p: P3| (25..=26).contains(&p[0]) && p[1] == 0 && p[2] == 6;
    let lac = |p: P3| p[0] <= 24 && p[1] >= 0;
    let m = Monde { mur: move |p| !(chambre(p) || galerie(p) || lac(p)), reserve: move |p| lac(p) && p[1] < 4, eau: HashMap::new() };
    let mut n = Nappe::default();
    n.eveiller(&m, [25, 0, 6]);
    for k in 1..=6 {
        tourner(&mut n, &m, &EAU, 50.0);
        let v = n.puits.iter().filter(|x| !x.reserve).map(|x| x.vitesse[0].hypot(x.vitesse[1])).fold(0.0, f64::max);
        println!("  {} s : {:.3} m3, {} actifs, au plus {v:.4} m/s", k * 50, n.volume(), n.actifs());
    }
    pres("la chambre", n.volume(), 30.0 * (3.0 + RASE) + 2.0, 0.01);
    assert_eq!(n.actifs(), 0);
}

/// Un grand flot : combien coute un pas ?
#[test]
fn le_cout_d_une_inondation() {
    let m = Monde { mur: |p: P3| p[1] < 0 || !(0..120).contains(&p[2]) || !(-4..120).contains(&p[0]), reserve: |p| p[0] < 0 && p[1] < 2, eau: HashMap::new() };
    let mut n = Nappe::default();
    for z in 0..120 {
        n.eveiller(&m, [0, 0, z]);
    }
    let t = std::time::Instant::now();
    tourner(&mut n, &m, &EAU, 60.0);
    let d = t.elapsed().as_secs_f64() / 1200.0;
    println!("{} puits, {} actifs, {:.2} ms par pas", n.puits.len(), n.actifs(), d * 1000.0);
}

/// Un puits relu en plein courant ne laisse pas un fantome qui boirait ses voisins.
#[test]
fn relire_en_plein_courant_ne_perd_rien() {
    let mur = |p: P3| p[1] < 0 || !(0..5).contains(&p[0]) || !(0..5).contains(&p[2]);
    let mut m = monde(mur);
    let mut n = Nappe::default();
    n.verser(&m, [0, 0, 0], 12.0, 1.0);
    for t in 0..400 {
        n.pas(&m, &EAU, 0.05);
        let p = [t % 5, 0, (t / 5) % 5];
        let mut dits = Vec::new();
        n.montrer(4, &mut |x, de| dits.push((x.clone(), de)));
        dits.drain(..).for_each(|(x, de)| ecrire(&mut m.eau, &x, de));
        n.relire(&m, p, &mut |x, de| dits.push((x.clone(), de)));
        dits.drain(..).for_each(|(x, de)| ecrire(&mut m.eau, &x, de));
    }
    pres("volume relu quatre cents fois", n.volume() + m.eau.iter().filter(|(p, _)| n.au([p[0], 0, p[2]]).is_none()).map(|x| x.1 .0).sum::<f64>(), 12.0, 0.01);
}

/// Un caisson de huit cents metres cubes, perce d'un trou d'un metre carre juste sous la surface de la mer, se remplit jusqu'a elle.
#[test]
fn un_caisson_perce_se_remplit_jusqu_au_bord() {
    let dedans = |p: P3| (1..=11).contains(&p[0]) && (1..=11).contains(&p[2]) && p[1] >= -7;
    let trou = |p: P3| p == [12, -2, 6];
    let mer = |p: P3| p[0] >= 13 && p[1] >= -7;
    let m = Monde { mur: move |p| !(dedans(p) || trou(p) || mer(p)), reserve: move |p| mer(p) && p[1] < 0, eau: HashMap::new() };
    let mut n = Nappe::default();
    n.eveiller(&m, [12, -2, 6]);
    for k in 1..=9 {
        tourner(&mut n, &m, &EAU, 100.0);
        println!("  {} s : {:.3} m, {} actifs", k * 100, n.au([6, -7, 6]).map_or(0.0, |x| x.v), n.actifs());
        if n.actifs() == 0 {
            break;
        }
    }
    pres("le caisson", n.volume(), 121.0 * 6.875 + 0.875, 0.01);
    assert_eq!(n.actifs(), 0);
}

/// La cuve du jeu : onze metres sur neuf, quatre de haut, percee d'un metre carre au pied, sur un sol plat.
#[test]
fn une_cuve_de_lave_se_vide() {
    let mut a_huit = Vec::new();
    for (nom, l, echelle) in [("eau", &EAU, 1.0), ("lave", &LAVE, 1.0), ("lave x60", &LAVE, 60.0)] {
        let m = monde(|p| p[1] < 0 || (-6..=6).contains(&p[0]) && (10..=20).contains(&p[2]) && p[1] < 6 && !((-5..=5).contains(&p[0]) && (11..=19).contains(&p[2])) && p != [0, 0, 10]);
        let mut n = Nappe::default();
        for x in -5..=5 {
            for z in 11..=19 {
                n.verser(&m, [x, 0, z], 3.87, 1.0);
            }
        }
        n.eveiller(&m, [0, 0, 11]);
        let mut t = 0.0f64;
        for s in [0.1, 0.1, 0.1, 0.1, 0.1, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0] {
            for _ in 0..(s / 0.1f64).round() as i32 {
                n.pas(&m, l, 0.1);
                if l.fige {
                    n.refroidir(0.1 * echelle);
                }
                t += 0.1;
            }
            let dehors = n.puits.iter().filter(|x| x.p[2] < 10);
            let v: f64 = dehors.clone().map(|x| x.v).sum();
            let loin = dehors.filter(|x| x.v > 0.01).map(|x| 10 - x.p[2]).max().unwrap_or(0);
            println!("{nom} : a {t:.1} s, {v:.1} m3 dehors, jusqu'a {loin} m, {} actifs, le trou {:?}", n.actifs(), n.au([0, 0, 10]).map(|x| (x.v, x.liquide)));
            if (t - 7.5).abs() < 0.6 {
                a_huit.push(v);
            }
        }
    }
    // La lave, cent mille fois plus visqueuse, sort moins vite ; en quelques minutes, une coulee si epaisse n'a pas le temps de figer.
    let [eau, lave, vieille] = a_huit[..] else { panic!("{a_huit:?}") };
    assert!(eau > 20.0 && lave > 8.0 && lave < eau && (vieille - lave).abs() < 0.2 * lave, "{a_huit:?}");
}

/// Une cuve perchee a dix metres, percee au pied : le jet tombe jusqu'au sol, et rien ne se perd.
#[test]
fn une_cuve_perchee_tombe_au_sol() {
    let m = monde(|p| p[1] < 0 || (-5..=5).contains(&p[0]) && (10..=20).contains(&p[2]) && p[1] < 14 && !((-4..=4).contains(&p[0]) && (11..=19).contains(&p[2]) && p[1] >= 10) && p != [0, 10, 10]);
    let mut n = Nappe::default();
    for x in -4..=4 {
        for z in 11..=19 {
            n.verser(&m, [x, 10, z], 2.87, 1.0);
        }
    }
    let avant = n.volume();
    n.eveiller(&m, [0, 10, 11]);
    for s in 1..=10 {
        for _ in 0..20 {
            n.pas(&m, &EAU, 0.05);
        }
        let sol: f64 = n.puits.iter().filter(|x| x.p[1] == 0).map(|x| x.v).sum();
        println!("a {s} s : {sol:.1} m3 au sol, {:.2} en l'air, {} actifs, le trou {:?}", n.chutes.iter().map(|c| c.v).sum::<f64>(), n.actifs(), n.au([0, 10, 10]).map(|x| x.v));
        if s == 10 {
            assert!(sol > 15.0 && (n.volume() - avant).abs() < 1e-6, "{sol} m3");
        }
    }
}

/// Un grand lac deborde sur une pente raide, en marches d'un metre : l'eau devale en nappe lisse, sans dents de scie, et son front s'amincit.
#[test]
fn un_torrent_devale_en_nappe() {
    for (pente, haut) in [(0.27, 5), (0.27, 2), (0.1, 3), (0.5, 3), (0.0, 4)] {
        let fond = move |x: i32| -((x.max(0) as f64 * pente) as i32);
        let m = Monde {
            mur: move |p: P3| p[1] < fond(p[0]) || !(0..12).contains(&p[2]) || p[0] < -4 || p[0] > 80,
            reserve: move |p| p[0] < 0 && p[1] < haut || p[0] > 76 && p[1] < fond(77) + 1,
            eau: HashMap::new(),
        };
        let mut n = Nappe::default();
        for z in 0..12 {
            for y in 0..haut {
                n.eveiller(&m, [0, y, z]);
            }
        }
        for (s, au_plus) in [(3.0, 0.4), (7.0, 0.25), (20.0, 0.05)] {
            tourner(&mut n, &m, &EAU, s);
            let h = |x: i32, z: i32| n.au([x, fond(x), z]).map_or(0.0, |w| w.v);
            println!("pente {pente}, {haut} m d'eau : {}", (0..60).map(|x| format!("{:.1}", h(x, 5))).collect::<Vec<_>>().join(" "));
            // De combien une colonne depasse ses voisines, pour un metre d'eau.
            let (mut dents, mut somme) = (0.0, 0.0);
            for (x, z) in (3..50).flat_map(|x| (2..10).map(move |z| (x, z))) {
                dents += (h(x - 1, z) - 2.0 * h(x, z) + h(x + 1, z)).abs();
                somme += h(x, z);
            }
            println!("  dents : {:.2}", dents / somme);
            assert!(dents < au_plus * somme, "{:.2} apres {s} s de plus", dents / somme);
        }
    }
}

/// Rejoue l'eau d'une partie (`EPICUBE_REJOUER=fichier`, ecrit par `voir_la_partie` du serveur) et dit si elle coule en nappe.
#[test]
#[ignore]
fn rejouer_une_partie() {
    let Ok(f) = std::env::var("EPICUBE_REJOUER") else { return };
    let mut fond = HashMap::new();
    let mut nature = std::collections::HashSet::new();
    let mut eau = HashMap::new();
    for l in std::fs::read_to_string(f).unwrap().lines() {
        let l: Vec<&str> = l.split(' ').filter(|x| !x.is_empty()).collect();
        let [x, z, bas] = [0, 1, 2].map(|k| l[k].parse::<i32>().unwrap());
        fond.insert((x, z), bas);
        for (k, c) in l[3..].iter().enumerate() {
            let p = [x, bas + k as i32, z];
            if *c == "N" {
                nature.insert(p);
            } else {
                eau.insert(p, (c.parse::<f64>().unwrap() / 100.0, 1.0));
            }
        }
    }
    let m = Monde { mur: |p: P3| fond.get(&(p[0], p[2])).is_none_or(|b| p[1] < *b), reserve: |p| nature.contains(&p), eau: eau.clone() };
    let mut n = Nappe::default();
    eau.keys().for_each(|p| n.eveiller(&m, *p));
    for s in [0.05, 2.0, 5.0, 10.0, 20.0, 40.0] {
        let t = std::time::Instant::now();
        tourner(&mut n, &m, &EAU, s);
        let haut = |x: i32, z: i32| {
            let b = fond[&(x, z)];
            n.au([x, b, z]).map(|w| w.v).unwrap_or_else(|| (b..).map_while(|y| m.eau.get(&[x, y, z]).map(|c| c.0).or(nature.contains(&[x, y, z]).then_some(1.0))).sum())
        };
        println!("{s} s de plus, {} puits, {:.2} ms par pas", n.puits.len(), t.elapsed().as_secs_f64() * 50.0 / s);
        for z in [0, 8] {
            println!("  {}", (-30..30).map(|x| format!("{:.1}", fond[&(x, z)] as f64 + haut(x, z))).collect::<Vec<_>>().join(" "));
        }
        let (mut dents, mut somme) = (0.0, 0.0);
        for (x, z) in (-46..46).flat_map(|x| (-46..46).map(move |z| (x, z))) {
            let h = |x: i32, z: i32| fond[&(x, z)] as f64 + haut(x, z);
            if (-1..=1).all(|k| haut(x + k, z) > 0.3 && haut(x, z + k) > 0.3) {
                dents += (h(x - 1, z) + h(x + 1, z) + h(x, z - 1) + h(x, z + 1) - 4.0 * h(x, z)).abs();
                somme += haut(x, z);
            }
        }
        println!("  dents : {:.3}", dents / f64::max(somme, 1e-9));
    }
}

//! Le vivant, face au vrai : ce que rendent les champs, ce que boivent les plantes, ce que perd la terre.
use science::vivant::ciel::*;
use science::vivant::cultures::*;
use science::vivant::plante::*;
use science::vivant::sol::*;

/// Un lieu : latitude, altitude, et ses douze mois (temperature, ecart du jour a la nuit, nuages, humidite, vent, pluie du mois).
struct Lieu {
    lat: f64,
    haut: f64,
    mois: [[f64; 6]; 12],
}
/// Paris : normales de 1991 a 2020.
const PARIS: Lieu = Lieu { lat: 48.8, haut: 75.0, mois: [
    [5.4, 5.0, 0.77, 0.83, 3.5, 47.6], [6.0, 6.0, 0.70, 0.78, 3.5, 41.8], [9.2, 8.0, 0.62, 0.73, 3.5, 45.2], [12.2, 9.8, 0.56, 0.69, 3.4, 45.8], [15.6, 9.8, 0.54, 0.70, 3.1, 69.0], [18.8, 10.2, 0.52, 0.69, 3.0, 51.3],
    [21.0, 10.6, 0.50, 0.68, 2.9, 59.4], [20.8, 10.4, 0.48, 0.69, 2.8, 58.0], [17.2, 9.2, 0.50, 0.75, 2.9, 44.7], [13.2, 7.0, 0.63, 0.82, 3.1, 55.2], [8.7, 5.4, 0.75, 0.85, 3.2, 54.3], [5.9, 4.8, 0.79, 0.85, 3.5, 62.0],
] };
/// Ames, dans l'Iowa : le coeur du pays du mais.
const AMES: Lieu = Lieu { lat: 42.0, haut: 300.0, mois: [
    [-6.8, 10.5, 0.50, 0.74, 4.5, 22.0], [-4.4, 10.6, 0.48, 0.74, 4.5, 28.0], [2.6, 11.5, 0.48, 0.70, 4.8, 52.0], [9.6, 13.0, 0.45, 0.63, 5.0, 93.0], [16.0, 12.5, 0.42, 0.65, 4.4, 122.0], [21.6, 11.8, 0.36, 0.69, 4.0, 128.0],
    [23.4, 11.6, 0.30, 0.74, 3.3, 113.0], [22.2, 11.8, 0.32, 0.76, 3.1, 117.0], [18.2, 13.2, 0.35, 0.73, 3.6, 82.0], [11.3, 13.0, 0.42, 0.69, 4.1, 67.0], [3.0, 11.0, 0.52, 0.73, 4.5, 50.0], [-4.0, 9.8, 0.55, 0.77, 4.4, 33.0],
] };
/// Los Banos, aux Philippines : l'institut du riz.
const LOS_BANOS: Lieu = Lieu { lat: 14.2, haut: 20.0, mois: [
    [25.4, 7.5, 0.55, 0.84, 2.0, 60.0], [26.0, 8.2, 0.45, 0.82, 2.0, 30.0], [27.2, 9.0, 0.38, 0.79, 2.0, 35.0], [28.7, 9.5, 0.32, 0.76, 2.0, 40.0], [29.0, 9.0, 0.42, 0.79, 1.7, 150.0], [28.3, 8.2, 0.55, 0.83, 1.5, 230.0],
    [27.7, 7.6, 0.62, 0.85, 1.5, 290.0], [27.6, 7.3, 0.65, 0.85, 1.6, 260.0], [27.5, 7.4, 0.62, 0.86, 1.4, 260.0], [27.2, 7.2, 0.58, 0.85, 1.7, 270.0], [26.8, 7.0, 0.58, 0.86, 2.0, 260.0], [25.9, 6.8, 0.60, 0.86, 2.1, 190.0],
] };

impl Lieu {
    /// La journee du `jour` de l'annee, les mois raccordes en ligne droite.
    fn jour(&self, jour: f64) -> (Jour, f64) {
        let x = (jour.rem_euclid(365.0) / 365.0 * 12.0 - 0.5).rem_euclid(12.0);
        let (a, b, f) = (self.mois[x as usize % 12], self.mois[(x as usize + 1) % 12], x.fract());
        let m: [f64; 6] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f);
        let n = jour.rem_euclid(365.0);
        // Il pleut un jour sur trois.
        let pluie = if (jour as i64).rem_euclid(3) == 0 { m[5] * 12.0 / 365.0 * 3.0 } else { 0.0 };
        let j = Jour::du_lieu(self.lat, n, m[0], m[1], m[2], m[3], m[4], pluie, self.haut);
        (j, j.et0(self.lat, n, self.haut))
    }
    /// Une terre de cette sorte, laissee nue quatre mois, jusqu'a ce jour.
    fn terre(&self, sorte: u8, organique: f64, jour: f64) -> Sol {
        let mut s = Sol::neuf(sorte, organique);
        for k in -120..0 {
            let (j, et0) = self.jour(jour + k as f64);
            s.vivre(&j, et0, 1.0);
        }
        s
    }
    /// Seme ce jour-la, et attend la recolte ; `arrose` : la terre reste fraiche. Rend la plante.
    fn semer(&self, mot: &str, depart: f64, sol: &mut Sol, arrose: bool, engrais: &[(f64, f64)]) -> (Plante, f64) {
        let mut lai: f64 = 0.0;
        let mut p = Plante::semee(culture(mot).unwrap());
        for k in 0..500 {
            let (j, et0) = self.jour(depart + k as f64);
            for (_, n) in engrais.iter().filter(|e| e.0 as i32 == k) {
                sol.offre[0] += n;
            }
            if arrose {
                let but = 1000.0 * FOND * if p.culture().noyee { sol.texture().pleine } else { sol.texture().egouttee };
                sol.arroser((but - sol.eau).max(0.0));
            }
            p.vivre(sol, &j, &Autour { co2: CO2, abeilles: 1.0, et0 });
            lai = lai.max(p.foliaire());
            if std::env::var("TRACE").is_ok_and(|x| x == mot) && k % 10 == 0 {
                println!("  j {k:3} {:5.2} | {:4.1} deg {:4.1} MJ et {et0:.1} | lai {:.2} f {:.0} t {:.0} r {:.0} | eau {:.0} frais {:.2} N {:.1} | sat {:.2?} rac {:.1} bu {:.0} | {:.0?}", p.stade, j.t, j.lumiere, p.foliaire(), p.feuilles, p.tiges, p.recolte, sol.eau, sol.fraiche(), sol.offre[0], p.satiete(), p.racines, p.bu, p.freine);
            }
            if p.mure() || p.morte.is_some() {
                break;
            }
        }
        (p, lai)
    }
}
/// En tonnes par hectare.
fn tonnes(p: &Plante) -> f64 {
    10.0 * p.fruit()
}
const MOIS: [f64; 13] = [0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0, 365.0];
fn le(jour: f64, mois: usize) -> f64 {
    MOIS[mois - 1] + jour
}

#[test]
fn le_ciel_de_la_fao() {
    // Les exemples du cahier 56 : a 20 degres sud, le 3 septembre ; Bruxelles, le 6 juillet.
    let (ra, n) = soleil(-20.0, 246.0);
    assert!((ra - 32.2).abs() < 0.1 && (n - 11.7).abs() < 0.05, "{ra} {n}");
    let j = Jour { t: 16.9, froid: 12.3, chaud: 21.5, lumiere: 22.07, duree: 16.1, vent: 2.078, vapeur: 1.409, air: 100.1, pluie: 0.0 };
    let et0 = j.et0(50.8, 187.0, 100.0);
    println!("Bruxelles : {et0:.2} mm");
    assert!((et0 - 3.88).abs() < 0.06, "{et0}");
}

#[test]
fn les_champs_du_monde() {
    println!("culture            recolte   jours   seche   eau    kg/m3  LAI  N   freins");
    for (nom, lieu, mot, jour, arrose, n, vrai) in [
        ("ble a Paris", &PARIS, "ble", le(20.0, 10), false, 180.0, (7.5, 10.5)),
        ("mais dans l'Iowa", &AMES, "mais", le(5.0, 5), false, 180.0, (10.0, 13.5)),
        ("riz aux Philippines", &LOS_BANOS, "riz", le(5.0, 1), true, 180.0, (7.0, 10.0)),
        ("soja dans l'Iowa", &AMES, "soja", le(15.0, 5), false, 0.0, (3.0, 5.0)),
        ("pommes de terre a Paris", &PARIS, "pomme_de_terre", le(10.0, 4), true, 160.0, (60.0, 90.0)),
        ("betteraves a Paris", &PARIS, "betterave", le(25.0, 3), false, 120.0, (55.0, 100.0)),
        ("orge a Paris", &PARIS, "orge", le(1.0, 3), false, 120.0, (5.5, 8.5)),
        ("tournesol a Paris", &PARIS, "tournesol", le(15.0, 4), false, 80.0, (2.5, 4.5)),
    ] {
        let mut sol = lieu.terre(if mot == "riz" { 3 } else { 0 }, 0.022, jour);
        let (p, lai) = lieu.semer(mot, jour, &mut sol, arrose, &[(20.0, n * 0.03), (60.0, n * 0.04), (if mot == "ble" { 170.0 } else { 45.0 }, n * 0.03)]);
        println!("{nom:24} {:5.1} t  {:4.0} j  {:5.1} t  {:4.0} mm  {:4.2}  {lai:.1}  {:4.0}  {:?} {:?}", tonnes(&p), p.age, p.masse() / 100.0, p.bu, 100.0 * tonnes(&p) / p.bu, p.porte[0] * 10.0, p.pire(), p.morte);
        assert!((vrai.0..=vrai.1).contains(&tonnes(&p)), "{nom} : {:.1} t/ha", tonnes(&p));
        // Un kilo de ble boit une tonne d'eau, evaporation comprise ; de quatre cents a six cents litres passent par ses feuilles.
        assert!((250.0..700.0).contains(&p.bu) || mot == "tournesol");
    }
}

/// Broadbalk, a Rothamsted : du ble sur le meme champ depuis 1843. Sans rien, une tonne par hectare ; avec trente-cinq tonnes de
/// fumier par an, cinq a six ; avec le seul azote, presque autant, tant que le reste tient.
#[test]
fn cent_ans_de_ble() {
    let fumier = Apport { vite: [1.2, 0.4, 5.0], lent: [0.8, 1.5], carbone: 85.0, azote: 5.0, calcaire: 0.0 };
    let mut finir = Vec::new();
    for (nom, kilos, azote) in [("rien", 0.0, 0.0), ("fumier", 3.5, 0.0), ("azote", 0.0, 144.0)] {
        let mut sol = PARIS.terre(0, 0.020, le(10.0, 10));
        let mut l = Vec::new();
        for an in 0..60 {
            sol.apporter(&fumier, kilos);
            let (p, _) = PARIS.semer("ble", le(10.0, 10), &mut sol, false, &[(170.0, 0.1 * azote)]);
            // (La paille part, comme la-bas.)
            let t = tonnes(&p);
            p.couper(&mut sol, 1.0);
            for k in 0..365 - p.age as i32 {
                let (j, et0) = PARIS.jour(le(10.0, 10) + p.age + k as f64);
                sol.vivre(&j, et0, 1.0);
            }
            l.push(t);
            if an % 10 == 9 {
                println!("{nom:7} an {:3} : {t:.1} t, humus {:.0} t de carbone, azote {:.0} kg, P {:.1}+{:.0} K {:.0}+{:.0}, {:?}", an + 1, sol.humus / 100.0, sol.offre[0] * 10.0, sol.offre[1], sol.reserve[0], sol.offre[2], sol.reserve[1], p.pire());
            }
        }
        finir.push((l[50..].iter().sum::<f64>() / 10.0, sol.humus));
    }
    println!("{finir:.1?}");
    let [(rien, h0), (fumier, h1), (azote, _)] = finir[..] else { unreachable!() };
    assert!((0.6..1.6).contains(&rien) && (4.5..7.5).contains(&fumier) && azote < 0.6 * fumier && h1 > 2.0 * h0);
}

/// Rien ne nait de rien : sans pluie qui l'emporte, l'azote de la terre, de la plante et de la recolte se compte au milligramme.
#[test]
fn l_azote_se_compte() {
    let mut sol = PARIS.terre(0, 0.022, le(1.0, 4));
    let compte = |s: &Sol| s.offre[0] + s.frais_n + s.humus / 11.0;
    let avant = compte(&sol);
    let mut p = Plante::semee(culture("haricot").unwrap());
    let graine = 0.045 * 0.5 * p.culture().semis;
    let mut jours = 0.0;
    while !p.mure() {
        let (mut j, et0) = PARIS.jour(le(20.0, 5) + jours);
        j.pluie = 0.0;
        sol.arroser((445.0 - sol.eau).max(0.0));
        p.vivre(&mut sol, &j, &Autour { co2: CO2, abeilles: 1.0, et0 });
        jours += 1.0;
    }
    let sec = p.fruit() * 1e3 * (1.0 - p.culture().eau);
    let emporte = (sec * p.culture().grain_n).min(0.9 * p.porte[0]);
    p.couper(&mut sol, 0.0);
    let (entre, sort) = (avant + graine + p.fixe + 1.5 * jours / 365.0, compte(&sol) + emporte);
    println!("haricots : {:.1} t, {:.0} kg d'azote pris a l'air ; {entre:.4} = {sort:.4}", tonnes(&p), p.fixe * 10.0);
    assert!((entre - sort).abs() < 1e-6 && p.fixe > 2.0);
}

/// Ce qui ne pousse pas, et pourquoi.
#[test]
fn chaque_echec_a_sa_raison() {
    let sol = || Sol::neuf(0, 0.022);
    // Du ble d'hiver sous les tropiques reste en herbe : il n'a pas eu froid.
    let (p, _) = LOS_BANOS.semer("ble", le(1.0, 11), &mut sol(), true, &[(20.0, 10.0)]);
    println!("ble aux Philippines : stade {:.2}, {:.1} t", p.stade, tonnes(&p));
    assert!(p.stade < 1.0 && tonnes(&p) < 0.1);
    // Du mais seme en automne gele.
    let (p, _) = AMES.semer("mais", le(1.0, 9), &mut sol(), false, &[]);
    assert_eq!(p.morte, Some(Frein::Froid));
    // Des courges sans une abeille ne nouent pas.
    let courge = |abeilles: f64| {
        let (mut s, mut p) = (sol(), Plante::semee(culture("courge").unwrap()));
        for k in 0..200 {
            let (j, et0) = AMES.jour(le(20.0, 5) + k as f64);
            s.offre[0] += 0.1;
            p.vivre(&mut s, &j, &Autour { co2: CO2, abeilles, et0 });
            if p.mure() { break }
        }
        (tonnes(&p), p.pire())
    };
    println!("courges avec abeilles {:?}, sans {:?}", courge(1.0), courge(0.0));
    assert!(courge(1.0).0 > 18.0 && courge(0.0).0 < 0.1 * courge(1.0).0);
    // Du riz sur du sable, sans arrosage, seche ; de l'airelle sur du calcaire ne prend pas.
    let mut s = Sol::neuf(1, 0.01);
    let (p, _) = LOS_BANOS.semer("riz", le(5.0, 1), &mut s, false, &[(20.0, 10.0)]);
    println!("riz sur du sable : {:.1} t, {:?}, {:?}", tonnes(&p), p.pire(), p.morte);
    assert!(tonnes(&p) < 1.0 && p.freine[Frein::Soif as usize] > 1.0);
    // Le the veut une terre acide, la betterave non.
    let sur = |mot: &str, ph: f64| {
        let mut s = sol();
        s.ph = ph;
        tonnes(&PARIS.semer(mot, le(1.0, 4), &mut s, true, &[(20.0, 12.0)]).0)
    };
    println!("the : {:.1} t a pH 4,5 ; betterave : {:.1} t a pH 5, {:.1} a pH 6,5", sur("the", 4.5), sur("betterave", 5.0), sur("betterave", 6.5));
    assert!(sur("the", 4.5) > 1.0 && sur("betterave", 5.0) < 1.0 && sur("betterave", 6.5) > 40.0);
    // Au fond d'une grotte, rien.
    let (mut s, mut p) = (sol(), Plante::semee(culture("orge").unwrap()));
    for k in 0..200 {
        let (mut j, _) = PARIS.jour(le(1.0, 4) + k as f64);
        (j.lumiere, j.pluie) = (0.0, 1.0);
        p.vivre(&mut s, &j, &Autour { co2: CO2, abeilles: 0.0, et0: 0.5 });
    }
    println!("orge dans le noir : {:?} a {} jours", p.morte, p.age);
    assert_eq!(p.morte, Some(Frein::Ombre));
}

/// La paille affame le ble, le trefle ou le haricot le nourrit.
#[test]
fn la_rotation_nourrit() {
    let ble = |avant: &dyn Fn(&mut Sol)| {
        let mut s = PARIS.terre(0, 0.012, le(10.0, 10));
        avant(&mut s);
        tonnes(&PARIS.semer("ble", le(10.0, 10), &mut s, false, &[]).0)
    };
    // (Une annee de culture, puis la terre nue jusqu'en octobre.)
    let annee = |s: &mut Sol, mot: &str, jour: f64, enfoui: bool| {
        let p = PARIS.semer(mot, jour, s, false, &[]).0;
        if enfoui { p.enfouir(s) } else { p.couper(s, 0.0); }
        let mut k = jour + p.age;
        while k.rem_euclid(365.0) as i32 != le(10.0, 10) as i32 {
            let (j, et0) = PARIS.jour(k);
            s.vivre(&j, et0, 1.0);
            k += 1.0;
        }
    };
    let paille = ble(&|s| s.apporter(&Apport { carbone: 430.0, azote: 5.0, ..Default::default() }, 1.0));
    let seul = ble(&|_| ());
    let (deux, soja) = (ble(&|s| annee(s, "orge", le(1.0, 3), false)), ble(&|s| annee(s, "soja", le(1.0, 5), true)));
    println!("ble apres rien {seul:.1} t, apres dix tonnes de paille {paille:.1} t ; apres une orge {deux:.1} t, apres un soja enfoui {soja:.1} t");
    assert!(paille < 0.8 * seul && soja > 1.4 * deux);
}

/// Le corps, face aux tables : ce qu'il brule, ce qu'il tient sans manger, sans boire, et ce que le froid lui fait.
mod homme {
    use science::vivant::aliment::*;
    use science::vivant::corps::*;

    fn tant_que(c: &mut Corps, au: &Autour, jours: f64, repas: &dyn Fn(&mut Corps, f64), fin: &dyn Fn(&Corps) -> bool) -> f64 {
        let mut h = 0.0;
        while h < 24.0 * jours && !fin(c) {
            let nuit = (h % 24.0) >= 22.0 || (h % 24.0) < 6.0;
            repas(c, h);
            // (Le soleil ne luit qu'a midi : une heure dehors par jour.)
            let soleil = if (h % 24.0 - 13.0).abs() < 0.5 { au.soleil } else { 0.0 };
            c.vivre(&Autour { effort: if nuit { SOMMEIL } else { au.effort }, soleil, ..*au }, 1.0);
            h += 1.0;
        }
        h / 24.0
    }
    fn assis() -> Autour {
        Autour { t: 21.0, humide: 0.5, vent: 0.1, habits: 1.0, soleil: 0.0, eau: false, effort: 1.4 }
    }

    #[test]
    fn ce_qu_il_brule() {
        let (h, f) = (Corps::adulte(true), Corps::adulte(false));
        let kcal = |c: &Corps, x: f64| c.repos_w() * x * 86_400.0 * 1e-3 / KCAL;
        println!("homme {:.0} kg : {:.0} kcal au repos, {:.0} en vivant, {:.0} au travail", h.masse(), kcal(&h, 1.0), kcal(&h, 1.55), kcal(&h, 2.1));
        println!("femme {:.0} kg : {:.0} kcal au repos, {:.0} en vivant", f.masse(), kcal(&f, 1.0), kcal(&f, 1.55));
        // Mifflin et St Jeor : 1 696 kcal pour l'homme de reference, 1 319 pour la femme.
        assert!((kcal(&h, 1.0) - 1649.0).abs() < 12.0 && (kcal(&f, 1.0) - 1302.0).abs() < 12.0);
        // Peau : 1,85 m2 pour 70 kg et 1,75 m.
        assert!((h.peau_m2() - 1.85).abs() < 0.03, "{}", h.peau_m2());
    }

    #[test]
    fn de_quoi_vivre() {
        // Deux mille cinq cents kilocalories par jour tiennent un homme qui travaille ; son poids ne bouge pas d'un kilo en un mois.
        let mut c = Corps::adulte(true);
        let (avant, mange) = (c.masse(), std::cell::Cell::new(0.0));
        let menu = Aliment::melange(&[(PAIN, 0.5), (POMME_DE_TERRE, 1.0), (BOEUF, 0.25), (CHOU, 0.3), (POMME, 0.3), (LAIT, 0.5)]);
        let kcal_kg = menu.energie() * 10.0 / KCAL;
        let _ = tant_que(&mut c, &Autour { effort: 1.75, ..assis() }, 30.0, &|c, h| {
            if h as i64 % 6 == 1 {
                let kg = 2500.0 / 3.0 * KCAL * 1e-1 / menu.energie();
                c.manger(&menu, kg);
                c.boire(0.75);
                mange.set(mange.get() + kg);
            }
        }, &|_| false)
        .max(0.0);
        println!("menu : {kcal_kg:.0} kcal/kg, {:.1} kg manges ; {avant:.1} kg -> {:.1} kg, {:.0} % de gras", mange.get(), c.masse(), 100.0 * c.gras());
        assert!((c.masse() - avant).abs() < 1.5 && c.plainte().is_none(), "{:?}", c.plainte());
    }

    #[test]
    fn sans_manger_sans_boire() {
        // Sans rien manger, un homme ordinaire tient une cinquantaine de jours ; il faut de l'eau.
        let mut c = Corps::adulte(true);
        let n = tant_que(&mut c, &assis(), 400.0, &|c, h| {
            if h as i64 % 8 == 0 {
                c.boire(1.0)
            }
        }, &|c| c.mort().is_some());
        println!("sans manger : {n:.0} jours, mort de {:?}, {:.1} kg", c.mort(), c.masse());
        assert!((40.0..75.0).contains(&n) && c.mort() == Some(Mal::Faim));
        // Sans boire, trois a cinq jours a l'ombre ; moins en plein soleil.
        let mut c = Corps::adulte(true);
        let n = tant_que(&mut c, &assis(), 400.0, &|_, _| {}, &|c| c.mort().is_some());
        let mut d = Corps::adulte(true);
        let desert = Autour { t: 40.0, humide: 0.2, vent: 2.0, habits: 0.6, soleil: 900.0, eau: false, effort: MARCHE };
        let m = tant_que(&mut d, &desert, 400.0, &|_, _| {}, &|c| c.mort().is_some());
        println!("sans boire : {n:.1} jours a l'ombre, {m:.1} en marchant au desert ({:?})", d.mort());
        assert!((3.0..7.0).contains(&n) && (0.4..2.0).contains(&m) && c.mort() == Some(Mal::Soif));
    }

    #[test]
    fn le_froid_et_le_chaud() {
        // Nu dans l'eau a zero degre : une heure. Bien couvert a -30, il tient la nuit.
        let eau = Autour { t: 0.0, humide: 1.0, vent: 0.1, habits: 0.0, soleil: 0.0, eau: true, effort: 1.2 };
        let mut c = Corps::adulte(true);
        let mut h = 0.0;
        while c.coeur > 28.0 && h < 12.0 {
            c.vivre(&eau, 0.05);
            h += 0.05;
        }
        println!("dans l'eau glacee : coeur a 28 degres en {h:.1} h");
        assert!((0.5..2.5).contains(&h));
        // ISO 11079 : assis, il faut pres de quatre clo a -10 degres ; en marche, un et demi.
        for (nom, habits, t, effort, tient) in [
            ("assis en chemise", 1.0, -10.0, REPOS, false),
            ("en marche, en chemise", 1.0, -10.0, MARCHE, true),
            ("assis en manteau", 2.5, -10.0, REPOS, false),
            ("assis en habit polaire", 4.5, -10.0, REPOS, true),
            ("en marche en habit polaire", 4.0, -30.0, MARCHE, true),
        ] {
            let mut c = Corps::adulte(true);
            let au = Autour { t, humide: 0.6, vent: 1.0, habits, soleil: 0.0, eau: false, effort };
            let avant = c.graisse;
            for _ in 0..12 {
                c.vivre(&au, 1.0);
            }
            println!("{nom} a {t} degres : coeur {:.1}, peau {:.0}, {:.0} g de graisse brules, {:?}", c.coeur, c.peau, 1e3 * (avant - c.graisse), c.plainte());
            assert_eq!(c.coeur > 35.5, tient, "{nom}");
        }
        // Au travail, en plein soleil, dans un air chaud et humide : le coup de chaleur.
        let mut c = Corps::adulte(true);
        let lourd = Autour { t: 38.0, humide: 0.85, vent: 0.3, habits: 0.6, soleil: 800.0, eau: false, effort: TRAVAIL };
        let mut h = 0.0;
        while c.coeur < 40.0 && h < 12.0 {
            c.vivre(&lourd, 0.1);
            c.boire(0.1);
            h += 0.1;
        }
        println!("au travail sous la canicule : 40 degres au coeur en {h:.1} h");
        assert!((0.5..5.0).contains(&h));
    }

    #[test]
    fn les_maux_de_la_disette() {
        // Du riz blanc seul : le beriberi en quelques semaines. Du pain et du lard : le scorbut en quelques mois.
        for (nom, menu, mal, de, a) in [
            ("riz blanc", Aliment::melange(&[(RIZ, 1.0)]), Mal::Manque(2), 15.0, 60.0),
            ("pain et lard", Aliment::melange(&[(PAIN, 3.0), (BOEUF, 1.0)]), Mal::Manque(0), 40.0, 150.0),
            ("mais seul", Aliment::melange(&[(MAIS, 1.0)]), Mal::Manque(3), 25.0, 90.0),
        ] {
            let mut c = Corps::adulte(true);
            let Mal::Manque(k) = mal else { unreachable!() };
            // (Il sort une heure par jour : sa peau fait sa vitamine D.)
            let n = tant_que(&mut c, &Autour { soleil: 700.0, habits: 0.7, ..assis() }, 400.0, &|c, h| {
                if h as i64 % 6 == 1 {
                    c.manger(&menu, 0.8 * 2200.0 / 3.0 * KCAL * 1e-1 / menu.energie());
                    c.boire(0.8);
                }
            }, &|c| c.manques().iter().any(|x| x.0 == k && x.1 >= 1.0));
            let autres: Vec<&str> = c.manques().iter().filter(|x| x.0 != k && x.1 >= 0.5).map(|x| VITAMINES[x.0].mal).collect();
            println!("{nom} : {} apres {n:.0} jours (et deja {autres:?})", VITAMINES[k].mal);
            assert!((de..a).contains(&n), "{nom} : {n} jours");
        }
        // Avec un peu de chou et de foie, rien ne manque en un an.
        let menu = Aliment::melange(&[(PAIN, 3.0), (BOEUF, 0.8), (CHOU, 1.2), (FOIE, 0.1), (LAIT, 1.0), (POISSON, 0.6)]);
        let mut c = Corps::adulte(true);
        let n = tant_que(&mut c, &Autour { soleil: 700.0, habits: 0.7, ..assis() }, 400.0, &|c, h| {
            if h as i64 % 6 == 1 {
                c.manger(&menu, 2400.0 / 4.0 * KCAL * 1e-1 / menu.energie());
                c.boire(0.8);
            }
        }, &|c| c.manques().iter().any(|x| x.1 >= 1.0));
        println!("menu varie : rien ne manque en {n:.0} jours ({:?})", c.plainte());
        assert!(n > 390.0);
    }

    #[test]
    fn le_sang_et_le_poison() {
        // Une plaie qui verse un demi-litre a l'heure : la mort en quatre heures environ ; arretee a temps, il s'en remet.
        let mut c = Corps::adulte(true);
        c.blesser(0.55, 0.0);
        let mut h = 0.0;
        while c.mort().is_none() && h < 24.0 {
            c.vivre(&assis(), 0.25);
            c.saigne = 0.55;
            h += 0.25;
        }
        println!("plaie ouverte : {:?} en {h:.1} h", c.mort());
        assert!(c.mort() == Some(Mal::Sang) && (2.0..7.0).contains(&h));
        // Un litre perdu, puis la plaie fermee : l'eau du sang revient en deux jours, les globules en un mois.
        let mut c = Corps::adulte(true);
        c.blesser(1.0, 0.0);
        c.vivre(&assis(), 1.0);
        c.saigne = 0.0;
        let menu = Aliment::melange(&[(PAIN, 3.0), (BOEUF, 0.8), (CHOU, 1.2), (FOIE, 0.1), (LAIT, 1.0)]);
        let repas = |c: &mut Corps, h: f64| {
            if h as i64 % 6 == 1 {
                c.manger(&menu, 2400.0 / 4.0 * KCAL * 1e-1 / menu.energie());
                c.boire(0.8);
            }
        };
        let eau = tant_que(&mut c, &assis(), 30.0, &repas, &|c| c.sang > 0.99 * SANG * (c.maigre + c.graisse));
        let rouges = eau + tant_que(&mut c, &assis(), 400.0, &repas, &|c| c.globules > 0.99);
        println!("un litre de sang perdu : l'eau revenue en {:.0} h, les globules en {rouges:.0} jours", 24.0 * eau);
        assert!((0.3..3.0).contains(&eau) && (14.0..60.0).contains(&rouges));
    }
}

mod ferme {
    use science::vivant::bete::*;

    /// Un pre du Bassin parisien donne six a douze tonnes de matiere seche par hectare et par an, presque rien l'hiver, et deux
    /// tiers entre avril et juillet.
    #[test]
    fn l_herbe_d_une_annee() {
        use science::vivant::ciel::Jour;
        // Paris, mois par mois : temperature, ecart, nuages, humidite, vent, pluie du jour (mm).
        let mois = [
            [4.9, 5.0, 0.75, 0.86, 3.5, 1.7], [5.6, 6.3, 0.70, 0.81, 3.6, 1.6], [8.8, 8.2, 0.62, 0.75, 3.7, 1.6], [11.5, 9.7, 0.58, 0.70, 3.4, 1.7],
            [15.2, 9.9, 0.57, 0.70, 3.1, 2.1], [18.3, 10.2, 0.53, 0.69, 3.0, 1.7], [20.5, 10.5, 0.48, 0.68, 3.0, 2.0], [20.3, 10.4, 0.48, 0.70, 2.8, 1.7],
            [16.9, 9.4, 0.52, 0.75, 2.9, 1.6], [13.0, 7.3, 0.62, 0.82, 3.2, 1.9], [8.3, 5.6, 0.73, 0.87, 3.3, 1.9], [5.5, 4.8, 0.77, 0.88, 3.5, 2.0],
        ];
        let par_mois: Vec<f64> = (0..12)
            .map(|k| {
                let (m, n) = (mois[k], 15.0 + 30.4 * k as f64);
                let j = Jour::du_lieu(48.9, n, m[0], m[1], m[2], m[3], m[4], m[5], 50.0);
                30.4 * herbe(&j, (m[5] / (0.8 * j.et0(48.9, n, 50.0)).max(0.3)).clamp(0.15, 1.0)) / 100.0
            })
            .collect();
        let an: f64 = par_mois.iter().sum();
        println!("herbe : {an:.1} t/ha, mois par mois {par_mois:.1?}");
        assert!((6.0..12.0).contains(&an) && par_mois[0] < 0.2 && par_mois[4] > 1.0);
    }

    use science::vivant::ciel::soleil;

    fn n(mot: &str) -> u8 {
        espece(mot).unwrap()
    }
    /// Elle mange a volonte `jours` durant ; ce qu'elle a mange (kg tel quel) et pris (kg).
    fn engraisser(b: &mut Bete, ration: &Fourrage, jours: f64) -> (f64, f64, Produit) {
        let avant = b.masse;
        let p = b.vivre(ration, f64::INFINITY, 12.0, jours);
        (p.mange / ration.ms, b.masse - avant, p)
    }

    /// Une vache de 650 kg vit de 60 MJ par jour : le foin la tient, la paille seule l'amaigrit ; le cochon ne vit pas de paille.
    #[test]
    fn l_entretien_et_l_appetit() {
        let v = Bete::agee(n("vache"), true, 2000.0);
        println!("vache de {:.0} kg : {:.0} MJ par jour pour vivre", v.masse, v.entretien());
        assert!((630.0..660.0).contains(&v.masse) && (58.0..70.0).contains(&v.entretien()));
        let mut tableau = vec![];
        for (nom, mot, ration) in [("vache au foin", "vache", FOIN), ("vache a la paille", "vache", PAILLE), ("cochon a la paille", "cochon", PAILLE)] {
            let mut b = Bete::agee(n(mot), true, 800.0);
            let avant = b.masse;
            let p = b.vivre(&ration, f64::INFINITY, 12.0, 30.0);
            println!("{nom} : {:.1} kg de matiere seche par jour, {:+.1} % en un mois, {:.0} kg de fumier par jour", p.mange / 30.0, 100.0 * (b.masse / avant - 1.0), p.fumier / 30.0);
            tableau.push((b.masse / avant - 1.0, p.fumier / 30.0));
        }
        assert!(tableau[0].0 > -0.02 && (15.0..40.0).contains(&tableau[0].1));
        assert!((-0.08..-0.01).contains(&tableau[1].0));
        assert!(tableau[2].0 < -0.05);
    }

    /// Le poulet de chair fait 2,5 a 3 kg en six semaines, pour 1,6 kg d'aliment par kilo ; le cochon passe de 25 a 115 kg en
    /// trois mois et demi, pour 2,5 a 3 kg par kilo.
    #[test]
    fn le_poulet_et_le_cochon() {
        let volaille = Fourrage::melange(&[(GRAIN_MAIS, 0.55), (TOURTEAU_SOJA, 0.35), (GRAIN_BLE, 0.06), (HUILE, 0.04)]);
        let mut b = Bete::nee(n("poulet"), false);
        let (mange, pris, _) = engraisser(&mut b, &volaille, 42.0);
        println!("poulet : {:.2} kg a six semaines, {:.2} kg d'aliment par kilo ({:.1} MJ par kilo d'aliment)", b.masse, mange / pris, volaille.em_pour(b.espece()) * volaille.ms);
        assert!((2.3..3.2).contains(&b.masse) && (1.4..1.9).contains(&(mange / pris)));

        let porc = Fourrage::melange(&[(GRAIN_BLE, 0.55), (GRAIN_ORGE, 0.23), (TOURTEAU_SOJA, 0.22)]);
        let mut b = Bete::nee(n("cochon"), false);
        while b.masse < 25.0 {
            b.vivre(&porc, f64::INFINITY, 12.0, 1.0);
        }
        let (mut mange, mut jours, avant) = (0.0, 0.0, b.masse);
        while b.masse < 115.0 && jours < 300.0 {
            mange += b.vivre(&porc, f64::INFINITY, 12.0, 1.0).mange / porc.ms;
            jours += 1.0;
        }
        println!("cochon : de 25 a 115 kg en {jours:.0} jours ({:.2} kg par jour), {:.2} kg d'aliment par kilo, {:.0} kg de carcasse", (b.masse - avant) / jours, mange / (b.masse - avant), b.carcasse());
        assert!((80.0..130.0).contains(&jours) && (2.3..3.2).contains(&(mange / (b.masse - avant))));
    }

    /// Un boeuf de 300 kg prend 1,5 kg par jour au grain, pour 6 kg de matiere seche par kilo ; a l'herbe, moins d'un kilo.
    #[test]
    fn le_boeuf_a_l_herbe_et_au_grain() {
        let grain = Fourrage::melange(&[(GRAIN_MAIS, 0.7), (ENSILAGE, 0.2), (TOURTEAU_SOJA, 0.1)]);
        let mut gains = vec![];
        for (nom, ration) in [("au grain", grain), ("a l'herbe", HERBE)] {
            let mut b = Bete::agee(n("vache"), false, 210.0);
            let avant = b.masse;
            let p = b.vivre(&ration, f64::INFINITY, 12.0, 150.0);
            let gain = (b.masse - avant) / 150.0;
            println!("boeuf de {avant:.0} kg {nom} : {gain:.2} kg par jour, {:.1} kg de matiere seche par kilo", p.mange / (b.masse - avant));
            gains.push((gain, p.mange / (b.masse - avant)));
        }
        assert!((1.3..1.9).contains(&gains[0].0) && (5.0..8.0).contains(&gains[0].1));
        assert!((0.6..1.1).contains(&gains[1].0));
    }

    /// Une vache bien nourrie donne 7 000 a 10 000 litres en dix mois ; au foin seul, deux fois moins, et elle maigrit.
    #[test]
    fn le_lait() {
        let ration = Fourrage::melange(&[(ENSILAGE, 0.55), (GRAIN_BLE, 0.25), (TOURTEAU_SOJA, 0.15), (FOIN, 0.05)]);
        let mut litres = vec![];
        for (nom, r) in [("bien nourrie", ration), ("au foin", FOIN)] {
            let mut v = Bete::agee(n("vache"), true, 1500.0);
            v.saillir();
            v.vivre(&FOIN, f64::INFINITY, 12.0, 283.0);
            v.mettre_bas(0.5);
            let (mut total, mut fort, mut quand) = (0.0, 0.0, 0.0);
            for j in 0..305 {
                let p = v.vivre(&r, f64::INFINITY, 12.0, 1.0);
                total += p.lait;
                if p.lait > fort {
                    (fort, quand) = (p.lait, j as f64);
                }
            }
            println!("vache {nom} : {total:.0} L en dix mois, {fort:.1} L au plus fort (jour {quand:.0}), reserve {:.0} kg", v.reserve);
            litres.push((total, quand));
        }
        assert!((6500.0..11000.0).contains(&litres[0].0) && (30.0..80.0).contains(&litres[0].1));
        assert!((2500.0..5500.0).contains(&litres[1].0));
    }

    /// Une pondeuse donne pres de 300 oeufs par an sous seize heures de lumiere ; a la lumiere du jour, a Paris, deux fois moins.
    #[test]
    fn les_oeufs() {
        let ration = Fourrage::melange(&[(GRAIN_MAIS, 0.4), (GRAIN_BLE, 0.3), (TOURTEAU_SOJA, 0.25), (HUILE, 0.05)]);
        let mut oeufs = vec![];
        for lampe in [true, false] {
            let mut b = Bete::agee(n("poule"), true, 140.0);
            let mut total = 0.0;
            for j in 0..365 {
                let jour = if lampe { 16.0 } else { soleil(48.8, j as f64).1 };
                total += b.vivre(&ration, f64::INFINITY, jour, 1.0).oeufs;
            }
            println!("poule {} : {total:.0} oeufs par an", if lampe { "sous la lampe" } else { "a la lumiere du jour" });
            oeufs.push(total);
        }
        assert!((270.0..335.0).contains(&oeufs[0]) && (130.0..230.0).contains(&oeufs[1]));
    }

    /// Les petits viennent a terme : 283 jours pour le veau, 147 pour l'agneau, 31 pour le lapereau ; le lapin fait 2,5 kg a
    /// dix semaines.
    #[test]
    fn les_petits() {
        for (mot, jours, de, a) in [("vache", 283.0f64, 1, 1), ("mouton", 147.0, 1, 2), ("lapin", 31.0, 8, 8), ("cochon", 114.0, 11, 11)] {
            let mut b = Bete::agee(n(mot), true, 1000.0);
            assert!(b.saillir());
            let mut t = 0.0f64;
            while !b.vivre(&FOIN, f64::INFINITY, 12.0, 1.0).a_terme {
                t += 1.0;
            }
            let petits = b.mettre_bas(0.6);
            println!("{mot} : {petits} petit(s) apres {:.0} jours", t + 1.0);
            assert!((t + 1.0 - jours).abs() < 1.5 && (de..=a).contains(&petits));
        }
        // (Un granule du commerce : un tiers de luzerne ou de foin, le reste en grain et tourteau.)
        let ration = Fourrage::melange(&[(FOIN, 0.33), (GRAIN_ORGE, 0.45), (TOURTEAU_SOJA, 0.22)]);
        let mut l = Bete::nee(n("lapin"), true);
        l.vivre(&ration, f64::INFINITY, 12.0, 70.0);
        println!("lapin : {:.2} kg a dix semaines", l.masse);
        assert!((2.1..2.9).contains(&l.masse));
    }
}

mod peuples {
    use science::vivant::peuple::*;

    /// Prendre un peu moins que `rK/4`, et le stock tient ; un peu plus, et il s'eteint en quelques decennies.
    #[test]
    fn la_plus_grande_prise() {
        let mut fins = vec![];
        for part in [0.9, 1.1] {
            let mut s = Stock { n: 1.0, r: 0.4, k: 1.0 };
            let msy = s.prise_durable();
            let mut pris = 0.0;
            let mut eteint = None;
            for an in 0..80 {
                pris += s.vivre(1.0, part * msy);
                if s.n < 0.02 && eteint.is_none() {
                    eteint = Some(an);
                }
            }
            println!("prise de {part} fois rK/4 : stock a {:.2} K apres 80 ans, {pris:.1} K pris, eteint {eteint:?}", s.n);
            fins.push((s.n, eteint));
        }
        assert!(fins[0].0 > 0.5 && fins[0].1.is_none());
        assert!(matches!(fins[1].1, Some(a) if a < 60));
    }

    /// Le lievre et le lynx tournent en neuf a douze ans (9,6 dans les registres) ; le lynx suit le lievre d'un a quatre ans.
    #[test]
    fn le_lievre_et_le_lynx() {
        let mut c = LIEVRE_ET_LYNX;
        c.vivre(60.0);
        let mut l = vec![];
        for k in 0..800 {
            c.vivre(0.1);
            l.push((k as f64 * 0.1, c.proie, c.chasseur));
        }
        let pics = |i: usize| -> Vec<f64> {
            (1..l.len() - 1).filter(|&k| { let v = |k: usize| if i == 1 { l[k].1 } else { l[k].2 }; v(k) > v(k - 1) && v(k) >= v(k + 1) }).map(|k| l[k].0).collect()
        };
        let (p, q) = (pics(1), pics(2));
        let periode = (p[p.len() - 1] - p[0]) / (p.len() - 1) as f64;
        let retard = q.iter().map(|&t| t - p[0]).filter(|&d| d >= 0.0).fold(f64::MAX, f64::min);
        let (bas, haut) = l.iter().fold((f64::MAX, 0.0f64), |a, x| (a.0.min(x.1), a.1.max(x.1)));
        println!("lievre et lynx : un tour en {periode:.1} ans, le lynx suit de {retard:.1} an(s), lievres de {bas:.0} a {haut:.0} par km2");
        assert!((9.0..12.0).contains(&periode) && (1.0..4.0).contains(&retard) && haut > 5.0 * bas);
    }

    /// Les rennes de Saint-Matthieu : 29 en 1944, 1 350 en 1957, 6 000 en 1963, 42 en 1966, apres un hiver de neiges record.
    #[test]
    fn les_rennes_de_saint_matthieu() {
        let mut p = SAINT_MATTHIEU;
        let mut l = vec![];
        for an in 1944..1970 {
            l.push((an, p.betes, p.herbe));
            p.vivre(1.0, if an == 1963 { 0.3 } else { 0.0 });
        }
        let a = |an: i32| l.iter().find(|x| x.0 == an).unwrap().1;
        let (pic, quand) = l.iter().fold((0.0, 0), |m, x| if x.1 > m.0 { (x.1, x.0) } else { m });
        println!("rennes : {:.0} en 1957, {pic:.0} en {quand}, {:.0} en 1966 ; lichen {:.0} t en 1966", a(1957), a(1966), l.iter().find(|x| x.0 == 1966).unwrap().2);
        assert!((900.0..2000.0).contains(&a(1957)) && (4000.0..8000.0).contains(&pic) && (1962..=1964).contains(&quand) && (5.0..150.0).contains(&a(1966)));
    }
}

mod heredite {
    use science::vivant::heredite::*;

    /// Les pois de Mendel : 7 324 graines de la deuxieme generation, trois rondes pour une ridee (5 474 et 1 850) ; pour deux
    /// caracteres, 315, 108, 101, 32 sur 556.
    #[test]
    fn les_pois_de_mendel() {
        let mut h = Hasard(1865);
        let f1 = croiser([true, true], [false, false], &mut h);
        let rondes = (0..7324).filter(|_| se_voit(croiser(f1, f1, &mut h))).count();
        let rapport = rondes as f64 / (7324 - rondes) as f64;
        println!("pois : {rondes} ronds pour {} rides ({rapport:.2} pour 1 ; Mendel 2,96)", 7324 - rondes);
        assert!(!se_voit([false, false]) && se_voit(f1) && (2.8..3.2).contains(&rapport));
        let mut classes = [0.0f64; 4];
        for _ in 0..556 {
            let (a, b) = (se_voit(croiser([true, false], [true, false], &mut h)), se_voit(croiser([true, false], [true, false], &mut h)));
            classes[(!a as usize) * 2 + !b as usize] += 1.0;
        }
        let attendu = [9.0, 3.0, 3.0, 1.0].map(|x| x / 16.0 * 556.0);
        let khi2: f64 = (0..4).map(|k| (classes[k] - attendu[k]).powi(2) / attendu[k]).sum();
        println!("deux caracteres : {classes:?} (Mendel 315, 108, 101, 32), khi-deux {khi2:.2}");
        assert!(khi2 < 7.8);
    }

    /// Ce qu'on gagne a garder les meilleurs : `R = h2 S`, generation apres generation ; et le progres du lait chez la Holstein,
    /// une centaine de kilos par an.
    #[test]
    fn l_equation_de_l_eleveur() {
        let mut h = Hasard(42);
        // h2 = 0,3 : ecart genetique racine de 0,3, ecart de milieu racine de 0,7.
        let mut l = Lignee::nouvelle(4000, 100.0, 0.3f64.sqrt() * 10.0, 0.7f64.sqrt() * 10.0, &mut h);
        let mut ecarts = vec![];
        for _ in 0..5 {
            let avant = l.moyenne();
            let s = l.generation(0.2, &mut h);
            ecarts.push(((l.moyenne() - avant) / s, s));
        }
        println!("R/S sur cinq generations : {:.2?} (h2 = 0,3 au depart) ; i(20 %) = {:.2}", ecarts.iter().map(|x| x.0).collect::<Vec<_>>(), intensite(0.2));
        assert!((ecarts[0].0 - 0.3).abs() < 0.05 && (intensite(0.2) - 1.40).abs() < 0.01);
        // (R/S baisse un peu a chaque generation : trier reduit l'ecart genetique, c'est l'effet Bulmer.)
        // Le lait : h2 0,3, 1 500 kg d'ecart, des taureaux tries au centieme et des vaches a moitie, six ans entre generations
        // (le testage des taureaux sur leurs filles, avant la genomique).
        let i = 0.5 * (intensite(0.01) + intensite(0.5));
        let an = progres_par_an(0.3, i, 1500.0, 6.0);
        println!("Holstein : {an:.0} kg de lait par an et par generation de selection");
        assert!((90.0..150.0).contains(&an));
    }

    /// Un seul taureau pour cinquante vaches : l'effectif qui compte est de quatre. Dix reproducteurs pendant dix generations :
    /// il reste six dixiemes de la diversite.
    #[test]
    fn le_petit_troupeau() {
        assert!((effectif(1.0, 50.0) - 3.92).abs() < 0.01);
        let mut h = Hasard(7);
        // Cinq males, cinq femelles, 400 lieux ou chacun porte deux formes au depart.
        let (n, lieux) = (10usize, 400usize);
        let mut b: Vec<Vec<[u16; 2]>> = (0..n).map(|k| (0..lieux).map(|_| [2 * k as u16, 2 * k as u16 + 1]).collect()).collect();
        let diversite = |b: &Vec<Vec<[u16; 2]>>| -> f64 {
            // La part des lieux ou deux genes tires au hasard dans le troupeau different.
            let mut d = 0.0;
            for l in 0..lieux {
                let g: Vec<u16> = b.iter().flat_map(|x| x[l]).collect();
                let m = g.len() as f64;
                let mut memes = 0.0;
                for i in 0..g.len() {
                    for j in 0..g.len() {
                        if i != j && g[i] == g[j] {
                            memes += 1.0;
                        }
                    }
                }
                d += 1.0 - memes / (m * (m - 1.0));
            }
            d / lieux as f64
        };
        let depart = diversite(&b);
        for _ in 0..10 {
            b = (0..n)
                .map(|_| {
                    let p = &b[(h.suivant() % 5) as usize];
                    let m = &b[5 + (h.suivant() % 5) as usize];
                    (0..lieux).map(|l| [p[l][h.piece() as usize], m[l][h.piece() as usize]]).collect()
                })
                .collect();
        }
        let reste = diversite(&b) / depart;
        println!("petit troupeau : {:.2} de la diversite apres dix generations (attendu {:.2})", reste, 1.0 - consanguinite(10.0, 10.0));
        assert!((reste - (1.0 - consanguinite(10.0, 10.0))).abs() < 0.08);
    }
}

mod conserve {
    use science::vivant::conserve::*;

    /// La viande fraiche : deux semaines a zero degre, une a quatre, un jour a vingt ; congelee, elle ne se gate plus. Le lait
    /// pasteurise : une dizaine de jours au froid. Le pain moisit en une semaine ; seche, il se garde.
    #[test]
    fn ce_qui_se_garde() {
        let v = Denree::viande();
        let jours = [0.0, 4.0, 20.0, -18.0].map(|t| v.se_garde(t, 400.0));
        println!("viande : {:.1} j a 0 degre, {:.1} a 4, {:.1} a 20, {:.0} congelee", jours[0], jours[1], jours[2], jours[3]);
        assert!((9.0..18.0).contains(&jours[0]) && (4.0..8.0).contains(&jours[1]) && (0.5..1.6).contains(&jours[2]) && jours[3] >= 400.0);
        let l = Denree::lait_pasteurise();
        let (froid, chaud) = (l.se_garde(4.0, 100.0), l.se_garde(20.0, 100.0));
        println!("lait pasteurise : {froid:.1} j au froid, {chaud:.1} a 20 degres");
        assert!((6.0..15.0).contains(&froid) && chaud < 1.6);
        let p = Denree::pain();
        let (frais, sec) = (p.se_garde(20.0, 400.0), p.sechee(0.4).se_garde(20.0, 400.0));
        println!("pain : moisi en {frais:.1} j ; biscuit sec : {sec:.0} j");
        assert!((4.0..9.0).contains(&frais) && sec >= 400.0);
    }

    /// Le sel, le sechage et l'acidite conservent : le jambon sale et seche, la viande sechee, la choucroute sous sa saumure, le
    /// miel ; la confiture se garde fermee.
    #[test]
    fn le_sel_le_sec_et_l_acide() {
        for (nom, d, t) in [
            ("viande sechee", Denree::viande().sechee(0.75), 25.0),
            ("choucroute sous saumure", Denree { air: false, ..Denree::viande() }.sechee(0.97).aigrie(3.6), 18.0),
            ("miel", Denree { bacteries: 2.0, moisissures: 2.0, ..Denree::pain() }.sechee(0.6), 25.0),
            ("confiture fermee", Denree { air: false, ..Denree::pain() }.chauffee().sechee(0.82).aigrie(3.3), 20.0),
        ] {
            let j = d.se_garde(t, 365.0);
            println!("{nom} : se garde {j:.0} j a {t} degres");
            assert!(j >= 365.0, "{nom}");
        }
        // Le jambon sale et seche ne pourrit pas ; il se couvre d'une moisissure de surface, qu'on brosse.
        let mut j = Denree::viande().sechee(0.88);
        j.vivre(15.0, 24.0 * 365.0);
        println!("jambon sec apres un an : bacteries {:.1}, moisissures {:.1}", j.bacteries, j.moisissures);
        assert!(j.bacteries < 3.5 && j.moisissures >= 5.0);
        // Mais la viande cuite se gate comme la crue, une fois les microbes revenus de l'air.
        let mut c = Denree::viande().chauffee();
        c.bacteries = 2.0;
        assert!(c.se_garde(20.0, 30.0) < 2.0);
    }

    /// Un mout de raisin a 220 g de sucre par litre fait un vin de treize degres en une a trois semaines ; trop sucre, la levure
    /// s'arrete vers quinze degres et le vin reste doux ; au froid, elle traine.
    #[test]
    fn le_vin() {
        let mut v = Cuve { sucre: 220.0, alcool: 0.0, gaz: 0.0 };
        let mut h = 0.0;
        while v.sucre > 2.0 && h < 2000.0 {
            v.fermenter(20.0, 6.0);
            h += 6.0;
        }
        println!("vin : {:.1} degres en {:.0} jours, {:.0} g de gaz par litre", v.degres(), h / 24.0, v.gaz);
        assert!((12.0..14.0).contains(&v.degres()) && (7.0..21.0).contains(&(h / 24.0)));
        let mut doux = Cuve { sucre: 400.0, alcool: 0.0, gaz: 0.0 };
        doux.fermenter(20.0, 24.0 * 120.0);
        println!("mout tres sucre : {:.1} degres, {:.0} g de sucre restent", doux.degres(), doux.sucre);
        assert!((13.5..15.0).contains(&doux.degres()) && doux.sucre > 60.0);
        let mut froid = Cuve { sucre: 220.0, alcool: 0.0, gaz: 0.0 };
        let mut hf = 0.0;
        while froid.sucre > 2.0 && hf < 5000.0 {
            froid.fermenter(10.0, 6.0);
            hf += 6.0;
        }
        println!("vin a dix degres : {:.0} jours", hf / 24.0);
        assert!(hf > 1.7 * h);
    }
}

mod societe {
    use science::vivant::societe::*;

    /// Gregory King, 1696 : un dixieme de recolte en moins, le prix monte de trois dixiemes ; deux, de huit ; trois, de seize ;
    /// quatre, de vingt-huit ; cinq, de quarante-cinq. Avec un grenier, les annees maigres pesent moins.
    #[test]
    fn la_loi_de_king() {
        for (manque, hausse) in [(0.1, 0.3), (0.2, 0.8), (0.3, 1.6), (0.4, 2.8), (0.5, 4.5)] {
            let p = BLE.prix_de(1.0 - manque);
            println!("recolte courte de {:.0} % : prix x {p:.2} (King : x {:.1})", 100.0 * manque, 1.0 + hausse);
            assert!((p / (1.0 + hausse) - 1.0).abs() < 0.12);
        }
        let recoltes = [1.1, 1.05, 1.0, 0.75, 1.0, 1.05];
        let (mut sans, mut avec) = (BLE, BLE);
        let a: Vec<f64> = recoltes.iter().map(|&r| sans.annee(r, 0.0)).collect();
        let b: Vec<f64> = recoltes.iter().map(|&r| avec.annee(r, 0.15)).collect();
        println!("prix sans grenier {a:.2?}, avec {b:.2?}");
        assert!(b[3] < 0.75 * a[3]);
    }

    /// Wright, 1936 : chaque doublement du nombre d'avions en garde les quatre cinquiemes du travail ; le millieme coute un
    /// dixieme du premier.
    #[test]
    fn la_courbe_d_apprentissage() {
        let c = [2.0, 4.0, 1000.0].map(|n| cout_appris(1.0, n, 0.8));
        println!("deuxieme {:.2}, quatrieme {:.2}, millieme {:.3}", c[0], c[1], c[2]);
        assert!((c[0] - 0.8).abs() < 1e-9 && (c[1] - 0.64).abs() < 1e-9 && (0.10..0.115).contains(&c[2]));
    }

    /// Ebbinghaus, 1885 : il gardait 58 % d'une liste apres vingt minutes, 44 % apres une heure, 34 % apres un jour, 25 % apres
    /// six jours, 21 % apres un mois.
    #[test]
    fn la_courbe_de_l_oubli() {
        for (min, garde) in [(20.0, 0.582), (60.0, 0.442), (525.0, 0.358), (1440.0, 0.337), (2880.0, 0.278), (8640.0, 0.254), (44640.0, 0.211)] {
            let s = souvenir(min);
            println!("apres {min:.0} min : {:.0} % (Ebbinghaus {:.0} %)", 100.0 * s, 100.0 * garde);
            assert!((s - garde).abs() < 0.04);
        }
    }

    /// Un hectare de ble d'aujourd'hui nourrit une trentaine de personnes ; au Moyen Age, ou l'on gardait un grain sur quatre
    /// pour semer, deux ou trois.
    #[test]
    fn ce_qu_un_hectare_nourrit() {
        let (auj, jadis) = (nourrit(8.0, 0.18, 3400.0, 0.15), nourrit(0.8, 0.2, 3400.0, 0.15));
        println!("un hectare de ble : {auj:.0} personnes aujourd'hui, {jadis:.1} au Moyen Age");
        assert!((22.0..35.0).contains(&auj) && (1.5..3.0).contains(&jadis));
    }
}

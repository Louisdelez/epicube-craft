//! De quoi rouler, naviguer et voler. Un engin va vers +X ; ses essieux sont le long de Z.
use super::*;

/// Un arbre d'acier de quatre centimetres : quatre tiges de deux, dans les quatre cases du milieu.
fn arbre() -> Corps {
    fil("acier", 20_000)
}
/// Une roue d'un metre, d'axe Z : un pneu creux d'un centimetre de gomme, un disque de tole, un moyeu.
pub fn roue() -> Plan {
    let mut p = Plan::nouveau("Roue à pneu");
    p.remplir(feuille("aluminium", 4000), |q| d(q, 2) < 6.2 && dans(q[2], 7, 9));
    p.remplir(feuille("caoutchouc", 10_000), |q| d(q, 2) < 7.8 && d(q, 2) > 5.6 && dans(q[2], 6, 10));
    p.remplir(arbre(), |q| d(q, 2) < 1.5);
    tourne_librement(p)
}
/// La meme en bois, cerclee de fer.
pub fn roue_de_bois() -> Plan {
    let mut p = Plan::nouveau("Roue de charrette");
    p.remplir(massif("chene"), |q| d(q, 2) < 6.9 && dans(q[2], 7, 9) && (d(q, 2) > 5.2 || dans(q[0], 7, 9) || dans(q[1], 7, 9) || q[0].abs_diff(q[1]) < 2 || (q[0] + q[1]).abs_diff(15) < 2));
    p.remplir(feuille("fer", 8000), |q| d(q, 2) < 7.8 && d(q, 2) >= 6.9 && dans(q[2], 7, 9));
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    tourne_librement(p)
}
/// Ce qui porte deux roues, une de chaque cote : un arbre d'acier, et un montant vers le haut.
pub fn essieu() -> Plan {
    let mut p = Plan::nouveau("Essieu");
    p.remplir(arbre(), |q| d(q, 2) < 1.5);
    p.remplir(massif("chene"), |q| dans(q[0], 5, 11) && dans(q[2], 4, 12) && q[1] > 5 && d(q, 2) >= 1.5);
    p.liaisons[4] = Liaison::Pivot;
    p.liaisons[5] = Liaison::Pivot;
    p
}
/// Un plancher de pin de six centimetres, au bas du bloc.
pub fn plancher() -> Plan {
    let mut p = Plan::nouveau("Plancher");
    p.remplir(massif("pin"), |q| q[1] == 0);
    p
}
/// Le meme, dont le dessous tourne : ce qui s'y accroche se dirige.
pub fn plancher_pivot() -> Plan {
    let mut p = plancher();
    p.nom = "Plancher à pivot".into();
    p.liaisons[3] = Liaison::Pivot;
    p
}

/// Une charrette : quatre roues, un plancher de `long` metres ; l'essieu avant tourne.
pub fn charrette(long: i32, roue: Plan) -> Montage {
    let mut l = Vec::new();
    for x in [0, long - 1] {
        l.push(([x, 0, 0], essieu(), 0));
        l.push(([x, 0, -1], roue.clone(), 0));
        l.push(([x, 0, 1], roue.clone(), 0));
    }
    for x in 0..long {
        l.push(([x, 1, 0], if x == long - 1 { plancher_pivot() } else { plancher() }, 0));
    }
    l
}

/// Une caisse de planches fermee : un plancher qu'on peut charger, et bâtir dessus.
pub fn caisson() -> Plan {
    let mut p = Plan::nouveau("Caisson");
    p.remplir(feuille("pin", 12_000), |q| q.iter().any(|x| *x == 0 || *x == 15));
    p
}
/// Une poulie de `rayon` cases, d'axe Z : elle tient a ce qui la suit et la precede.
pub fn poulie(nom: &str, rayon: f64) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(arbre(), |q| d(q, 2) < 1.5);
    p.remplir(massif("chene"), |q| d(q, 2) < rayon && dans(q[2], 6, 10) || d(q, 2) < 2.2);
    tourne_librement(p)
}
/// Un moteur a courant continu leger, d'axe Z, son arbre en `p` : l'induit entre ses deux poles, le collecteur entre ses balais
/// devant lui. Son arbre continue vers +Z.
pub fn moteur_leger(c: &mut Cablage, p: P3) {
    let en = |x: i32, y: i32, z: i32| [p[0] + x, p[1] + y, p[2] + z];
    c.pose(en(0, 0, 0), induit_leger(), 0).pose(en(0, 0, 1), collecteur_leger(), 0);
    c.pose(en(-1, 0, 0), pole(true), 0).pose(en(1, 0, 0), pole(false), 0);
    c.pose(en(0, 1, 1), balai_leger(), 0).pose(en(0, -1, 1), balai_leger(), vers(&[(3, 2)]));
}
/// Un aimant plat sur son pied, contre la face +X : son nord regarde le rotor, ou son sud contre la face -X.
pub fn pole(nord: bool) -> Plan {
    let mut p = Plan::nouveau(if nord { "Pôle nord" } else { "Pôle sud" });
    let x = |q: [usize; 3]| if nord { 15 - q[0] } else { q[0] };
    p.remplir(aimant("neodyme", 0), |q| x(q) == 0 && dans(q[1], 3, 13) && dans(q[2], 3, 13));
    p.remplir(massif("chene"), |q| dans(x(q), 1, 3) && dans(q[2], 3, 13) && q[1] < 14 || q[1] < 2 && dans(q[2], 3, 13) && x(q) < 12);
    p
}
/// Un induit a deux bobines en croix : l'une tire pendant que l'autre passe son point mort. Quatre plots sur la face +Z.
pub fn induit_leger() -> Plan {
    let mut p = Plan::nouveau("Induit à deux bobines");
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    p.remplir(bobinage("cuivre", 12_000, 0), |q| dans(q[0], 6, 10) && dans(q[1], 5, 11) && dans(q[2], 1, 6));
    p.remplir(bobinage("cuivre", 12_000, 2), |q| dans(q[1], 6, 10) && dans(q[0], 5, 11) && dans(q[2], 8, 13));
    p.remplir(massif("fer"), |q| dans(q[0], 2, 14) && dans(q[1], 7, 9) && dans(q[2], 2, 5) || dans(q[1], 2, 14) && dans(q[0], 7, 9) && dans(q[2], 9, 12));
    let bord = |x: usize| x.min(15 - x);
    p.remplir(massif("cuivre"), |q| dans(q[1], 7, 9) && (q[2] == 6 && dans(bord(q[0]), 3, 7) || bord(q[0]) == 3 && q[2] >= 6));
    p.remplir(massif("cuivre"), |q| dans(q[0], 7, 9) && (q[2] == 13 && dans(bord(q[1]), 3, 7) || bord(q[1]) == 3 && q[2] >= 13));
    p.liaisons[5] = Liaison::Pivot;
    p
}
/// Un collecteur de tole de cuivre, a quatre lames, sur un tambour de bois.
pub fn collecteur_leger() -> Plan {
    let mut p = Plan::nouveau("Collecteur à 4 lames");
    p.remplir(feuille("chene", 20_000), |q| d(q, 2) < 6.6 && d(q, 2) >= 5.6 && q[2] < 14 || dans(q[2], 6, 8) && d(q, 2) < 6.6);
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    let lame = |q: [usize; 3]| { let (x, y) = ((q[0] as f64 - 7.5).abs(), (q[1] as f64 - 7.5).abs()); (x - y).abs() > 0.5 };
    p.remplir(feuille("cuivre", 3000), |q| lame(q) && (d(q, 2) >= 6.6 && d(q, 2) < 7.8 && q[2] < 14 || q[2] == 0 && d(q, 2) >= 3.0 && d(q, 2) < 7.8));
    p
}
/// Un balai de graphite dans un porte-balai de bois : il frotte par -Y et sort par +Y.
pub fn balai_leger() -> Plan {
    let mut p = Plan::nouveau("Porte-balai");
    p.remplir(massif("chene"), |q| dans(q[0], 5, 11) && dans(q[2], 6, 10) && q[1] > 3 || q[1] == 15 && dans(q[2], 5, 11));
    p.remplir(massif("graphite"), |q| dans(q[0], 6, 10) && dans(q[2], 7, 9) && q[1] < 8);
    p.remplir(massif("cuivre"), |q| dans(q[0], 7, 9) && dans(q[2], 7, 9) && q[1] >= 8);
    p.liaisons[3] = Liaison::Libre;
    p
}
/// Un palier de bois a coquille d'acier, sur son pied.
pub fn palier_leger() -> Plan {
    let mut p = Plan::nouveau("Palier de bois");
    p.remplir(massif("chene"), |q| q[1] < 2 && dans(q[2], 5, 11) || dans(q[0], 6, 10) && q[1] < 10 && dans(q[2], 6, 10));
    p.remplir(arbre(), |q| d(q, 2) < 1.5);
    p.liaisons[4] = Liaison::Pivot;
    p.liaisons[5] = Liaison::Pivot;
    p
}

/// Une planchette ou poser un levier, entre ce qui la tient de chaque cote.
pub fn tablette() -> Plan {
    let mut p = Plan::nouveau("Tablette");
    p.remplir(feuille("pin", 20_000), |q| q[1] == 15 && dans(q[2], 4, 12));
    p
}

/// Une voiture electrique : un pont de caissons de trois metres sur six, deux batteries, un moteur qui tire une roue arriere par
/// sa courroie, et l'essieu avant qui se dirige. Un levier sous la main ferme le courant.
pub fn voiture_electrique(volts: f64) -> Cablage {
    let mut c = Cablage::default();
    for x in [0, 5] {
        c.pose([x, 0, 0], essieu(), 0).pose([x, 0, -1], roue(), 0).pose([x, 0, 1], roue(), 0);
    }
    c.pose([0, 0, 2], poulie("Grande poulie", 7.6), 0);
    moteur_leger(&mut c, [3, 2, 0]);
    c.leger = true;
    c.pose([3, 2, -1], palier_leger(), 0).pose([3, 2, 2], poulie("Grande poulie", 7.6), 0);
    c.courroies.push(([3, 2, 2], [0, 0, 2], false));
    c.pile([1, 2, 1], 3, volts).pile([1, 3, 1], 3, volts);
    c.fil(&[[1, 4, 1], [1, 4, 1]]).fil(&[[3, 4, 1], [3, 4, 1]]).leviers.push([2, 4, 1]);
    c.pose([2, 3, 1], tablette(), 0);
    c.fil(&[[1, 1, 1], [1, 0, 1], [3, 0, 1]]);
    for x in 0..6 {
        for z in -1..=1 {
            if ![[1, 1, 1], [3, 1, 1]].contains(&[x, 1, z]) {
                c.pose([x, 1, z], if (x, z) == (5, 0) { plancher_pivot() } else { caisson() }, 0);
            }
        }
    }
    c
}

/// Une peau d'une case, a la hauteur que dit `h` ; a chaque marche, une case de plus tient les deux bords.
fn peau(q: [usize; 3], h: impl Fn(usize, usize) -> usize) -> bool {
    let (x, z) = (q[0], q[2]);
    let ici = h(x, z);
    let autour = [(x.saturating_sub(1), z), ((x + 1).min(15), z), (x, z.saturating_sub(1)), (x, (z + 1).min(15))];
    q[1] >= ici && q[1] <= autour.iter().map(|a| h(a.0, a.1)).max().unwrap().max(ici)
}
fn creuse(creux: f64, x: usize) -> usize {
    let x = (x as f64 + 0.5) / 16.0;
    (4.0 * creux * x * (1.0 - x)).round() as usize
}

/// Un panneau d'aile d'un metre carre et d'une case d'epais : du pin leger creux, entoile. `fleche` : son creux, en cases.
pub fn aile(nom: &str, creux: f64) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(feuille("pin", 6000), |q| peau(q, |x, _| creuse(creux, x)));
    p
}

/// Taille une forme de plusieurs blocs dans des pieces d'un bloc : `f` dit de quoi est fait chaque point (m).
pub fn sculpte(nom: &str, bas: P3, haut: P3, f: impl Fn(crate::geometrie::V3) -> Option<Corps>) -> Montage {
    let mut l = Vec::new();
    for x in bas[0]..haut[0] {
        for y in bas[1]..haut[1] {
            for z in bas[2]..haut[2] {
                let mut par_corps: Vec<(Corps, Vec<[usize; 3]>)> = Vec::new();
                for i in 0..CASES {
                    let q = place(i);
                    let p = [x, y, z].iter().zip(q).map(|(a, b)| *a as f64 + (b as f64 + 0.5) * H).collect::<Vec<_>>();
                    if let Some(c) = f([p[0], p[1], p[2]]) {
                        match par_corps.iter_mut().find(|x| x.0 == c) {
                            Some(x) => x.1.push(q),
                            None => par_corps.push((c, vec![q])),
                        }
                    }
                }
                if !par_corps.is_empty() {
                    let mut p = Plan::nouveau(nom);
                    for (c, l) in par_corps {
                        p.remplir(c, |q| l.binary_search_by_key(&rang(q), |x| rang(*x)).is_ok());
                    }
                    l.push(([x, y, z], p, 0));
                }
            }
        }
    }
    l
}

/// Un metre de moteur : un tube de tole d'acier plein de propergol, perce d'un canal rond de `canal` cases de rayon.
pub fn propulseur(canal: f64) -> Plan {
    let mut p = Plan::nouveau("Propulseur");
    p.remplir(feuille("acier", 6000), |q| dans_l_anneau(q, 6.9, 7.9));
    p.remplir(massif("propergol"), |q| d(q, 1) >= canal && d(q, 1) < 6.9);
    p
}
fn dans_l_anneau(q: [usize; 3], a: f64, b: f64) -> bool {
    d(q, 1) >= a && d(q, 1) < b
}
/// Le fond du moteur, et sa tuyere de graphite : elle se serre jusqu'a un col de `col` cases de rayon, puis s'ouvre vers le bas.
pub fn tuyere(col: f64) -> Plan {
    let mut p = Plan::nouveau("Tuyère");
    let dedans = |y: usize| if y >= 12 { col + (6.5 - col) * (y - 12) as f64 / 3.0 } else { col + (7.0 - col) * (12 - y) as f64 / 12.0 };
    p.remplir(massif("graphite"), |q| d(q, 1) >= dedans(q[1]) && d(q, 1) < 7.9 && (q[1] > 9 || d(q, 1) < dedans(q[1]) + 1.2));
    p.remplir(feuille("acier", 6000), |q| dans_l_anneau(q, 6.9, 7.9) && q[1] > 11);
    p
}
/// L'avant : un fond d'acier de six centimetres, et un cone de tole d'aluminium.
pub fn coiffe() -> Plan {
    let mut p = Plan::nouveau("Coiffe");
    let bord = |y: usize| 7.9 * (1.0 - (y as f64 / 16.0).powi(2)).max(0.0).sqrt();
    p.remplir(feuille("aluminium", 3000), |q| d(q, 1) < bord(q[1]) && (d(q, 1) >= bord(q[1]) - 1.3 || q[1] == 15));
    p.remplir(massif("acier"), |q| q[1] == 0 && d(q, 1) < 7.9);
    p
}
/// Un aileron de tole d'aluminium d'un quart de metre carre, debout, contre la face -X.
pub fn aileron() -> Plan {
    let mut p = Plan::nouveau("Aileron");
    p.remplir(feuille("aluminium", 8000), |q| q[2] == 7 && q[0] + q[1] / 2 < 12);
    p
}
/// Une fusee debout : sa tuyere en bas, `n` metres de propergol, sa coiffe, quatre ailerons.
pub fn fusee(n: i32, canal: f64, col: f64) -> Montage {
    let mut l = vec![([0, 0, 0], tuyere(col), 0), ([0, n + 1, 0], coiffe(), 0)];
    for y in 1..=n {
        l.push(([0, y, 0], propulseur(canal), 0));
    }
    // Un quart de tour autour de Y pour chaque aileron.
    for t in 0..24u8 {
        let r = crate::geometrie::tour(t);
        if crate::geometrie::tourne_i(&r, [0, 1, 0]) == [0, 1, 0] {
            let x = crate::geometrie::tourne_i(&r, [1, 0, 0]);
            l.push(([x[0], 1, x[2]], aileron(), t));
        }
    }
    l
}

/// Une manivelle a pedale, d'axe Z : on la tourne des pieds ou des mains.
pub fn manivelle() -> Plan {
    let mut p = Plan::nouveau("Manivelle");
    p.remplir(arbre(), |q| d(q, 2) < 1.5);
    p.remplir(massif("chene"), |q| dans(q[2], 6, 8) && dans(q[1], 7, 9) && dans(q[0], 8, 14) || dans(q[0], 12, 14) && dans(q[1], 7, 9) && dans(q[2], 8, 15));
    tourne_librement(p)
}
/// Une poutre de pin de douze centimetres, le long de X.
pub fn poutre() -> Plan {
    let mut p = Plan::nouveau("Poutre");
    p.remplir(massif("pin"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9));
    p
}
/// La meme, et un montant vers le haut.
pub fn poutre_montant() -> Plan {
    let mut p = poutre();
    p.nom = "Poutre à montant".into();
    p.remplir(massif("pin"), |q| q[1] > 8 && dans(q[0], 7, 9) && dans(q[2], 7, 9) || q[1] == 15 && dans(q[2], 5, 11));
    p
}

/// Une voiture a pedales : on pousse sur la manivelle, une courroie tire la roue arriere.
pub fn voiture_a_pedales() -> Cablage {
    let mut c = Cablage::default();
    for x in [0, 3] {
        c.pose([x, 0, 0], essieu(), 0).pose([x, 0, -1], roue(), 0).pose([x, 0, 1], roue(), 0);
    }
    for x in 0..4 {
        c.pose([x, 1, 0], if x == 3 { plancher_pivot() } else { caisson() }, 0);
    }
    c.pose([0, 0, 2], poulie("Grande poulie", 7.6), 0);
    c.pose([2, 2, 0], palier_leger(), 0).pose([2, 2, 1], manivelle(), 0).pose([2, 2, 2], poulie("Petite poulie", 3.0), 0);
    c.courroies.push(([2, 2, 2], [0, 0, 2], false));
    c
}

/// Un planeur de treize metres d'envergure : une aile creusee aux bouts releves, une poutre, un empennage. Le pilote se tient au
/// bout de la poutre, devant : c'est son poids qui l'equilibre.
pub fn planeur() -> Montage {
    let mut l: Montage = (-4..=4).map(|z| ([0, 2, z], aile("Aile creuse", 1.0), 0)).collect();
    for k in 0..2 {
        l.push(([0, 2, 5 + k], bout_d_aile(k as usize), 0));
        l.push(([0, 2, -5 - k], bout_d_aile(k as usize), 2));
    }
    for x in -5..=3 {
        l.push(([x, 1, 0], if x == 0 { poutre_montant() } else if x == -5 { empennage(true) } else { poutre() }, 0));
    }
    for z in [-2, -1, 1, 2] {
        l.push(([-5, 1, z], empennage(false), 0));
    }
    l.push(([-5, 2, 0], derive(), 0));
    l
}
/// Un bout d'aile qui se releve de quatre cases par metre, vers +Z : penche, il glisse vers le bas et se redresse. `k` : le premier
/// panneau, ou le suivant.
pub fn bout_d_aile(k: usize) -> Plan {
    let mut p = Plan::nouveau(if k == 0 { "Aile relevée" } else { "Bout d'aile relevé" });
    p.remplir(feuille("pin", 6000), |q| peau(q, |x, z| creuse(1.0, x) + 4 * k + (z + 2) / 4));
    p
}
/// Un plan fixe de contreplaque ; au milieu, la poutre le tient.
pub fn empennage(milieu: bool) -> Plan {
    let mut p = Plan::nouveau(if milieu { "Empennage à poutre" } else { "Empennage" });
    p.remplir(feuille("pin", 6000), |q| q[1] == 8);
    if milieu {
        p.remplir(massif("pin"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) || q[1] > 8 && dans(q[0], 6, 8) && q[2] == 7);
    }
    p
}
/// Un plan vertical d'un metre carre, le long de X.
pub fn derive() -> Plan {
    let mut p = Plan::nouveau("Dérive");
    p.remplir(feuille("pin", 6000), |q| q[2] == 7);
    p
}

/// Ou est son mat : assez en avant pour que le vent pousse juste devant sa quille ; il ne lofe ni n'abat tout seul.
const MAT: i32 = 4;

/// Un voilier de six metres : une coque de planches, une quille lestee de fonte (ou non), un mat qui tourne avec sa voile, un
/// gouvernail. Une main tient la voile par son ecoute.
pub fn voilier(quille: bool) -> Montage {
    let long = 6.0;
    // Pointue devant, carree derriere ; un fond rond.
    let demi = |x: f64, y: f64| {
        let u = (x / long - 0.45).max(0.0) / 0.55;
        1.35 * (1.0 - u * u) * (1.0 - (1.0 - y / 0.9).clamp(0.0, 1.0).powi(3)).max(0.0).sqrt()
    };
    let dedans = |x: f64, y: f64, z: f64| y > 0.0 && x > 0.0 && (z - 0.5).abs() < demi(x, y);
    let pin = feuille("pin", 12_000);
    let mut l = sculpte("Coque", [0, 0, -1], [6, 1, 2], |p| {
        let [x, y, z] = p;
        let bord = !dedans(x, y - H, z) || !dedans(x - H, y, z) || !dedans(x + H, y, z) || !dedans(x, y, z - H) || !dedans(x, y, z + H);
        // Un banc de quille au milieu : le mat, la quille et le gouvernail s'y tiennent.
        (dedans(x, y, z) && (bord || y < 2.0 * H) || y < 2.0 * H && (z - 0.5).abs() < 2.0 * H && x < 5.0).then_some(pin)
    });
    if quille {
        for x in 2..4 {
            l.push(([x, -1, 0], planche_de_quille(false), 0));
            l.push(([x, -2, 0], planche_de_quille(true), 0));
        }
    }
    // Le mat monte du fond ; sa voile commence au-dessus de la tete de l'equipage.
    for (x, nom, pivot) in [(MAT, "Pied de mât", 2), (0, "Étambot", 3)] {
        let p = &mut l.iter_mut().find(|q| q.0 == [x, 0, 0]).unwrap().1;
        p.nom = nom.into();
        p.remplir(massif("pin"), |q| d(q, 1) < 1.5 || q[1] == 15 && pivot == 2 && d(q, 1) < 3.5);
        p.liaisons[pivot] = Liaison::Pivot;
    }
    l.push(([0, -1, 0], safran(), 0));
    l.extend(greement());
    l
}
/// La voile d'un petit derive a un seul mat (celle d'un Laser : sept metres carres sur un mat qui tourne dans son pied) : un
/// triangle de cinq metres de guindant et deux metres cinquante de bordure, enverguee sur le mat et sur une bome.
fn greement() -> Montage {
    let mut l = vec![([MAT, 1, 0], bout_de_mat(), 0)];
    for x in 1..4 {
        for y in 2..7 {
            // La chute monte d'une case en travers pour deux de haut : du bout de la bome a la tete du mat.
            let bord = |q: [usize; 3]| (16 * (x - 1) + q[0]) as f64 + 0.5 - 0.5 * ((16 * (y - 2) + q[1]) as f64 + 0.5);
            let dedans = |q: [usize; 3]| q[2] == 7 && bord(q) > -0.6 && (x < 3 || q[0] < 7);
            if !(0..CASES).any(|i| dedans(place(i))) {
                continue;
            }
            let (bome, haut) = (y == 2, y % 2 == 1);
            let mut p = if x == 3 { bout_de_mat() } else { Plan::nouveau("") };
            p.nom = match (x, bome) {
                (3, true) => "Mât et bôme",
                (3, _) => if y == 6 { "Tête de mât" } else { "Mât à voile" },
                (1, true) => "Bout de bôme",
                (_, true) => "Voile et bôme",
                _ if (0..CASES).filter(|i| dedans(place(*i))).count() == 256 => "Voile",
                _ => if haut { "Chute haute" } else { "Chute basse" },
            }.into();
            if bome {
                p.remplir(massif("pin"), |q| q[1] == 0 && dans(q[2], 7, 9) && (x < 3 || q[0] < 7));
            }
            p.remplir(feuille("coton", 600), |q| dedans(q) && !(bome && q[1] == 0));
            l.push(([x as i32 + MAT - 3, y as i32, 0], p, 0));
        }
    }
    l
}
/// Un metre de mat de sapin, de douze centimetres.
pub fn bout_de_mat() -> Plan {
    let mut p = Plan::nouveau("Mât");
    p.remplir(massif("pin"), |q| d(q, 1) < 1.5);
    p
}
/// Une planche de quille ; la plus basse a deux barres de fonte a son pied.
pub fn planche_de_quille(lest: bool) -> Plan {
    let mut p = Plan::nouveau(if lest { "Quille lestée" } else { "Quille" });
    p.remplir(massif("chene"), |q| q[2] == 7 && (q[1] >= 2 || !lest));
    if lest {
        p.remplir(massif("fonte"), |q| q[1] < 2 && dans(q[2], 6, 9));
    }
    p
}
/// La pelle d'un gouvernail : elle pend sous un pivot, et sa barre tourne avec elle.
pub fn safran() -> Plan {
    let mut p = Plan::nouveau("Safran");
    p.remplir(massif("chene"), |q| d(q, 1) < 1.5 || q[2] == 7 && dans(q[0], 2, 12));
    p
}

/// Une corde de chanvre d'un metre, debout au milieu du bloc.
pub fn corde() -> Plan {
    let mut p = Plan::nouveau("Corde");
    p.remplir(fil("coton", 12_000), |q| d(q, 1) < 1.0);
    p
}
/// Un fond de nacelle : des lattes de pin de six millimetres. Dans les coins une corde y monte, au milieu quatre pieds de fer.
pub fn nacelle(corde: bool, pied: bool) -> Plan {
    let mut p = Plan::nouveau(if corde { "Nacelle à corde" } else if pied { "Nacelle à pieds" } else { "Fond de nacelle" });
    p.remplir(feuille("pin", 6000), |q| q[1] == 0);
    if corde {
        p.remplir(fil("coton", 12_000), |q| d(q, 1) < 1.0 && q[1] > 0);
    }
    if pied {
        p.remplir(fil("fer", 10_000), |q| dans(q[0], 3, 13) && dans(q[2], 3, 13) && !dans(q[0], 4, 12) && !dans(q[2], 4, 12) && q[1] > 0);
    }
    p
}
/// Un brasero : un panier de tole d'acier d'un demi-millimetre, perce au ras du fond, ouvert en haut.
pub fn brasero() -> Plan {
    let mut p = Plan::nouveau("Brasero");
    p.remplir(feuille("acier", 500), |q| q[1] == 0 || [q[0], q[2]].iter().any(|x| *x == 0 || *x == 15));
    // Des trous de douze centimetres : la braise y prend l'air, les morceaux y restent.
    p.vider(|q| dans(q[1], 2, 4) && [q[0], q[2]].iter().any(|x| dans(*x, 3, 5) || dans(*x, 7, 9) || dans(*x, 11, 13)));
    p
}
/// Une montgolfiere de `n` metres de large (impair) : une bouche de trois metres d'ou la toile s'evase a quarante-cinq degres, des
/// flancs droits, un dome qui se referme. On la coud de lais droits et de lais en biais ; c'est l'air chaud qui l'arrondit. Dessous,
/// quatre cordes, une nacelle de neuf metres carres, un brasero en son milieu. Le feu se fait au charbon de bois.
pub fn montgolfiere(n: i32) -> Montage {
    let mut l: Montage = Vec::new();
    let c = n / 2;
    let r = n as f64 / 2.0;
    // De l'axe a chaque pan : droit, et en biais ; le col s'ouvre, le dome se ferme. Un biais compte ses deux cotes ensemble.
    let (droit, biais) = (r, (r * 2f64.sqrt()).round());
    let (col, col_biais, dome, dome_biais) = (1.5, 2.0, 2.5, 4.0);
    let haut = n + 1;
    // Ce qui lui reste avant chaque pan (m), et ce que l'escalier d'une case y compte de trop.
    let pans = |x: f64, y: f64, z: f64| {
        let (x, z, h) = ((x - r).abs(), (z - r).abs(), haut as f64 - y);
        [(droit - x.max(z), 1.0), (h, 1.0), ((biais - x - z) / 2f64.sqrt(), 1.0 / 2f64.sqrt()), ((col + y - x.max(z)) / 2f64.sqrt(), 1.0 / 2f64.sqrt()), ((dome + h - x.max(z)) / 2f64.sqrt(), 1.0 / 2f64.sqrt()),
            ((col_biais + y - x - z) / 3f64.sqrt(), 3f64.sqrt() / 2.0), ((dome_biais + h - x - z) / 3f64.sqrt(), 3f64.sqrt() / 2.0)]
    };
    // (Sous la bouche, on est encore dedans : rien ne la ferme.)
    let dedans = |x: f64, y: f64, z: f64| pans(x, y.max(0.5 * H), z).iter().all(|p| p.0 > 0.0);
    let autour: Vec<[f64; 3]> = (0..27).map(|k| [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1]).filter(|d| (1..3).contains(&d.iter().map(|x: &i32| x.abs()).sum::<i32>())).map(|d| d.map(|x| x as f64 * H)).collect();
    // Les lais deja coupes, et leurs vingt-quatre orientations.
    let vers: Vec<Vec<usize>> = (0..24u8).map(|t| { let r = crate::geometrie::tour(t); (0..CASES).map(|i| { let q = crate::geometrie::tourne(&r, milieu(i)); rang(q.map(|x| (((x + 0.5) * N as f64) as usize).min(N - 1))) }).collect() }).collect();
    let mut lais: Vec<(Vec<u8>, usize, Plan)> = Vec::new();
    for x in 0..n {
        for y in 0..haut {
            for z in 0..n {
                let milieu_ = pans(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
                if milieu_.iter().all(|p| p.0 > 1.0) || milieu_.iter().any(|p| p.0 < -1.0) {
                    continue;
                }
                let mut cases = vec![0u8; CASES];
                for (i, k) in cases.iter_mut().enumerate() {
                    let q = place(i);
                    let p: [f64; 3] = std::array::from_fn(|a| [x, y, z][a] as f64 + (q[a] as f64 + 0.5) * H);
                    if dedans(p[0], p[1], p[2]) && autour.iter().any(|d| !dedans(p[0] + d[0], p[1] + d[1], p[2] + d[2])) {
                        let part = pans(p[0], p[1], p[2]).into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                        *k = (200.0 * part) as u8;
                    }
                }
                let combien = cases.iter().filter(|k| **k > 0).count();
                // (Un coin de quelques cases ne se coupe pas : ses voisins le ferment.)
                if combien < 6 {
                    continue;
                }
                let deja = lais.iter().find_map(|(c, m, p)| if *m == combien { vers.iter().position(|v| (0..CASES).all(|i| c[i] == cases[v[i]])).map(|t| (p.clone(), t as u8)) } else { None });
                let (p, t) = deja.unwrap_or_else(|| {
                    let mut p = Plan::nouveau(&if combien == 256 { "Lai de toile".into() } else { format!("Lai en biais {}", lais.iter().filter(|x| x.1 != 256).count() + 1) });
                    for e in [200u8, 141, 173] {
                        p.remplir(feuille("coton", e as u16), |q| cases[rang(q)] == e);
                    }
                    p.ranger();
                    lais.push((cases.clone(), combien, p.clone()));
                    (p, 0)
                });
                l.push(([x, y + 3, z], p, t));
            }
        }
    }
    for x in -1..=1 {
        for z in -1..=1 {
            let coin = x != 0 && z != 0;
            l.push(([c + x, 0, c + z], nacelle(coin, x == 0 && z == 0), 0));
            if coin {
                l.extend((1..3).map(|y| ([c + x, y, c + z], corde(), 0)));
            }
        }
    }
    l.push(([c, 1, c], brasero(), 0));
    l
}

/// Tout ce qu'il faut pour les engins de ce livre, piece par piece, et sans doubles.
pub fn vehicules() -> Vec<Plan> {
    let mut l: Vec<Plan> = Vec::new();
    let montages = [
        charrette(4, roue_de_bois()), voiture_electrique(12.0).montage(), voiture_a_pedales().montage(), planeur(), voilier(true), fusee(4, 1.6, 1.9), montgolfiere(13),
    ];
    for (_, mut p, _) in montages.into_iter().flatten() {
        if l.iter().any(|q| (&q.corps, &q.cases, &q.liaisons) == (&p.corps, &p.cases, &p.liaisons)) {
            continue;
        }
        // Les morceaux taillees d'une coque ne se ressemblent pas : chacun a son numero.
        if p.nom == "Coque" {
            p.nom = format!("Coque {}", l.iter().filter(|q| q.nom.starts_with("Coque")).count() + 1);
        }
        l.push(p);
    }
    l
}

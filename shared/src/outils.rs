//! Ce qu'un joueur a dessine cube par cube, et qui sert : sa forme et sa matiere disent si c'est une pioche, une hache, une pelle, une houe,
//! une lame ou une lance, et jusqu'ou elle mord. L'objet garde son dessin a lui ; le reste (miner, frapper, s'user) est celui du jeu.
//! On peut le dessiner droit, couche ou de biais, comme une image de seize pixels : on cherche d'abord son grand axe.
use crate::items::{self as it, Id, Stack};
use ::science::matieres::Nature;
use ::science::ouvrage::Ouvrage;
use ::science::plan::{Corps, Forme};

/// Le genre d'une lance, a la suite de ceux des outils (`items::PICK`...).
pub const LANCE: u8 = 9;

/// Ce qu'on tient et manie : son genre, sa matiere (les niveaux de `items::tool_id`), sa longueur (m) et sa masse (kg).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Usage {
    pub genre: u8,
    pub niveau: u8,
    pub long: f64,
    pub kg: f64,
}
impl Usage {
    /// L'outil du jeu qui fait le meme travail.
    pub fn id(&self) -> Id {
        if self.genre == LANCE { it::hoko_id(self.niveau) } else { it::tool_id(self.genre, self.niveau) }
    }
}

/// La durete d'une matiere qui mord (Vickers, ou son egal pour ce qui s'ecaille), et le niveau d'outil qu'elle donne. Le fer fait 80, le
/// cuivre 40, l'acier trempe 900, le quartz 1 200 (Foll, universite de Kiel) ; la pierre est dure mais casse : elle passe apres le fer.
fn mord(c: &Corps) -> Option<(u32, u8)> {
    if matches!(c.forme, Forme::Bobine | Forme::Aimant | Forme::Grave | Forme::Imprime | Forme::Film | Forme::Fil) {
        return None;
    }
    let m = c.m();
    Some(match m.mot {
        "diamant" => (10_000, 3),
        "piece" if c.sorte() == it::DIAMOND => (10_000, 3),
        "acier" if c.sorte() == it::TAMAHAGANE => (900, 4),
        "acier" | "inox" => (600, 2),
        "fer" | "fonte" | "bronze" | "titane" | "tungstene" => (150, 2),
        _ if m.pierre() || matches!(m.mot, "silex" | "quartz") => (100, 1),
        "or" | "argent" => (25, 6),
        _ if m.nature == Nature::Metal => (60, 5),
        "chene" | "pin" | "bambou" | "os" => (4, 0),
        _ => return None,
    })
}

type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norme(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|x| x / l)
}
/// Le plus grand axe d'un nuage de points, hors de celui qu'on lui interdit.
fn axe(c: &[[f64; 3]; 3], hors: Option<V>) -> V {
    let mut v = norme([0.83, 1.0, 0.61]);
    for _ in 0..200 {
        if let Some(h) = hors {
            let d = dot(v, h);
            v = std::array::from_fn(|k| v[k] - d * h[k]);
        }
        let w = [0, 1, 2].map(|k| dot(c[k], v));
        if dot(w, w) < 1e-18 {
            break;
        }
        v = norme(w);
    }
    v
}

/// A quoi sert cet ouvrage, si on peut le tenir : long de vingt centimetres a deux metres et demi, moins de huit kilos, d'un seul tenant.
pub fn usage(o: &Ouvrage) -> Option<Usage> {
    analyser(o).map(|x| x.0)
}
/// Comment il se tient : du manche vers la tete, puis du cote ou il depasse le plus (le tranchant d'une hache).
pub fn tenue(o: &Ouvrage) -> Option<[V; 2]> {
    analyser(o).map(|x| x.1)
}
fn analyser(o: &Ouvrage) -> Option<(Usage, [V; 2])> {
    let kg = crate::ateliers::masse(o);
    let pas = o.pas as f64 * 1e-9;
    let pleins: Vec<usize> = (0..o.cases.len()).filter(|i| o.cases[*i] != 0).collect();
    if !(0.02..=8.0).contains(&kg) || pleins.len() < 8 || !tient(o, pleins[0], pleins.len()) {
        return None;
    }
    let p: Vec<V> = pleins.iter().map(|i| o.p(*i).map(|x| x as f64)).collect();
    let n = p.len() as f64;
    let milieu: V = std::array::from_fn(|k| p.iter().map(|q| q[k]).sum::<f64>() / n);
    let p: Vec<V> = p.into_iter().map(|q| std::array::from_fn(|k| q[k] - milieu[k])).collect();
    let cov: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| p.iter().map(|q| q[i] * q[j]).sum::<f64>() / n));
    let mut grand = axe(&cov, None);
    let mut travers = axe(&cov, Some(grand));
    // Le long de l'outil, et de cote (en cubes).
    let mut q: Vec<(f64, f64)> = p.iter().map(|x| (dot(*x, grand), dot(*x, travers))).collect();
    let bouts = |q: &[(f64, f64)]| q.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x.0), b.max(x.0)));
    let (a, b) = bouts(&q);
    let l = b - a + 1.0;
    if !(0.2..=2.6).contains(&(l * pas)) {
        return None;
    }
    // Ce qui mord : la matiere la plus dure.
    let dur: Vec<Option<(u32, u8)>> = pleins.iter().map(|i| mord(o.corps_de(*i)?)).collect();
    let (_, niveau) = dur.iter().flatten().copied().max()?;
    let durs: Vec<bool> = dur.iter().map(|d| d.is_some_and(|d| d.1 == niveau)).collect();
    let metal = |i: usize| dur[i].is_some_and(|d| d.0 > 10);
    // La tete est faite de ce qui mord, et du metal ou de la pierre qui le porte ; un outil d'une seule matiere se juge a sa forme.
    let mut tete: Vec<bool> = (0..q.len()).map(|i| durs[i] || metal(i)).collect();
    if tete.iter().filter(|t| **t).count() * 20 > q.len() * 19 {
        let large = |q: &[(f64, f64)], t: f64| {
            let l = q.iter().filter(|x| (x.0 - t).abs() <= 1.0).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x.1), b.max(x.1)));
            (l.1 - l.0 + 1.0).max(1.0)
        };
        let bas = |s: f64| { let mut v: Vec<f64> = (2..(l * 0.4) as usize).map(|k| large(&q, if s > 0.0 { a + k as f64 } else { b - k as f64 })).collect(); v.sort_by(f64::total_cmp); v.get(v.len() / 2).copied().unwrap_or(1.0) };
        // Le manche est du cote mince.
        let (p1, p2) = (bas(1.0), bas(-1.0));
        let mince = p1.min(p2);
        let sens = if p1 <= p2 { 1.0 } else { -1.0 };
        let loin = |t: f64| if sens > 0.0 { t - a } else { b - t };
        tete = q.iter().map(|x| loin(x.0) > l * 0.5 && large(&q, x.0) >= 1.9 * mince).collect();
        if !tete.contains(&true) {
            // Rien ne depasse : une lame, un baton.
            tete = q.iter().map(|x| loin(x.0) > l * 0.25).collect();
        }
    }
    // Une tete qui depasse d'un seul cote fait pencher l'ensemble : le vrai axe est celui du manche.
    let manche: Vec<V> = p.iter().zip(&tete).filter(|x| !*x.1).map(|x| *x.0).collect();
    if manche.len() >= 6 {
        let k = manche.len() as f64;
        let c: V = std::array::from_fn(|i| manche.iter().map(|q| q[i]).sum::<f64>() / k);
        let cov: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| manche.iter().map(|q| (q[i] - c[i]) * (q[j] - c[j])).sum::<f64>() / k));
        let g = axe(&cov, None);
        let avant = grand;
        let etendue = manche.iter().map(|x| dot(*x, g)).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        if etendue.1 - etendue.0 >= 0.3 * l && dot(g, grand).abs() > 0.85 {
            grand = if dot(g, grand) < 0.0 { g.map(|x| -x) } else { g };
            // De quel cote la tete depasse : la ou est son milieu, ou, s'il est sur l'axe, la ou elle s'etale.
            let t: Vec<V> = p.iter().zip(&tete).filter(|x| *x.1).map(|x| std::array::from_fn(|k| x.0[k] - c[k])).collect();
            let m: V = std::array::from_fn(|i| t.iter().map(|q| q[i]).sum::<f64>() / t.len().max(1) as f64);
            let h = dot(m, grand);
            let hors: V = std::array::from_fn(|i| m[i] - h * grand[i]);
            let loin = dot(hors, hors).sqrt();
            let cov: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| t.iter().map(|q| q[i] * q[j]).sum::<f64>() / t.len().max(1) as f64));
            let t2 = if loin > 1.0 { hors.map(|x| x / loin) } else { axe(&cov, Some(grand)) };
            let bord = t.iter().map(|q| dot(*q, t2).abs()).fold(0.0, f64::max);
            // Une tete a peu pres d'aplomb laisse l'ensemble ou il est.
            if loin >= 0.4 * bord {
                travers = t2;
                let cale = dot(c, travers);
                q = p.iter().map(|x| (dot(*x, grand), dot(*x, travers) - cale)).collect();
            } else {
                grand = avant;
            }
        }
    }
    let cote: V = [grand[1] * travers[2] - grand[2] * travers[1], grand[2] * travers[0] - grand[0] * travers[2], grand[0] * travers[1] - grand[1] * travers[0]];
    let epais = p.iter().zip(&tete).filter(|x| *x.1).map(|x| dot(*x.0, cote)).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let epais = epais.1 - epais.0 + 1.0;
    let moyenne = q.iter().zip(&tete).filter(|x| *x.1).map(|x| x.0 .0).sum::<f64>();
    let vers = if moyenne < 0.0 { -1.0 } else { 1.0 };
    q.iter_mut().for_each(|x| x.0 *= vers);
    let t: Vec<(f64, f64)> = q.iter().zip(&tete).filter(|x| *x.1).map(|x| *x.0).collect();
    let (h0, h1) = bouts(&t);
    let haut = h1 - h0 + 1.0;
    // Il se tient : une main l'entoure, sur le tiers de sa longueur au moins. Une charrette de poupee n'est pas une pelle.
    let bas = q.iter().map(|x| x.0).fold(f64::MAX, f64::min);
    // Par tranches d'un cube et demi, ce qu'il a de large et d'epais.
    const TRANCHE: f64 = 1.5;
    let mut tranches = vec![[f64::MAX, f64::MIN, f64::MAX, f64::MIN]; (l / TRANCHE) as usize + 2];
    for (x, p) in q.iter().zip(&p) {
        let (t, e) = (&mut tranches[((x.0 - bas) / TRANCHE) as usize], dot(*p, cote));
        *t = [t[0].min(x.1), t[1].max(x.1), t[2].min(e), t[3].max(e)];
    }
    let (mut suite, mut prise) = (0, 0);
    for t in &tranches {
        let large = (t[1] - t[0]).max(t[3] - t[2]) + 1.0;
        suite = if t[1] >= t[0] && large * pas <= 0.11 && large <= 0.27 * l { suite + 1 } else { 0 };
        prise = prise.max(suite);
    }
    if prise as f64 * TRANCHE < 0.3 * l {
        return None;
    }
    // Le manche, sous la tete : il dit ou est le milieu.
    let m: Vec<f64> = q.iter().zip(&tete).filter(|x| !*x.1 && x.0 .0 < h0 + haut * 0.5).map(|x| x.0 .1).collect();
    let axe_ = if m.is_empty() { t.iter().map(|x| x.1).sum::<f64>() / t.len() as f64 } else { m.iter().sum::<f64>() / m.len() as f64 };
    let (g, d) = t.iter().fold((0.0f64, 0.0f64), |(g, d), x| (g.max(axe_ - x.1 + 0.5), d.max(x.1 - axe_ + 0.5)));
    let (large, court, long) = (g + d, g.min(d), g.max(d));
    let genre = if haut >= 0.42 * l && large <= 0.4 * l {
        it::SWORD
    } else if court < 0.4 * long {
        // D'un seul cote : le fer d'une hache est haut et dans le plan du manche ; celui d'une houe est mince, ou en travers.
        if haut >= 0.55 * long && (epais < 3.0 || epais < 0.5 * long) { it::AXE } else { it::HOE }
    } else if large >= 1.25 * haut {
        it::PICK
    } else if large * pas < 0.1 && l * pas > 1.1 {
        LANCE
    } else {
        it::SHOVEL
    };
    Some((Usage { genre, niveau, long: l * pas, kg }, [grand.map(|x| x * vers), travers.map(|x| if d >= g { x } else { -x })]))
}

/// Tout se touche-t-il, au moins par un coin ?
fn tient(o: &Ouvrage, depart: usize, combien: usize) -> bool {
    let mut vus = vec![false; o.cases.len()];
    let mut file = vec![depart];
    vus[depart] = true;
    let mut n = 0;
    while let Some(i) = file.pop() {
        n += 1;
        let p = o.p(i).map(|x| x as i32);
        for k in 0..27 {
            let q = [p[0] + k % 3 - 1, p[1] + k / 3 % 3 - 1, p[2] + k / 9 - 1];
            if let Some(j) = o.dedans(q).filter(|j| o.cases[*j] != 0 && !vus[*j]) {
                vus[j] = true;
                file.push(j);
            }
        }
    }
    n == combien
}

/// Cet outil porte-t-il le dessin d'un joueur ? (Les outils du jeu n'ont pas de parure.)
pub fn dessine(s: &Stack) -> bool {
    s.art != 0 && (it::tool(s.id).is_some() || it::hoko(s.id).is_some())
}
/// L'objet que donne cet ouvrage a qui le finit : l'outil du jeu, avec le dessin du joueur (`cle` : celle de son ouvrage).
pub fn objet(o: &Ouvrage, cle: u64) -> Option<Stack> {
    let u = usage(o)?;
    Some(Stack { art: cle, ..Stack::new(u.id(), 1) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::science::matieres::rang;
    use ::science::plan::Corps;

    fn image(l: &[&str], mm: u32, m: &dyn Fn(char) -> Corps) -> Ouvrage {
        let mut o = Ouvrage::neuf("", mm * 1_000_000, [l[0].len(), l.len(), 1]);
        for (y, l) in l.iter().rev().enumerate() {
            for (x, c) in l.chars().enumerate().filter(|c| c.1 != '.') {
                let i = o.i([x, y, 0]);
                o.cases[i] = o.numero(m(c)).unwrap();
            }
        }
        o
    }
    fn deux(c: char) -> Corps {
        Corps::massif(rang(if c == '#' { "pin" } else { "fer" }).unwrap())
    }

    /// Une image de biais, comme celles des objets de Minecraft : chacune se reconnait, droite ou retournee.
    #[test]
    fn un_dessin_de_biais_se_reconnait() {
        let epee = ["............ooo", "...........oooo", "..........oooo.", ".........oooo..", "........oooo...", ".......oooo....", "......oooo.....", "#....oooo......", "##..oooo.......", ".##ooo.........", "..###..........", "..####.........", ".##.##.........", "##.............", "#.............."];
        let pioche = ["....ooooo......", "...oooooooo....", "........oooo#..", ".........o##...", ".........##oo..", "........##.ooo.", ".......##...oo.", "......##....oo.", ".....##.....oo.", "....##......oo.", "...##.......o..", "..##...........", ".##............", "##.............", "#.............."];
        let pelle = ["...........ooo.", "..........ooooo", ".........oooooo", ".........oooooo", ".........#oooo.", "........##oo...", ".......##......", "......##.......", ".....##........", "....##.........", "...##..........", "..##...........", ".##............", "##.............", "#.............."];
        for (nom, l, g) in [("epee", &epee[..], it::SWORD), ("pioche", &pioche[..], it::PICK), ("pelle", &pelle[..], it::SHOVEL)] {
            for tour in 0..4 {
                let mut l: Vec<String> = l.iter().map(|s| s.to_string()).collect();
                if tour & 1 == 1 {
                    l.reverse();
                }
                if tour & 2 == 2 {
                    l.iter_mut().for_each(|s| *s = s.chars().rev().collect());
                }
                let l: Vec<&str> = l.iter().map(|s| s.as_str()).collect();
                let u = usage(&image(&l, 25, &deux));
                assert!(u.is_some_and(|u| u.genre == g && u.niveau == 2), "{nom} {tour} : {u:?}");
            }
        }
        // Trop lourd pour des bras ; en deux morceaux ; en papier.
        assert_eq!(usage(&image(&epee, 100, &deux)), None);
        assert_eq!(usage(&image(&["oo", "oo", "..", "oo", "oo", "oo", "oo", "oo", "oo", "oo"], 25, &deux)), None);
        assert_eq!(usage(&image(&epee, 25, &|_| Corps::massif(rang("papier").unwrap()))), None);
    }

    /// Les outils du jeu, tels que leurs schemas les batissent : la meme regle les reconnait.
    #[test]
    fn les_outils_du_jeu_se_reconnaissent() {
        let mut faux = Vec::new();
        for t in 0..it::TOOL_TIERS {
            for (g, id) in (0..5).map(|g| (g, it::tool_id(g, t))).chain([(LANCE, it::hoko_id(t))]) {
                let Some(m) = crate::modeles::de(id) else { continue };
                let u = usage(&m.ouvrage());
                if u.is_none_or(|u| u.genre != g || u.niveau != t) {
                    faux.push(format!("{} : {u:?}", it::name(id)));
                }
            }
        }
        assert!(faux.is_empty(), "{}", faux.join("\n"));
    }
}

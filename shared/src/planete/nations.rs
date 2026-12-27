//! Dans quel pays on est : les frontieres de la vraie Terre. Un fichier (`client/carte/pays.bin`, fait par
//! `planete-prep pays`) garde les noms, les frontieres trait par trait, chacune avec le pays a sa gauche et a sa droite,
//! et une grille d'une demi-minute (930 m) qui dit le pays partout ailleurs, jusqu'a vingt-deux kilometres au large.
//!
//! Pres d'une frontiere, le pays est celui du cote ou l'on est du trait le plus proche ; au-dela, celui de la grille.

/// Les cases de la grille : une demi-minute de cote, depuis 90° N et 180° O.
pub const COLONNES: usize = 43_200;
pub const LIGNES: usize = 21_600;
/// Un degre de latitude, en metres.
pub const DEGRE: f64 = 111_195.0;
/// Les traits se comptent en cent-milliemes de degre, un metre.
pub const FIN: f64 = 1e5;
/// En deca, la frontiere elle-meme repond ; au-dela, la grille.
const PRES: f64 = 4_000.0;

/// Une frontiere : ses points (longitude, latitude), et les pays a sa gauche et a sa droite quand on la suit.
#[derive(Clone, Debug)]
pub struct Trait {
    pub gauche: u16,
    pub droite: u16,
    pub points: Vec<[i32; 2]>,
}

/// Garde les points qu'il faut pour ne pas s'ecarter de plus de `d` metres (Douglas et Peucker).
pub fn simplifier(p: &[[i32; 2]], d: f64) -> Vec<[i32; 2]> {
    let mut garde = vec![false; p.len()];
    let mut pile = vec![(0, p.len() - 1)];
    // Un anneau : coupe en deux, sinon il se reduit a un point.
    if p[0] == p[p.len() - 1] && p.len() > 3 {
        let m = (1..p.len() - 1).max_by_key(|&k| (p[k][0] as i64 - p[0][0] as i64).pow(2) + (p[k][1] as i64 - p[0][1] as i64).pow(2)).unwrap();
        pile = vec![(0, m), (m, p.len() - 1)];
    }
    while let Some((a, b)) = pile.pop() {
        (garde[a], garde[b]) = (true, true);
        let kx = DEGRE / FIN * (p[a][1] as f64 / FIN).to_radians().cos();
        let q = |k: usize| [(p[k][0] - p[a][0]) as f64 * kx, (p[k][1] - p[a][1]) as f64 * DEGRE / FIN];
        let e = q(b);
        let l = (e[0] * e[0] + e[1] * e[1]).max(1e-9);
        let loin = (a + 1..b)
            .map(|k| {
                let v = q(k);
                let f = ((v[0] * e[0] + v[1] * e[1]) / l).clamp(0.0, 1.0);
                ((v[0] - e[0] * f).hypot(v[1] - e[1] * f), k)
            })
            .max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((_, k)) = loin.filter(|x| x.0 > d) {
            pile.push((a, k));
            pile.push((k, b));
        }
    }
    p.iter().zip(garde).filter(|x| x.1).map(|x| *x.0).collect()
}

/// Le pays que dit la frontiere la plus proche, et sa distance. `bout` : on est au-dela du bout du trait, sur une cote.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cote {
    pub pays: u16,
    pub autre: u16,
    pub distance: f64,
    pub bout: bool,
}

/// Des frontieres rangees par cases, pour trouver vite la plus proche.
pub struct Reseau {
    pub traits: Vec<Trait>,
    /// Le cote d'une case, en degres ; puis (case, trait, segment), dans l'ordre des cases.
    pas: f64,
    cases: Vec<(u32, u32, u32)>,
}

impl Reseau {
    pub fn ranger(traits: Vec<Trait>, pas: f64) -> Reseau {
        let mut cases = Vec::new();
        for (t, tr) in traits.iter().enumerate() {
            for (s, p) in tr.points.windows(2).enumerate() {
                let (a, b) = (p[0].map(|v| v as f64 / FIN), p[1].map(|v| v as f64 / FIN));
                let n = (((b[0] - a[0]).abs().max((b[1] - a[1]).abs()) / pas * 2.0).ceil() as usize).max(1);
                let mut avant = u32::MAX;
                for k in 0..=n {
                    let f = k as f64 / n as f64;
                    let c = Self::case(pas, (a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f));
                    if c != avant {
                        cases.push((c, t as u32, s as u32));
                        avant = c;
                    }
                }
            }
        }
        cases.sort_unstable();
        cases.dedup();
        Reseau { traits, pas, cases }
    }

    fn large(pas: f64) -> i64 {
        (360.0 / pas).round() as i64
    }

    fn case(pas: f64, (lon, lat): (f64, f64)) -> u32 {
        (((90.0 - lat) / pas) as i64 * Self::large(pas) + (((lon + 180.0) / pas) as i64).rem_euclid(Self::large(pas))) as u32
    }

    /// Le pays que dit la frontiere la plus proche, s'il y en a une a moins de `rayon` metres.
    pub fn cote(&self, lat: f64, lon: f64, rayon: f64) -> Option<Cote> {
        let kx = DEGRE * lat.to_radians().cos().max(1e-3);
        let (n, l) = (Self::large(self.pas), ((90.0 - lat) / self.pas) as i64);
        let c = ((lon + 180.0) / self.pas).floor() as i64;
        // Une case de plus : un trait de biais peut n'etre range que dans la voisine.
        let dl = (rayon / DEGRE / self.pas).ceil() as i64 + 1;
        let dc = ((rayon / kx / self.pas).ceil() as i64 + 1).min(n / 2 - 1);
        // Du point a chaque segment : la distance, ou est le bout le plus proche, et vers ou part le segment.
        let (mut mieux, mut gardes) = (rayon * rayon, Vec::<(f64, f64, bool, u32, u32)>::new());
        for l in (l - dl).max(0)..=(l + dl).min((180.0 / self.pas) as i64) {
            let (de, a) = (c - dc, c + dc);
            let morceaux = if de < 0 { [(de + n, n - 1), (0, a)] } else if a >= n { [(de, n - 1), (0, a - n)] } else { [(de, a), (1, 0)] };
            for (de, a) in morceaux {
                if de > a {
                    continue;
                }
                let (de, a) = ((l * n + de) as u32, (l * n + a) as u32);
                let k = self.cases.partition_point(|x| x.0 < de);
                for &(_, t, s) in self.cases[k..].iter().take_while(|x| x.0 <= a) {
                    let p = &self.traits[t as usize].points;
                    let q = |i: usize| {
                        let mut x = p[i][0] as f64 / FIN - lon;
                        x -= (x / 360.0).round() * 360.0;
                        [x * kx, (p[i][1] as f64 / FIN - lat) * DEGRE]
                    };
                    let (a, b) = (q(s as usize), q(s as usize + 1));
                    let (d, long) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]));
                    if long == 0.0 {
                        continue;
                    }
                    let f = (-(a[0] * d[0] + a[1] * d[1]) / (long * long)).clamp(0.0, 1.0);
                    let v = [a[0] + d[0] * f, a[1] + d[1] * f];
                    let m = v[0] * v[0] + v[1] * v[1];
                    if m <= mieux + 1e-3 {
                        let bout = f == 0.0 || f == 1.0;
                        // De ce bout, l'angle entre le segment et nous : 1 quand on est dans son prolongement vers lui.
                        let r = m.sqrt().max(1e-9);
                        let e = if f == 1.0 { [-d[0], -d[1]] } else { d };
                        let cos = if bout { -(v[0] * e[0] + v[1] * e[1]) / (r * long) } else { 1.0 };
                        mieux = mieux.min(m);
                        gardes.push((m, cos, bout, t, s));
                    }
                }
            }
        }
        // Un point commun a plusieurs segments : celui dont on est le plus pres en angle nous a de son cote.
        gardes.retain(|g| g.0 <= mieux + 1e-3);
        gardes.sort_unstable_by_key(|g| (g.3, g.4));
        gardes.dedup_by_key(|g| (g.3, g.4));
        let g = gardes.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        let tr = &self.traits[g.3 as usize];
        let (a, b) = (tr.points[g.4 as usize], tr.points[g.4 as usize + 1]);
        let q = |p: [i32; 2]| [(p[0] as f64 / FIN - lon) * kx, (p[1] as f64 / FIN - lat) * DEGRE];
        let (a, b) = (q(a), q(b));
        // A gauche quand on va de a a b : le produit de b - a par nous - a est positif.
        let gauche = (b[0] - a[0]) * -a[1] - (b[1] - a[1]) * -a[0] > 0.0;
        let (pays, autre) = if gauche { (tr.gauche, tr.droite) } else { (tr.droite, tr.gauche) };
        Some(Cote { pays, autre, distance: mieux.sqrt(), bout: g.2 && gardes.len() == 1 })
    }
}

/// Les pays, leurs frontieres et la grille.
pub struct Nations {
    /// Le premier nom est vide : aucun pays.
    pub noms: Vec<String>,
    pub reseau: Reseau,
    /// Ou commence chaque ligne de la grille dans `cases` : (premiere colonne, pays) a chaque changement.
    lignes: Vec<u32>,
    cases: Vec<(u16, u16)>,
}

impl Nations {
    /// Le pays de ce lieu ; None en haute mer.
    pub fn pays(&self, lat: f64, lon: f64) -> Option<&str> {
        let k = self.numero(lat, lon);
        self.noms.get(k as usize).map(|n| n.as_str()).filter(|n| !n.is_empty())
    }

    pub fn numero(&self, lat: f64, lon: f64) -> u16 {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        let case = self.case(lat, lon);
        match self.reseau.cote(lat, lon, PRES) {
            // Passe le bout d'une frontiere, sur la cote, la grille sait mieux.
            Some(c) if !c.bout || case == 0 => c.pays,
            _ => case,
        }
    }

    fn case(&self, lat: f64, lon: f64) -> u16 {
        let l = (((90.0 - lat) * 120.0) as usize).min(LIGNES - 1);
        let c = (((lon + 180.0) * 120.0) as usize).min(COLONNES - 1) as u16;
        let ligne = &self.cases[self.lignes[l] as usize..self.lignes[l + 1] as usize];
        ligne[ligne.partition_point(|x| x.0 <= c) - 1].1
    }

    /// `lignes` : pour chaque ligne de la grille, ses changements ; le premier est a la colonne 0.
    pub fn ecrire(noms: &[String], traits: &[Trait], lignes: &[Vec<(u16, u16)>]) -> Vec<u8> {
        let mut o = Vec::new();
        nombre(&mut o, noms.len() as u64);
        for n in noms {
            nombre(&mut o, n.len() as u64);
            o.extend(n.as_bytes());
        }
        nombre(&mut o, traits.len() as u64);
        for t in traits {
            nombre(&mut o, t.gauche as u64);
            nombre(&mut o, t.droite as u64);
            nombre(&mut o, t.points.len() as u64);
            let mut avant = [0i32; 2];
            for p in &t.points {
                for k in 0..2 {
                    let d = (p[k] - avant[k]) as i64;
                    nombre(&mut o, ((d << 1) ^ (d >> 63)) as u64);
                }
                avant = *p;
            }
        }
        for l in lignes {
            nombre(&mut o, l.len() as u64);
            let mut avant = 0;
            for &(c, p) in l {
                nombre(&mut o, (c - avant) as u64);
                nombre(&mut o, p as u64);
                avant = c;
            }
        }
        o
    }

    pub fn lire(o: &[u8]) -> Option<Nations> {
        let mut r = o;
        let noms = (0..lu(&mut r)?)
            .map(|_| {
                let n = lu(&mut r)? as usize;
                let (a, b) = r.split_at_checked(n)?;
                r = b;
                String::from_utf8(a.to_vec()).ok()
            })
            .collect::<Option<Vec<_>>>()?;
        let mut traits = Vec::new();
        for _ in 0..lu(&mut r)? {
            let (gauche, droite, n) = (lu(&mut r)? as u16, lu(&mut r)? as u16, lu(&mut r)?);
            let (mut points, mut p) = (Vec::new(), [0i32; 2]);
            for _ in 0..n {
                for v in &mut p {
                    let d = lu(&mut r)?;
                    *v += ((d >> 1) as i64 ^ -((d & 1) as i64)) as i32;
                }
                points.push(p);
            }
            traits.push(Trait { gauche, droite, points });
        }
        let (mut lignes, mut cases) = (vec![0], Vec::new());
        for _ in 0..LIGNES {
            let mut c = 0;
            for k in 0..lu(&mut r)? {
                c += lu(&mut r)? as u16;
                if k == 0 && c != 0 {
                    return None;
                }
                cases.push((c, lu(&mut r)? as u16));
            }
            lignes.push(cases.len() as u32);
        }
        Some(Nations { noms, reseau: Reseau::ranger(traits, 0.05), lignes, cases })
    }
}

/// Un nombre ecrit sept bits a la fois.
fn nombre(o: &mut Vec<u8>, mut v: u64) {
    while v >= 128 {
        o.push(v as u8 | 128);
        v >>= 7;
    }
    o.push(v as u8);
}

fn lu(r: &mut &[u8]) -> Option<u64> {
    let (mut v, mut d) = (0, 0);
    loop {
        let (&b, reste) = r.split_first()?;
        *r = reste;
        v |= ((b & 127) as u64).checked_shl(d)?;
        d += 7;
        if b < 128 {
            return Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(gauche: u16, droite: u16, p: &[[i32; 2]]) -> Trait {
        Trait { gauche, droite, points: p.iter().map(|p| [p[0] * 100, p[1] * 100]).collect() }
    }

    /// Trois pays qui se touchent en un point, une enclave, et un trait qui finit sur la cote.
    #[test]
    fn de_quel_cote_on_est() {
        // Un trait part de (0, 0) vers l'ouest, un vers le nord, un vers le sud-est ; 1 au nord-ouest, 2 a l'est, 3 au sud.
        let r = Reseau::ranger(vec![t(3, 1, &[[0, 0], [-90, 0]]), t(1, 2, &[[0, 0], [5, 50], [0, 90]]), t(2, 3, &[[0, 0], [60, -60]]), t(4, 1, &[[-40, 20], [-20, 20], [-20, 40], [-40, 40], [-40, 20]])], 0.05);
        let cote = |x: f64, y: f64| r.cote(y / 1000.0, x / 1000.0, 20_000.0).unwrap();
        for (x, y, p) in [(-3.0, 3.0, 1), (1.0, -8.0, 3), (-3.0, -0.1, 3), (8.0, 1.0, 2), (8.0, -7.0, 2), (7.0, -8.0, 3), (-30.0, 30.0, 4), (-19.0, 19.0, 1), (-41.0, 41.0, 1), (4.0, 50.0, 1), (6.0, 50.0, 2)] {
            let c = cote(x, y);
            assert!(c.pays == p && !c.bout, "{x} {y} {c:?}");
        }
        assert!(cote(-95.0, 1.0).bout && cote(62.0, -62.0).bout && !cote(-89.0, 1.0).bout);
        assert!(r.cote(0.5, 0.5, 20_000.0).is_none());
    }

    #[test]
    fn le_fichier_se_relit() {
        let noms = ["", "Ici", "Là-bas"].map(String::from);
        let traits = [t(1, 2, &[[0, -90], [0, 90]])];
        let mut lignes = vec![vec![(0u16, 0u16)]; LIGNES];
        // De 1° O a 1° E, dix minutes de part et d'autre de l'equateur.
        for l in &mut lignes[LIGNES / 2 - 20..LIGNES / 2 + 20] {
            *l = vec![(0, 0), (21_480, 1), (21_600, 2), (21_720, 0)];
        }
        let n = Nations::lire(&Nations::ecrire(&noms, &traits, &lignes)).unwrap();
        for (lat, lon, p) in [(0.0, -0.001, Some("Ici")), (0.0, 0.001, Some("Là-bas")), (0.1, 0.9, Some("Là-bas")), (0.1, -0.9, Some("Ici")), (0.0, 1.1, None), (3.0, 0.0, None), (90.0, 180.0, None), (-90.0, -180.0, None), (0.0, 361.0 - 0.1, Some("Là-bas"))] {
            assert_eq!(n.pays(lat, lon), p, "{lat} {lon}");
        }
        assert!(Nations::lire(&[7, 1]).is_none());
    }
}

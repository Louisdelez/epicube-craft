//! La version condensee d'un circuit. Les petites decisions — quelle instruction, quel temps, quel registre — ne dependent que de
//! quelques bits : tout un nuage de portes devient une table qu'on lit d'un coup. Une memoire ne se lit que si elle a la parole. Le
//! resultat est le meme fil pour fil ; seuls les temps et les courants ne s'y voient plus, et c'est la version detaillee qui les donne.
use super::*;

/// Une table ne regarde pas plus de bits, et n'en rend pas plus.
const VUE: usize = 10;
const RENDU: u8 = 8;

type Vus = Vec<(Net, u8)>;

/// Range des bits en trois bouts de fil au plus.
fn en_bouts(vus: &Vus) -> Option<Vec<Bout>> {
    let mut l: Vec<Bout> = Vec::new();
    for (n, b) in vus {
        match l.last_mut() {
            Some(x) if x.n == *n && x.d + x.l == *b => x.l += 1,
            _ => l.push(Bout::neuf(*n, *b, 1)),
        }
    }
    while l.len() > 3 {
        // Deux bouts proches d'un meme fil n'en font qu'un, avec les bits qui les separent.
        let (k, _) = l.windows(2).enumerate().filter(|(_, w)| w[0].n == w[1].n).map(|(k, w)| (k, w[1].d - w[0].d - w[0].l)).min_by_key(|x| x.1)?;
        l[k].l = l[k + 1].d + l[k + 1].l - l[k].d;
        l.remove(k + 1);
    }
    let l: Vec<Bout> = l.into_iter().map(|b| Bout::neuf(b.n, b.d, b.l)).collect();
    (l.iter().map(|b| b.l as usize).sum::<usize>() <= VUE).then_some(l)
}

pub(super) struct Condense {
    pub pas: Vec<Pas>,
    pub sources: Vec<Source>,
    pub tables: Vec<Vec<Bout>>,
    pub choix: Vec<Vec<u8>>,
}

/// `l` : les pas, deja dans l'ordre. `racines` : les fils que lisent les registres, les memoires, les horloges.
pub(super) fn condenser(l: &[Pas], tables: &[Vec<Bout>], sources: &[Source], v: &[u64], fixes: &[bool], racines: &[Net]) -> Condense {
    let fait: HashMap<Net, usize> = l.iter().enumerate().filter(|x| x.1.s != RIEN && x.1.s != 0).map(|(k, p)| (p.s, k)).collect();
    // Les bits dont depend chaque pas, s'ils sont assez peu.
    let mut vus: Vec<Option<Vus>> = Vec::with_capacity(l.len());
    for (k, p) in l.iter().enumerate() {
        let simple = !matches!(p.q, Quoi::Lit | Quoi::Bus | Quoi::Sonde) && p.ls <= RENDU && p.s != 0;
        let mut u: Option<Vus> = simple.then(Vec::new);
        for b in lus(p, tables, sources) {
            let Some(x) = &mut u else { break };
            if fixes[b.n as usize] {
                continue;
            }
            match fait.get(&b.n).filter(|j| **j < k).and_then(|j| vus[*j].as_ref()) {
                Some(y) => x.extend(y),
                None => x.extend((b.d..b.d + b.l).map(|d| (b.n, d))),
            }
            x.sort_unstable();
            x.dedup();
            if x.len() > VUE || en_bouts(x).is_none() {
                u = None;
            }
        }
        vus.push(u.filter(|x| !x.is_empty()));
    }
    // Rien au-dessus d'un fil : le fil lui-meme.
    let mut meme: HashMap<Net, Bout> = HashMap::new();
    for p in l.iter().filter(|p| p.q == Quoi::Colle && fixes[p.a.n as usize] && p.a.lit(v) == 0) {
        let b = meme.get(&p.b.n).copied().map_or(p.b, |x| Bout::neuf(x.n, x.d + p.b.d, p.b.l.min(x.l.saturating_sub(p.b.d)).max(1)));
        meme.insert(p.s, b);
    }
    let par = |b: Bout, q: Quoi| match meme.get(&b.n) {
        Some(x) if b.d < x.l && !matches!(q, Quoi::PetitS | Quoi::Tous) => Bout::neuf(x.n, x.d + b.d, b.l.min(x.l - b.d)),
        _ => b,
    };
    // Ce qu'il faut vraiment calculer : ce que lisent les racines, puis ce que lisent ceux qui le calculent.
    let mut c = Condense { pas: Vec::new(), sources: Vec::new(), tables: tables.to_vec(), choix: Vec::new() };
    let mut veut: Vec<bool> = vec![false; l.len()];
    let mut neufs: Vec<Option<Pas>> = vec![None; l.len()];
    let mut file: Vec<Net> = racines.to_vec();
    let sondes: Vec<usize> = (0..l.len()).filter(|k| l[*k].q == Quoi::Sonde).collect();
    let qui_lit: HashMap<Net, usize> = l.iter().flat_map(|p| lus(p, tables, sources)).chain(racines.iter().map(|n| Bout::neuf(*n, 0, 1))).fold(HashMap::new(), |mut m, b| {
        *m.entry(b.n).or_default() += 1;
        m
    });
    let mut a_faire: Vec<usize> = sondes;
    loop {
        while let Some(n) = file.pop() {
            if let Some(k) = fait.get(&n) {
                a_faire.push(*k);
            }
        }
        let Some(k) = a_faire.pop() else { break };
        if std::mem::replace(&mut veut[k], true) {
            continue;
        }
        let p = l[k];
        let nuage = vus[k].as_ref().filter(|_| lus(&p, tables, sources).iter().any(|b| fait.get(&b.n).is_some_and(|j| *j < k && vus[*j].is_some())));
        let neuf = if let Some(u) = nuage {
            let b = en_bouts(u).unwrap();
            let total: u8 = b.iter().map(|b| b.l).sum();
            let g = |i: usize| b.get(i).copied().unwrap_or(NUL);
            let (d1, d2) = (g(0).l, g(0).l + g(1).l);
            let t = (0..1u64 << total).map(|x| {
                let mut memo = HashMap::new();
                let mut deca = 0;
                for b in &b {
                    memo.insert((b.n, true), 0u64);
                    let _ = b;
                }
                for y in &b {
                    *memo.get_mut(&(y.n, true)).unwrap() |= (x >> deca & masque_de(y.l)) << y.d;
                    deca += y.l;
                }
                rejouer(k, l, tables, v, fixes, &fait, &vus, &mut memo) as u8
            }).collect();
            c.choix.push(t);
            Pas { a: g(0), b: g(1), c: g(2), q: Quoi::Table, k: c.choix.len() as u32 - 1, fortes: d1 as u16, toutes: d2 as u16, ..p }
        } else {
            match p.q {
                Quoi::Bus | Quoi::Sonde => {
                    let k0 = c.sources.len() as u32;
                    for s in &sources[p.k as usize..][..p.toutes as usize] {
                        let mut s = Source { val: par(s.val, p.q), si: par(s.si, p.q), ..*s };
                        if let Some(j) = fait.get(&s.val.n).filter(|j| l[**j].q == Quoi::Lit && qui_lit[&s.val.n] == 1 && s.val.d == 0) {
                            // Une memoire que personne d'autre n'ecoute : on ne la lit que si elle parle.
                            s = Source { val: par(l[*j].a, Quoi::Lit), case: l[*j].k + 1, ..s };
                        }
                        c.sources.push(s);
                    }
                    Pas { k: k0, ..p }
                }
                Quoi::Selon => {
                    let t = tables[p.k as usize].iter().map(|b| if b.n == RIEN { *b } else { par(*b, p.q) }).collect();
                    c.tables.push(t);
                    Pas { a: par(p.a, p.q), b: par(p.b, p.q), k: c.tables.len() as u32 - 1, ..p }
                }
                q => Pas { a: par(p.a, q), b: par(p.b, q), c: par(p.c, q), ..p },
            }
        };
        file.extend(lus(&neuf, &c.tables, &c.sources).iter().map(|b| b.n));
        neufs[k] = Some(neuf);
    }
    c.pas = neufs.into_iter().flatten().collect();
    c
}

/// Ce que vaut un pas quand les bits qu'il regarde valent ceux-la.
#[allow(clippy::too_many_arguments)]
fn rejouer(k: usize, l: &[Pas], tables: &[Vec<Bout>], v: &[u64], fixes: &[bool], fait: &HashMap<Net, usize>, vus: &[Option<Vus>], memo: &mut HashMap<(Net, bool), u64>) -> u64 {
    let p = &l[k];
    if let Some(x) = memo.get(&(p.s, false)) {
        return *x;
    }
    let mut lire = |b: Bout| {
        let x = if fixes[b.n as usize] || b.n <= 1 {
            v[b.n as usize]
        } else {
            match fait.get(&b.n).filter(|j| **j < k && vus[**j].is_some()) {
                Some(j) => rejouer(*j, l, tables, v, fixes, fait, vus, memo),
                None => memo.get(&(b.n, true)).copied().unwrap_or(0),
            }
        };
        x >> b.d & masque_de(b.l)
    };
    let x = match p.q {
        Quoi::Selon => {
            let b = tables[p.k as usize][lire(p.a) as usize];
            if b.n == RIEN { lire(p.b) } else { lire(b) }
        }
        q => {
            let (a, b, c) = (lire(p.a), lire(p.b), lire(p.c));
            faire(q, a, b, c, p.k, p.a.l, p.ls)
        }
    };
    memo.insert((p.s, false), x);
    x
}

//! Ce que l'on fait d'une chose deja faite, a l'atelier : la reparer, la teindre, la parer, la copier, forger un lot de metal en lingots.
//! Elle garde ce qui est a elle : son contenu, ses motifs, son nom, son usure. Tout ce qui se construit vient de son schema (`modeles`).
use crate::items::{self as it, Id, Slot, Stack};
use crate::{ayashi, blocks as bl, dyes, hanabi, haniwa, jubako, kinchaku, nobori, somekawa, soshi};

/// Une finition que permet ce que l'on a : les cases du sac qu'elle prend (et combien de chacune), ce qu'elle rend.
#[derive(Clone, Debug, PartialEq)]
pub struct Finition {
    pub geste: &'static str,
    pub prend: Vec<(u8, u8)>,
    pub rend: Vec<Stack>,
}

fn un(s: &Stack) -> Stack {
    Stack { n: 1, ..*s }
}
/// Deux outils uses n'en font plus qu'un : leurs forces s'ajoutent, et un vingtieme de plus.
fn reparer(a: &Stack, b: &Stack) -> Option<Stack> {
    let max = it::max_dur(a.id);
    (a.id == b.id && max > 0 && a.n == 1 && b.n == 1 && (a.dur < max || b.dur < max)).then(|| {
        let dur = (a.dur as u32 + b.dur as u32 + max as u32 / 20).min(max as u32) as u16;
        Stack { dur, art: a.art, name: a.name, ..Stack::new(a.id, 1) }
    })
}
/// Une chose et sa teinture : le cuir melange, le jūbako et la bourse prennent la couleur, et gardent ce qu'ils tiennent.
fn teindre(s: &Stack, t: &Stack) -> Option<Stack> {
    let c = dyes::dye_color(t.id)?;
    if jubako::is_item(s.id) {
        let id = jubako::block(Some(c)) as Id;
        return (id != s.id).then(|| Stack { id, ..un(s) });
    }
    if kinchaku::is(s.id) {
        let id = kinchaku::of_color(c);
        return (id != s.id).then(|| Stack { id, ..un(s) });
    }
    somekawa::craft(&[Some(un(s)), Some(un(t))]).filter(|x| x.art != s.art)
}

/// Tout ce que l'on peut finir avec ce sac.
pub fn possibles(sac: &[Slot]) -> Vec<Finition> {
    let l: Vec<(u8, Stack)> = sac.iter().enumerate().filter_map(|(i, s)| Some((i as u8, (*s)?))).collect();
    // De deux piles de la meme chose, la premiere suffit.
    let premieres: Vec<(u8, Stack)> = l.iter().enumerate().filter(|(k, x)| !l[..*k].iter().any(|y| Stack { n: 1, ..y.1 } == un(&x.1))).map(|x| *x.1).collect();
    let mut f = Vec::new();
    let mut met = |geste: &'static str, prend: Vec<(u8, u8)>, rend: Vec<Stack>| f.push(Finition { geste, prend, rend });
    let a = |id: Id| premieres.iter().find(|x| x.1.id == id).copied();
    let teintures: Vec<(u8, Stack)> = premieres.iter().filter(|x| dyes::dye_color(x.1.id).is_some()).copied().collect();

    for (i, s) in &premieres {
        if let Some((neuf, reste)) = crate::lots::forger(s) {
            met("Forger", vec![(*i, 1)], std::iter::once(neuf).chain(reste).collect());
        }
    }
    for (k, (i, s)) in l.iter().enumerate() {
        if let Some((j, r)) = l[k + 1..].iter().find_map(|(j, t)| Some((*j, reparer(s, t)?))) {
            met("Réparer", vec![(*i, 1), (j, 1)], vec![r]);
        }
    }
    for (i, s) in &premieres {
        for (j, t) in &teintures {
            if let Some(r) = teindre(s, t) {
                met("Teindre", vec![(*i, 1), (*j, 1)], vec![r]);
            }
        }
        for (j, t) in premieres.iter().filter(|x| x.0 != *i) {
            if let Some((copie, 0)) = nobori::duplicate(&[Some(un(s)), Some(un(t))]) {
                met("Copier", vec![(*j, 1)], vec![copie]);
            }
            if s.id == it::SHIELD {
                if let Some(r) = nobori::decorate(&[Some(un(s)), Some(un(t))]) {
                    met("Parer", vec![(*i, 1), (*j, 1)], vec![r]);
                }
            }
            if s.id == it::WRITTEN_BOOK {
                if let Some((copie, _)) = soshi::copy(&[Some(un(s)), Some(un(t))]) {
                    met("Copier", vec![(*j, 1)], vec![copie]);
                }
            }
        }
    }
    // La jarre : quatre tessons dans l'ordre du sac, completes de tuiles.
    let tessons: Vec<(u8, Stack)> = l.iter().filter(|x| crate::hakkutsu::motif(x.1.id).is_some()).flat_map(|x| vec![*x; x.1.n.min(4) as usize]).chain(l.iter().filter(|x| x.1.id == it::KAWARA_HEN).flat_map(|x| vec![*x; x.1.n.min(4) as usize])).take(4).collect();
    if let ([a, b, c, d], true) = (&tessons[..], tessons.first().is_some_and(|x| x.1.id != it::KAWARA_HEN)) {
        let g = [None, Some(a.1), None, Some(b.1), None, Some(c.1), None, Some(d.1), None];
        if let Some(r) = haniwa::craft(&g) {
            let mut prend: Vec<(u8, u8)> = Vec::new();
            for x in &tessons {
                match prend.iter_mut().find(|p| p.0 == x.0) {
                    Some(p) => p.1 += 1,
                    None => prend.push((x.0, 1)),
                }
            }
            met("Orner", prend, vec![r]);
        }
    }
    // Les ya enduites : huit fleches et une fiole de brume.
    if let Some(x) = l.iter().find(|x| x.1.id == it::ARROW && x.1.n >= 8) {
        for (j, p) in premieres.iter().filter(|x| x.1.id == it::LINGERING_POTION) {
            met("Enduire", vec![(x.0, 8), (*j, 1)], vec![Stack { dur: p.dur, ..Stack::new(it::TIPPED_ARROW, 8) }]);
        }
    }
    // L'ayashii-jiru : un bol, deux champignons, une fleur qui en fait l'effet.
    let kinoko: Vec<(u8, Stack)> = premieres.iter().filter(|x| [bl::SHIITAKE as Id, bl::BENITENGU as Id, bl::SARU as Id].contains(&x.1.id)).copied().collect();
    if let (Some(bol), [k1, k2, ..]) = (a(it::BOWL), &kinoko[..]) {
        for (j, art) in premieres.iter().filter(|x| bl::is_block_item(x.1.id)).filter_map(|x| Some((x.0, ayashi::art_of(x.1.id as bl::B)?))) {
            met("Cuisiner", vec![(bol.0, 1), (k1.0, 1), (k2.0, 1), (j, 1)], vec![Stack { art, ..Stack::new(it::AYASHI_JIRU, 1) }]);
        }
    }
    // Les hanabi : l'etoile, son fondu, la fusee.
    let mut feu = |prend: Vec<(u8, u8)>| {
        let g: Vec<Slot> = prend.iter().flat_map(|(i, n)| vec![sac[*i as usize].map(|s| un(&s)); *n as usize]).collect();
        if let Some(r) = hanabi::craft(&g) {
            met("Charger", prend, vec![r]);
        }
    };
    let etoiles: Vec<u8> = premieres.iter().filter(|x| x.1.id == it::HANABI_BOSHI).map(|x| x.0).collect();
    if let Some((p, poudre)) = a(it::SPORE) {
        let plus: Vec<u8> = premieres.iter().filter(|x| hanabi::shape_of(x.1.id).is_some() || matches!(x.1.id, it::DIAMOND | it::EMBER_CRYSTAL)).map(|x| x.0).collect();
        for (t, _) in &teintures {
            feu(vec![(p, 1), (*t, 1)]);
            plus.iter().filter(|k| **k != *t).for_each(|k| feu(vec![(p, 1), (*t, 1), (*k, 1)]));
        }
        if let Some((w, _)) = a(it::WASHI) {
            for n in 1..=poudre.n.min(3) {
                feu(vec![(w, 1), (p, n)]);
                etoiles.iter().for_each(|e| feu(vec![(w, 1), (p, n), (*e, 1)]));
            }
        }
    }
    for e in &etoiles {
        teintures.iter().for_each(|t| feu(vec![(*e, 1), (t.0, 1)]));
    }
    f
}

/// Fait cette finition : le sac y perd ce qu'elle prend, et l'on recoit ce qu'elle rend. Faux si le sac n'est plus ce qu'il etait.
pub fn faire(sac: &mut [Slot], prend: &[(u8, u8)], sort: Id) -> Option<Vec<Stack>> {
    let f = possibles(sac).into_iter().find(|f| f.prend == prend && f.rend[0].id == sort)?;
    for (i, n) in &f.prend {
        let s = sac[*i as usize]?;
        sac[*i as usize] = (s.n > *n).then(|| Stack { n: s.n - n, ..s });
    }
    Some(f.rend)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chacune garde ce qui est a l'objet, et ne prend que ce qu'elle dit.
    #[test]
    fn les_finitions() {
        let trouve = |sac: &[Slot], g: &str| possibles(sac).into_iter().find(|f| f.geste == g).unwrap_or_else(|| panic!("{g} : {:?}", possibles(sac)));
        // Deux pioches usees.
        let p = it::tool_id(it::PICK, 2);
        let max = it::max_dur(p);
        let mut sac = vec![Some(Stack { dur: 10, ..Stack::new(p, 1) }), None, Some(Stack { dur: 20, ..Stack::new(p, 1) })];
        let f = trouve(&sac, "Réparer");
        assert_eq!(faire(&mut sac, &f.prend, p).unwrap()[0].dur, 30 + max / 20);
        assert!(sac.iter().all(|s| s.is_none()));
        assert_eq!(faire(&mut sac, &f.prend, p), None);
        // Un jūbako plein se teint sans se vider ; la teinture s'use d'une.
        let rouge = dyes::dye(dyes::RED);
        let mut sac = vec![Some(Stack { art: 77, ..Stack::new(jubako::START as Id, 1) }), Some(Stack::new(rouge, 3))];
        let f = trouve(&sac, "Teindre");
        assert_eq!(f.rend, vec![Stack { art: 77, ..Stack::new(jubako::block(Some(dyes::RED)) as Id, 1) }]);
        faire(&mut sac, &f.prend, f.rend[0].id).unwrap();
        assert_eq!((sac[0], sac[1].map(|s| s.n)), (None, Some(2)));
        // Une fusee a une etoile, faite d'une etoile faite d'une teinture.
        let sac = vec![Some(Stack::new(it::SPORE, 4)), Some(Stack::new(rouge, 1)), Some(Stack::new(it::WASHI, 1))];
        assert_eq!(possibles(&sac).iter().filter(|f| f.geste == "Charger").count(), 4);
        // Des ya enduites, quatre tessons.
        let sac = vec![Some(Stack::new(it::ARROW, 9)), Some(Stack { dur: 5, ..Stack::new(it::LINGERING_POTION, 1) })];
        assert_eq!(trouve(&sac, "Enduire").rend, vec![Stack { dur: 5, ..Stack::new(it::TIPPED_ARROW, 8) }]);
        let sac = vec![Some(Stack::new(crate::hakkutsu::tesson(2), 1)), Some(Stack::new(it::KAWARA_HEN, 3))];
        assert_eq!(haniwa::sides(trouve(&sac, "Orner").rend[0].art)[0], Some(2));
        // Rien a finir, rien a offrir.
        assert!(possibles(&[Some(Stack::new(bl::STONE as Id, 64)), None]).is_empty());
    }
}

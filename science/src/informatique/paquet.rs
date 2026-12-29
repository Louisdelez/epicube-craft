//! Un texte, plus court : ce qui s'est deja ecrit se redit par sa place et sa longueur. De quoi garder un programme avec sa puce.

const LOIN: usize = 1 << 13;
const LONG: usize = 7 + 255;

/// Une marque dit, pour les huit morceaux qui suivent, lequel est une lettre et lequel un renvoi : treize bits de distance, trois de
/// longueur (de trois a neuf), et un octet de plus si c'est davantage.
pub fn serrer(t: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(t.len() / 2 + 8);
    let mut vus: std::collections::HashMap<[u8; 3], Vec<usize>> = Default::default();
    let (mut i, mut marque, mut bit) = (0, 0, 8);
    while i < t.len() {
        if bit == 8 {
            (marque, bit) = (v.len(), 0);
            v.push(0);
        }
        let cle = t.get(i..i + 3).map(|x| [x[0], x[1], x[2]]);
        let (mut long, mut ou) = (0, 0);
        for j in cle.iter().filter_map(|c| vus.get(c)).flat_map(|l| l.iter().rev().take(64)).take_while(|j| i - **j <= LOIN) {
            let n = t[i..].iter().zip(&t[*j..]).take(LONG).take_while(|(a, b)| a == b).count();
            if n > long {
                (long, ou) = (n, i - j);
            }
        }
        let n = if long >= 3 {
            v[marque] |= 1 << bit;
            let court = (long - 3).min(7);
            v.extend((((ou - 1) << 3 | court) as u16).to_le_bytes());
            if court == 7 {
                v.push((long - 10) as u8);
            }
            long
        } else {
            v.push(t[i]);
            1
        };
        for k in i..i + n {
            if let Some(c) = t.get(k..k + 3) {
                vus.entry([c[0], c[1], c[2]]).or_default().push(k);
            }
        }
        i += n;
        bit += 1;
    }
    v
}

/// Le texte de `n` octets que cachent ceux-la ; None s'ils sont abimes, ou s'il en reste.
pub fn deplier(o: &[u8], n: usize) -> Option<Vec<u8>> {
    let mut it = o.iter().copied();
    let mut v = Vec::with_capacity(n);
    while v.len() < n {
        let marque = it.next()?;
        for bit in 0..8 {
            if v.len() == n {
                break;
            }
            if marque >> bit & 1 == 0 {
                v.push(it.next()?);
                continue;
            }
            let x = u16::from_le_bytes([it.next()?, it.next()?]) as usize;
            let (ou, mut long) = ((x >> 3) + 1, (x & 7) + 3);
            if x & 7 == 7 {
                long += it.next()? as usize;
            }
            if ou > v.len() || v.len() + long > n {
                return None;
            }
            for _ in 0..long {
                v.push(v[v.len() - ou]);
            }
        }
    }
    it.next().is_none().then_some(v)
}

#[cfg(test)]
mod tests {
    #[test]
    fn un_texte_se_serre_et_se_deplie() {
        let long = "ab".repeat(700);
        for t in ["", "a", "abcabcabcabcabcabcabcabcabc", crate::informatique::exemples::SYSTEME, crate::informatique::exemples::PROCESSEUR, &long] {
            let s = super::serrer(t.as_bytes());
            println!("{} -> {}", t.len(), s.len());
            assert_eq!(super::deplier(&s, t.len()).as_deref(), Some(t.as_bytes()));
            if !s.is_empty() {
                assert!(super::deplier(&s[..s.len() - 1], t.len()).is_none());
            }
        }
        // N'importe quoi : jamais de panique.
        let mut x = 7u32;
        let sale: Vec<u8> = (0..400).map(|_| { x = x.wrapping_mul(1664525).wrapping_add(1013904223); (x >> 24) as u8 }).collect();
        for k in 0..300 {
            let _ = super::deplier(&sale[k..], 500);
        }
    }
}

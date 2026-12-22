//! Les rivieres de la recette : des troncons, ranges par case de 1 degre (`rivieres/N46/E006.epr`).
//!
//! Un troncon va d'un confluent au suivant, de l'amont vers l'aval. Il est ecrit dans toutes les cases qu'il touche.

use std::io;
use std::path::Path;

const MAGIE: &[u8; 4] = b"EPR1";

#[derive(Clone, Debug, PartialEq)]
pub struct Troncon {
    pub id: u32,
    /// Le troncon d'apres ; 0 : la mer, ou le fond d'un bassin ferme.
    pub aval: u32,
    /// Le debit moyen, en litres par seconde.
    pub debit: u32,
    /// L'ordre de Strahler : 1 pour une source, davantage a chaque confluent d'egaux.
    pub ordre: u8,
    /// La longitude et la latitude de chaque point, en millioniemes de degre.
    pub points: Vec<(i32, i32)>,
}

fn varint(mut v: u64, o: &mut Vec<u8>) {
    while v >= 128 {
        o.push(v as u8 | 128);
        v >>= 7;
    }
    o.push(v as u8);
}
fn signe(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

/// Un lecteur d'entiers a longueur variable, qui rend une erreur au bout du fichier.
struct Lecteur<'a>(&'a [u8]);
impl Lecteur<'_> {
    fn u(&mut self) -> io::Result<u64> {
        let mut v = 0u64;
        for k in 0..10 {
            let (&b, reste) = self.0.split_first().ok_or(io::ErrorKind::UnexpectedEof)?;
            self.0 = reste;
            v |= ((b & 127) as u64) << (7 * k).min(63);
            if b < 128 {
                return Ok(v);
            }
        }
        Err(io::ErrorKind::InvalidData.into())
    }
    fn i(&mut self) -> io::Result<i64> {
        let v = self.u()?;
        Ok((v >> 1) as i64 ^ -((v & 1) as i64))
    }
}

pub fn ecrire(t: &[Troncon]) -> Vec<u8> {
    let mut b = Vec::new();
    let mut avant = 0;
    varint(t.len() as u64, &mut b);
    for r in t {
        varint(signe(r.id as i64 - avant as i64), &mut b);
        avant = r.id;
        varint(if r.aval == 0 { 0 } else { signe(r.aval as i64 - r.id as i64) }, &mut b);
        varint(r.debit as u64, &mut b);
        b.push(r.ordre);
        varint(r.points.len() as u64, &mut b);
        let mut p = (0, 0);
        for &(x, y) in &r.points {
            varint(signe(x as i64 - p.0 as i64), &mut b);
            varint(signe(y as i64 - p.1 as i64), &mut b);
            p = (x, y);
        }
    }
    let mut o = MAGIE.to_vec();
    o.extend((b.len() as u32).to_le_bytes());
    o.extend(zstd::bulk::compress(&b, 19).expect("zstd en memoire"));
    o
}

pub fn lire(c: &Path) -> io::Result<Vec<Troncon>> {
    let o = std::fs::read(c)?;
    if o.len() < 8 || &o[..4] != MAGIE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let b = zstd::bulk::decompress(&o[8..], u32::from_le_bytes(o[4..8].try_into().unwrap()) as usize)?;
    let mut l = Lecteur(&b);
    let n = l.u()?;
    let mut r = Vec::new();
    let mut avant = 0i64;
    for _ in 0..n {
        let id = avant + l.i()?;
        avant = id;
        let ecart = l.i()?;
        let debit = l.u()? as u32;
        let ordre = l.u()? as u8;
        let np = l.u()?;
        let (mut p, mut points) = ((0i64, 0i64), Vec::new());
        for _ in 0..np {
            p = (p.0 + l.i()?, p.1 + l.i()?);
            points.push((p.0 as i32, p.1 as i32));
        }
        r.push(Troncon { id: id as u32, aval: if ecart == 0 { 0 } else { (id + ecart) as u32 }, debit, ordre, points });
    }
    Ok(r)
}

#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn des_troncons_relus_sont_les_memes() {
        let t = vec![
            Troncon { id: 20_400_001, aval: 20_399_990, debit: 1_250_000, ordre: 7, points: vec![(6_143_750, 46_204_166), (6_141_666, 46_202_083)] },
            Troncon { id: 20_399_990, aval: 0, debit: 62, ordre: 1, points: vec![(-179_999_999, -55_000_000)] },
        ];
        let c = std::env::current_exe().unwrap().with_file_name("essai.epr");
        std::fs::write(&c, ecrire(&t)).unwrap();
        assert_eq!(lire(&c).unwrap(), t);
        std::fs::remove_file(&c).unwrap();
    }
}

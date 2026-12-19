//! Ou un joueur a quitte la partie, dans sa sauvegarde : son monde et son mode de jeu sur un octet, comme toujours (le
//! monde dans les quatre bits du bas, le mode + 1 dans ceux du haut, 0 : jamais fixe). A partir du quinzieme monde, le
//! bas vaut 15 et le numero suit sur 32 bits (`#[serde(with = "lieu")]`, pour bincode).
use serde::de::{Error, SeqAccess, Visitor};
use serde::ser::SerializeTuple;
use shared::terre::{Terre, JAPON};

/// L'octet, et le monde au-dessus s'il n'y tient pas.
pub(crate) type Lieu = u64;

const AILLEURS: u64 = 15;

pub(crate) fn de(monde: Terre, mode: u8) -> Lieu {
    let haut = (mode as u64 + 1) << 4;
    if (monde as u64) < AILLEURS { haut | monde as u64 } else { (monde as u64) << 8 | haut | AILLEURS }
}

/// Le monde ; le Japon s'il n'existe plus (le mod qui l'ajoutait est retire).
pub(crate) fn monde(l: Lieu) -> Terre {
    let d = if l & 15 == AILLEURS { (l >> 8) as Terre } else { (l & 15) as Terre };
    if shared::terre::existe(d) { d } else { JAPON }
}

/// Le mode de jeu, s'il a ete fixe.
pub(crate) fn mode(l: Lieu) -> Option<u8> {
    ((l >> 4 & 15) as u8).checked_sub(1).map(|m| m.min(shared::rules::SPECTATOR))
}

pub(crate) fn serialize<S: serde::Serializer>(l: &Lieu, s: S) -> Result<S::Ok, S::Error> {
    if l & 15 != AILLEURS {
        return s.serialize_u8(*l as u8);
    }
    let mut t = s.serialize_tuple(2)?;
    t.serialize_element(&(*l as u8))?;
    t.serialize_element(&((l >> 8) as u32))?;
    t.end()
}

pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Lieu, D::Error> {
    struct V;
    impl<'de> Visitor<'de> for V {
        type Value = Lieu;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("un monde et un mode de jeu")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Lieu, A::Error> {
            let manque = || A::Error::custom("lieu tronque");
            let bas = seq.next_element::<u8>()?.ok_or_else(manque)? as u64;
            if bas & 15 != AILLEURS {
                return Ok(bas);
            }
            Ok((seq.next_element::<u32>()?.ok_or_else(manque)? as u64) << 8 | bas)
        }
    }
    d.deserialize_tuple(2, V)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_octet_d_avant_et_les_mondes_lointains() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct J(#[serde(with = "super")] Lieu, u8);
        // Le meme octet qu'avant pour les trois premiers mondes.
        for (dim, m) in [(0, 0), (1, 1), (2, 3)] {
            let o = bincode::serialize(&J(de(dim, m), 7)).unwrap();
            assert_eq!(o, [dim as u8 | (m + 1) << 4, 7]);
            let j: J = bincode::deserialize(&o).unwrap();
            assert_eq!((monde(j.0), mode(j.0)), (dim, Some(m)));
        }
        assert_eq!((monde(2), mode(2)), (2, None));
        for dim in [14, 15, 16, 255, 1000, u32::MAX] {
            let j = J(de(dim, 1), 7);
            let r: J = bincode::deserialize(&bincode::serialize(&j).unwrap()).unwrap();
            assert_eq!((&r, mode(r.0)), (&j, Some(1)));
            assert_eq!(if r.0 & 15 == 15 { r.0 >> 8 } else { r.0 & 15 }, dim as u64);
        }
    }
}

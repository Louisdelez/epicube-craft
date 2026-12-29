//! L'ishikiri-dai, la tailleuse de pierre (le stonecutter de Minecraft 26.3 : StonecutterBlock, StonecutterMenu et
//! les recettes `stonecutting`) :
//! - un bloc bas (neuf seiziemes) a la scie qui tourne, tourne vers qui le pose ;
//! - une seule case : on y met une pierre, et la tailleuse propose tout ce qu'on en tire d'un coup de scie, sans
//!   perte : un demi-bloc donne deux, la marche et le muret un, et chaque famille qui descend de la pierre (la
//!   pierre polie de la pierre brute, les briques de la pierre polie...) ses formes aussi ;
//! - l'akagane ouvrage s'y taille en blocs coupes (quatre), demi-blocs coupes (huit), marches (quatre), blocs
//!   sculptes et grilles (quatre), a sa patine et a sa cire ;
//! - le choix se garde tant que la pierre posee reste de la meme sorte.
use crate::blocks::{B, STONE, STONE_SLAB, STONE_STAIRS};
use crate::ishi::{self, *};
use crate::items::{Id, Stack};

/// Les familles qu'une famille donne a la scie (en plus de ses propres formes), comme les recettes de Minecraft :
/// la pierre polie et la pierre sculptee de la pierre brute, les briques de la pierre polie, et ainsi de suite.
fn children(fam: usize) -> &'static [usize] {
    match fam {
        ISHIGAKI => &[ISHIGAKI_SCULPTE],
        MIKAGE => &[MIKAGE_POLI],
        SENRYOKU => &[SENRYOKU_POLI],
        ANZAN => &[ANZAN_POLI],
        OYA => &[OYA_POLI, OYA_SCULPTE],
        OYA_POLI => &[OYA_BRIQUES],
        OYA_BRIQUES => &[OYA_BRIQUES_SCULPTEES],
        SAGAN => &[SAGAN_LISSE, SAGAN_SCULPTE, SAGAN_TAILLE],
        AKASAGAN => &[AKASAGAN_LISSE, AKASAGAN_SCULPTE, AKASAGAN_TAILLE],
        URUSHI_BRIQUES => &[URUSHI_SCULPTEES],
        ARDOISE_MURAILLE => &[ARDOISE_POLIE, ARDOISE_SCULPTEE],
        ARDOISE_POLIE => &[ARDOISE_BRIQUES],
        ARDOISE_BRIQUES => &[ARDOISE_CARREAUX],
        IO => &[IO_POLI, IO_SCULPTE],
        IO_POLI => &[IO_BRIQUES],
        SHINSHA => &[SHINSHA_POLI, SHINSHA_SCULPTE],
        SHINSHA_POLI => &[SHINSHA_BRIQUES],
        KURO => &[KURO_SCULPTE],
        SUMI => &[SUMI_POLI, SUMI_SCULPTE, SUMI_BRIQUES],
        SUMI_POLI => &[SUMI_BRIQUES, SUMI_SCULPTE],
        JADE => &[JADE_PILIER],
        GRANITE_GRIS => &[GRANITE_GRIS_TAILLE],
        GRES_ROUGE => &[GRES_ROUGE_TAILLE],
        CALCAIRE => &[CALCAIRE_TAILLE],
        ARDOISE_BLEUE => &[TOIT_ARDOISE],
        CALCAIRE_JAUNE => &[CALCAIRE_JAUNE_TAILLE],
        MOLASSE => &[MOLASSE_TAILLEE],
        GNEISS => &[DALLES_GNEISS],
        MARBRE_BLANC => &[MARBRE_POLI],
        ARDOISE_NOIRE => &[TOIT_ARDOISE_NOIRE],
        SEKIEI => &[SEKIEI_LISSE, SEKIEI_PILIER, SEKIEI_SCULPTE, SEKIEI_BRIQUES],
        _ => &[],
    }
}

/// La famille dont `b` est le bloc plein (les blocs d'avant compris : la muraille, les tuiles kawara).
fn family(b: B) -> Option<usize> {
    (0..FAMS.len()).find(|f| ishi::block(*f) == b && b != 0)
}

/// Les formes d'une famille et de celles qui en descendent, sans le bloc de depart : ce qu'en tire la scie.
fn family_cuts(fam: usize, out: &mut Vec<(Id, u8)>, first: bool) {
    for form in [BLOCK, SLAB, STAIRS, WALL] {
        if first && form == BLOCK {
            continue;
        }
        if let Some(b) = ishi::id(fam, form) {
            let n = if form == SLAB { 2 } else { 1 };
            if !out.iter().any(|(id, _)| *id == b as Id) {
                out.push((b as Id, n));
            }
        }
    }
    for c in children(fam) {
        family_cuts(*c, out, false);
    }
}

/// Ce que la scie tire d'un objet, dans l'ordre ou la tailleuse le propose : (objet, nombre).
pub fn cuts(id: Id) -> Vec<(Id, u8)> {
    let mut out = Vec::new();
    if !crate::blocks::is_block_item(id) {
        return out;
    }
    let b = id as B;
    if b == STONE {
        // La pierre : son demi-bloc et ses marches, puis les pierres d'ishigaki et la pierre lisse, et leurs formes.
        out.push((STONE_SLAB as Id, 2));
        out.push((STONE_STAIRS as Id, 1));
        family_cuts(ISHIGAKI, &mut out, false);
        family_cuts(LISSE, &mut out, false);
    } else if b == crate::blocks::BASALT {
        // Le basalte : le basalte poli, le basalte lisse.
        family_cuts(BASALTE_POLI, &mut out, false);
        family_cuts(BASALTE_LISSE, &mut out, false);
    } else if b == crate::blocks::ZENITH_STONE {
        // La pierre celeste : les briques celestes et leurs formes.
        family_cuts(CELESTE, &mut out, false);
    } else if let Some(fam) = family(b) {
        family_cuts(fam, &mut out, true);
        // Les moellons se dressent en pierre de taille, l'ardoise de muraille en ardoise.
        if b == crate::blocks::COBBLE {
            out.push((STONE as Id, 1));
        } else if fam == ARDOISE_MURAILLE {
            out.push((crate::blocks::SLATE as Id, 1));
        }
    } else if let Some(c) = crate::copper::of(b) {
        use crate::copper::{id as cu, BLOCK as CB, CHISELED, CUT, GRATE, SLAB as CS, STAIRS as CT};
        let k = |form: u8, n: u8| (cu(form, c.age, c.waxed) as Id, n);
        match c.form {
            CB => out.extend([k(CUT, 4), k(CS, 8), k(CT, 4), k(CHISELED, 4), k(GRATE, 4)]),
            CUT => out.extend([k(CS, 2), k(CT, 1), k(CHISELED, 1)]),
            _ => {}
        }
    }
    out
}

/// Ce que donne la tailleuse pour la pierre `input` et la recette choisie.
pub fn result(input: Option<Stack>, pick: Option<u8>) -> Option<Stack> {
    let st = input?;
    let (id, n) = *cuts(st.id).get(pick? as usize)?;
    Some(Stack::new(id, n))
}

/// La tailleuse accepte-t-elle cet objet dans sa case ?
pub fn accepts(id: Id) -> bool {
    !cuts(id).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{BRICK, COBBLE, COBBLE_SLAB, COBBLE_STAIRS, KAWARA_SLAB};
    use crate::items;

    #[test]
    fn the_saw_cuts_stone_into_its_forms_and_offspring() {
        // La pierre : demi-bloc (2), marches, puis l'ishigaki et ses formes, et l'ishigaki sculpte.
        let stone = cuts(STONE as Id);
        assert_eq!(&stone[..2], &[(STONE_SLAB as Id, 2), (STONE_STAIRS as Id, 1)]);
        assert!(stone.contains(&(ishi::block(ISHIGAKI) as Id, 1)) && stone.contains(&(ishi::block(ISHIGAKI_SCULPTE) as Id, 1)));
        assert!(stone.contains(&(ishi::id(ISHIGAKI, SLAB).unwrap() as Id, 2)));
        // Et la pierre lissee, avec ses formes : on ne lisse plus une pierre au four.
        assert!(stone.contains(&(ishi::block(ishi::LISSE) as Id, 1)));
        assert_eq!(stone.len(), 9);
        // La muraille (bloc d'avant) : ses demi-blocs, marches et muret ; les tuiles kawara de meme.
        let cob = cuts(COBBLE as Id);
        assert_eq!(&cob[..2], &[(COBBLE_SLAB as Id, 2), (COBBLE_STAIRS as Id, 1)]);
        assert!(cob.contains(&(STONE as Id, 1)), "le moellon se retaille en pierre");
        assert_eq!(cob.len(), 4);
        assert!(cuts(BRICK as Id).contains(&(KAWARA_SLAB as Id, 2)));
        // L'ardoise de muraille donne tout l'arbre : polie, briques, carreaux (leurs quatre formes), sculptee, et l'ardoise.
        let slate = cuts(ishi::block(ARDOISE_MURAILLE) as Id);
        assert_eq!(slate.len(), 3 + 4 + 4 + 4 + 1 + 1);
        assert!(slate.contains(&(ishi::id(ARDOISE_CARREAUX, WALL).unwrap() as Id, 1)));
        // Les briques d'ardoise ne remontent pas a la pierre polie.
        assert!(!cuts(ishi::block(ARDOISE_BRIQUES) as Id).iter().any(|(id, _)| *id == ishi::block(ARDOISE_POLIE) as Id));
        // L'oya-ishi : 3 + poli 4 + briques 4 + sculpte 1 + briques sculptees 1.
        assert_eq!(cuts(ishi::block(OYA) as Id).len(), 13);
        // Le gres : ses formes, le sculpte, le taille (bloc et demi-bloc), et le lisse avec ses formes.
        assert!(cuts(ishi::block(SAGAN) as Id).contains(&(ishi::block(ishi::SAGAN_LISSE) as Id, 1)));
        assert_eq!(cuts(ishi::block(SAGAN) as Id).len(), 3 + 1 + 2 + 3);
        // Rien pour la calcite, les fendus, les sculptes, ni ce qui n'est pas de la pierre.
        for f in [HOKAI, ISHIGAKI_FENDU, ARDOISE_SCULPTEE] {
            assert!(cuts(ishi::block(f) as Id).is_empty(), "{f}");
        }
        assert!(cuts(items::STICK).is_empty() && !accepts(crate::blocks::PLANKS as Id));
        // L'akagane : un bloc donne quatre blocs coupes, huit demi-blocs ; a sa patine et a sa cire.
        use crate::copper::{id as cu, BLOCK as CB, CUT, SLAB as CS};
        let aged = cuts(cu(CB, 2, true) as Id);
        assert_eq!(&aged[..2], &[(cu(CUT, 2, true) as Id, 4), (cu(CS, 2, true) as Id, 8)]);
        assert_eq!(cuts(cu(CUT, 0, false) as Id).len(), 3);
        // Le choix : la recette numero `pick` de la pierre posee.
        assert_eq!(result(Some(Stack::new(STONE as Id, 5)), Some(0)), Some(Stack::new(STONE_SLAB as Id, 2)));
        assert_eq!(result(Some(Stack::new(STONE as Id, 5)), Some(40)), None);
        assert_eq!(result(None, Some(0)), None);
    }
}

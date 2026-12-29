//! Les meubles de la Suisse (lots M3 et M4 de son plan) : la maison et la campagne, la ville et l'hotel vers 1900, les
//! machines du chocolat (M7), ce qui se mange a plusieurs (M11), les fetes, les jeux et les cables (G8 a G13, M10).
//! Chacun est une liste de petites boites en seiziemes de bloc, face a +z, comme ceux des USA (`usa::meubles`).
use crate::apport::*;
use crate::blocks::{self, B};
use crate::craft::{add, add_any, Recipe, ANY_PLANKS, ANY_WOOD_SLAB};
use crate::dyes;
use crate::ishi;
use crate::items::{self, Id, STICK};
use crate::usa::meubles::Mat::{self, *};
use crate::woods as w;

const AROLE: Mat = Bois(w::AROLE);
const EPICEA: Mat = Bois(w::EPICEA);
const NOYER: Mat = Bois(w::NOYER);
const FER: Mat = Bloc(blocks::IRON_BLOCK);
const FONTE: Mat = Bloc(blocks::COAL_BLOCK);
const LAITON: Mat = Bloc(blocks::GOLD_BLOCK);
const CUIVRE: Mat = Bloc(blocks::COPPER_BLOCK);
const MARBRE: Mat = Pierre(ishi::MARBRE_POLI);
const GNEISS: Mat = Pierre(ishi::GNEISS);
const CATELLE: Mat = Bloc(CATELLES);

/// Quatre pieds carres de cote `e`, hauts de `h`, aux coins d'un rectangle.
fn pieds(v: &mut Vec<([f32; 6], Mat)>, [x0, z0, x1, z1]: [f32; 4], h: f32, e: f32, m: Mat) {
    v.extend([(x0, z0), (x1 - e, z0), (x0, z1 - e), (x1 - e, z1 - e)].map(|(x, z)| ([x, 0.0, z, x + e, h, z + e], m)));
}

/// Les boites d'un meuble suisse ; None si ce n'en est pas un. `etat` : le feu d'une machine, ce qui reste au plat.
pub fn boites(b: B, haut: bool, etat: u8) -> Option<Vec<([f32; 6], Mat)>> {
    let mut v: Vec<([f32; 6], Mat)> = Vec::new();
    let feu = etat & crate::ro::LIT != 0;
    match b {
        // Le poele : un socle de pierre, le corps de catelles, sa porte, une corniche.
        POELE => v.extend([([0.0, 0.0, 0.0, 16.0, 2.0, 16.0], GNEISS), ([1.0, 2.0, 1.0, 15.0, 14.0, 15.0], CATELLE), ([0.0, 14.0, 0.0, 16.0, 16.0, 16.0], CATELLE), ([4.0, 3.0, 15.0, 12.0, 10.0, 15.6], Soi(if feu { 2 } else { 1 })), ([0.5, 11.0, 0.5, 15.5, 12.0, 15.5], Soi(0))]),
        // Le banc de coin : l'assise et le dossier, en arole ; ses coussins rouges.
        BANC_COIN => v.extend([([0.0, 0.0, 1.0, 16.0, 7.0, 12.0], AROLE), ([0.0, 7.0, 1.0, 16.0, 8.0, 13.0], AROLE), ([0.0, 8.0, 0.0, 16.0, 16.0, 2.0], AROLE), ([1.0, 8.0, 3.0, 15.0, 8.8, 12.0], Laine(14))]),
        BERCEAU => {
            v.extend([([1.0, 0.0, 2.0, 15.0, 1.5, 4.0], AROLE), ([1.0, 0.0, 12.0, 15.0, 1.5, 14.0], AROLE), ([3.0, 1.5, 2.0, 13.0, 3.0, 14.0], AROLE)]);
            v.extend([([2.0, 3.0, 1.0, 3.0, 9.0, 15.0], Soi(0)), ([13.0, 3.0, 1.0, 14.0, 9.0, 15.0], Soi(0)), ([3.0, 3.0, 1.0, 13.0, 13.0, 2.0], Soi(0)), ([3.0, 3.0, 14.0, 13.0, 8.0, 15.0], Soi(0))]);
            v.extend([([3.0, 3.0, 2.0, 13.0, 6.0, 14.0], Laine(0)), ([3.0, 6.0, 6.0, 13.0, 7.0, 14.0], Laine(14))]);
        }
        VOLET => v.extend([([0.0, 0.0, 0.0, 16.0, 16.0, 1.0], Soi(0)), ([0.0, 3.0, 1.0, 5.0, 4.0, 1.3], FONTE), ([0.0, 12.0, 1.0, 5.0, 13.0, 1.3], FONTE)]),
        // La jardiniere : le bac contre le mur, les geraniums au-dessus.
        GERANIUMS => v.extend([([0.0, 2.0, 0.0, 16.0, 7.0, 5.0], EPICEA), ([0.0, 6.0, 1.0, 16.0, 13.0, 1.0], Soi(0)), ([0.0, 5.0, 4.0, 16.0, 12.0, 4.0], Soi(0))]),
        // Le bassin : un tronc creuse sur deux cales.
        BASSIN_TRONC => {
            let m = Bois(w::MELEZE);
            v.extend([([2.0, 0.0, 3.0, 4.0, 3.0, 13.0], m), ([12.0, 0.0, 3.0, 14.0, 3.0, 13.0], m), ([0.0, 3.0, 2.0, 16.0, 5.0, 14.0], m), ([0.0, 5.0, 2.0, 16.0, 11.0, 4.0], m), ([0.0, 5.0, 12.0, 16.0, 11.0, 14.0], m)]);
            v.extend([([0.0, 5.0, 4.0, 1.5, 11.0, 12.0], m), ([14.5, 5.0, 4.0, 16.0, 11.0, 12.0], m), ([1.5, 5.0, 4.0, 14.5, 9.5, 12.0], Soi(0))]);
        }
        // Le pilotis du raccard : un pied de meleze, le disque de gneiss qui arrete les souris.
        DISQUE_PIERRE => v.extend([([5.0, 0.0, 5.0, 11.0, 12.0, 11.0], Bois(w::MELEZE)), ([4.0, 0.0, 4.0, 12.0, 2.0, 12.0], GNEISS), ([0.0, 12.0, 0.0, 16.0, 15.0, 16.0], GNEISS), ([4.0, 15.0, 4.0, 12.0, 16.0, 12.0], Bois(w::MELEZE))]),
        VAISSELIER => v.extend([([0.0, 0.0, 1.0, 16.0, 7.0, 13.0], NOYER), ([0.0, 7.0, 0.0, 16.0, 8.0, 14.0], NOYER), ([0.0, 8.0, 1.0, 16.0, 16.0, 2.0], NOYER), ([0.0, 8.0, 2.0, 1.0, 16.0, 7.0], NOYER), ([15.0, 8.0, 2.0, 16.0, 16.0, 7.0], NOYER), ([1.0, 8.0, 2.0, 15.0, 16.0, 2.4], Soi(0)), ([1.0, 11.5, 2.0, 15.0, 12.2, 6.5], NOYER), ([0.0, 15.2, 1.0, 16.0, 16.0, 8.0], NOYER), ([7.0, 1.0, 13.0, 9.0, 6.0, 13.4], LAITON)]),
        BOILLE => v.extend([([4.0, 0.0, 4.0, 12.0, 9.0, 12.0], FER), ([5.0, 9.0, 5.0, 11.0, 11.0, 11.0], FER), ([5.5, 11.0, 5.5, 10.5, 13.0, 10.5], FER), ([4.5, 13.0, 4.5, 11.5, 14.0, 11.5], FER), ([2.5, 6.0, 7.0, 4.0, 10.0, 9.0], FONTE), ([12.0, 6.0, 7.0, 13.5, 10.0, 9.0], FONTE)]),
        // Le lustre : sa tige, deux couronnes de laiton, les pendeloques de cristal.
        LUSTRE => v.extend([([7.5, 11.0, 7.5, 8.5, 16.0, 8.5], LAITON), ([1.0, 9.0, 1.0, 15.0, 10.0, 15.0], LAITON), ([4.0, 12.0, 4.0, 12.0, 13.0, 12.0], LAITON), ([2.0, 10.0, 2.0, 14.0, 12.0, 14.0], Soi(0)), ([3.0, 5.0, 3.0, 13.0, 9.0, 13.0], Soi(0)), ([5.0, 2.0, 5.0, 11.0, 5.0, 11.0], Soi(0)), ([7.0, 0.5, 7.0, 9.0, 2.0, 9.0], LAITON)]),
        BITTE => v.extend([([4.0, 0.0, 4.0, 12.0, 1.5, 12.0], FONTE), ([5.5, 1.5, 5.5, 10.5, 8.0, 10.5], FONTE), ([4.0, 8.0, 4.0, 12.0, 10.0, 12.0], FONTE), ([5.0, 3.0, 5.0, 11.0, 5.0, 11.0], Laine(12))]),
        // La voie de tram : deux rails a gorge au ras des paves, dans le sens ou l'on regarde.
        VOIE_TRAM => v.extend([([2.0, 0.0, 0.0, 3.5, 0.6, 16.0], FER), ([12.5, 0.0, 0.0, 14.0, 0.6, 16.0], FER)]),
        MAT_TRAM if !haut => v.extend([([4.5, 0.0, 4.5, 11.5, 2.0, 11.5], FONTE), ([6.0, 2.0, 6.0, 10.0, 5.0, 10.0], FONTE), ([7.0, 5.0, 7.0, 9.0, 16.0, 9.0], FONTE)]),
        MAT_TRAM => v.extend([([7.0, 0.0, 7.0, 9.0, 15.0, 9.0], FONTE), ([7.25, 12.0, 9.0, 8.75, 13.5, 16.0], FONTE), ([7.5, 9.0, 9.0, 8.5, 10.0, 13.0], FONTE), ([7.0, 10.5, 14.0, 9.0, 12.0, 16.0], CUIVRE), ([6.0, 15.0, 6.0, 10.0, 16.0, 10.0], LAITON)]),
        MIROIR => v.extend([([0.0, 0.0, 0.0, 16.0, 16.0, 1.0], LAITON), ([2.0, 2.0, 1.0, 14.0, 14.0, 1.3], Soi(0))]),
        FAUTEUIL_VELOURS => {
            pieds(&mut v, [2.0, 1.0, 14.0, 15.0], 3.0, 1.5, NOYER);
            v.extend([([1.5, 3.0, 1.0, 14.5, 9.0, 15.0], Laine(14)), ([1.5, 9.0, 1.0, 14.5, 16.0, 4.0], Laine(14)), ([1.0, 9.0, 4.0, 3.5, 12.0, 14.5], Laine(14)), ([12.5, 9.0, 4.0, 15.0, 12.0, 14.5], Laine(14)), ([1.0, 12.0, 4.0, 3.5, 12.6, 14.5], LAITON), ([12.5, 12.0, 4.0, 15.0, 12.6, 14.5], LAITON)]);
        }
        GUERIDON => v.extend([([4.5, 0.0, 4.5, 11.5, 1.0, 11.5], FONTE), ([7.0, 1.0, 7.0, 9.0, 11.0, 9.0], FONTE), ([5.5, 11.0, 5.5, 10.5, 12.0, 10.5], FONTE), ([1.0, 12.0, 1.0, 15.0, 13.5, 15.0], MARBRE)]),
        // La longue-vue sur son pied : l'oeil d'un cote, le large de l'autre.
        TELESCOPE => v.extend([([5.0, 0.0, 5.0, 11.0, 1.0, 11.0], FONTE), ([7.0, 1.0, 7.0, 9.0, 9.0, 9.0], FONTE), ([6.0, 9.0, 6.0, 10.0, 11.0, 10.0], LAITON), ([6.5, 11.0, 1.0, 9.5, 14.0, 12.0], LAITON), ([6.0, 10.5, 11.0, 10.0, 14.5, 16.0], LAITON), ([7.0, 11.5, 0.0, 9.0, 13.5, 1.0], FONTE)]),
        BAGAGES => v.extend([([0.5, 0.0, 2.0, 15.5, 7.0, 13.0], Soi(0)), ([2.0, 7.0, 3.0, 12.0, 12.0, 12.0], Soi(0)), ([4.0, 12.0, 4.5, 11.0, 15.0, 10.5], Laine(12)), ([7.0, 3.0, 13.0, 9.0, 5.0, 13.6], LAITON), ([6.0, 9.0, 12.0, 8.0, 10.5, 12.6], LAITON)]),
        // Les machines du chocolat. Le torrefacteur : un tambour de tole au-dessus de son feu.
        TORREFACTEUR => v.extend([([1.0, 0.0, 2.0, 15.0, 5.0, 14.0], Pierre(ishi::BRIQUE_ROUGE)), ([4.0, 1.0, 14.0, 12.0, 4.5, 14.3], Soi(feu as u8)), ([1.0, 5.0, 7.0, 2.5, 11.0, 9.0], FER), ([13.5, 5.0, 7.0, 15.0, 11.0, 9.0], FER), ([2.5, 6.0, 4.0, 13.5, 14.0, 12.0], FONTE), ([2.5, 7.0, 3.0, 13.5, 13.0, 13.0], FONTE), ([15.0, 9.5, 7.5, 16.0, 10.5, 12.0], LAITON), ([5.0, 13.0, 6.0, 9.0, 16.0, 10.0], FER)]),
        // Le broyeur : deux rouleaux de granit sur une cuve.
        BROYEUR => v.extend([([1.0, 0.0, 1.0, 15.0, 6.0, 15.0], NOYER), ([0.0, 6.0, 0.0, 16.0, 7.0, 16.0], FER), ([1.0, 7.0, 1.0, 15.0, 8.0, 15.0], Soi(0)), ([1.5, 8.0, 5.0, 7.0, 14.0, 11.0], Pierre(ishi::GRANITE_GRIS)), ([9.0, 8.0, 5.0, 14.5, 14.0, 11.0], Pierre(ishi::GRANITE_GRIS)), ([7.25, 7.0, 7.25, 8.75, 16.0, 8.75], FER), ([1.0, 10.5, 7.5, 15.0, 11.5, 8.5], FER)]),
        // La conche : une auge longue, son rouleau, sa roue.
        CONCHE => v.extend([([0.0, 0.0, 1.0, 16.0, 8.0, 15.0], Soi(1)), ([0.0, 8.0, 1.0, 16.0, 11.0, 2.5], FER), ([0.0, 8.0, 13.5, 16.0, 11.0, 15.0], FER), ([0.0, 8.0, 2.5, 1.5, 11.0, 13.5], FER), ([14.5, 8.0, 2.5, 16.0, 11.0, 13.5], FER), ([1.5, 8.0, 2.5, 14.5, 10.0, 13.5], Soi(0)), ([5.0, 9.0, 3.5, 11.0, 14.0, 12.5], Pierre(ishi::GRANITE_GRIS)), ([1.0, 11.0, 7.0, 5.0, 12.0, 9.0], FER), ([2.0, 1.0, 15.0, 14.0, 7.0, 15.3], Soi(3))]),
        // Le caquelon sur son rechaud : la fondue baisse avec les parts.
        CAQUELON => {
            v.extend([([4.0, 0.0, 4.0, 12.0, 1.0, 12.0], FONTE), ([5.0, 1.0, 5.0, 6.0, 4.0, 6.0], FONTE), ([10.0, 1.0, 5.0, 11.0, 4.0, 6.0], FONTE), ([7.5, 1.0, 10.0, 8.5, 4.0, 11.0], FONTE)]);
            v.extend([([3.0, 4.0, 3.0, 13.0, 5.0, 13.0], Laine(14)), ([3.0, 5.0, 3.0, 13.0, 9.0, 4.0], Laine(14)), ([3.0, 5.0, 12.0, 13.0, 9.0, 13.0], Laine(14)), ([3.0, 5.0, 4.0, 4.0, 9.0, 12.0], Laine(14)), ([12.0, 5.0, 4.0, 13.0, 9.0, 12.0], Laine(14)), ([13.0, 7.0, 7.0, 16.0, 8.5, 9.0], NOYER)]);
            if etat > 0 {
                v.extend([([4.0, 5.0, 4.0, 12.0, 5.5 + etat.min(6) as f32 * 0.5, 12.0], Soi(0)), ([6.5, 1.0, 6.5, 9.5, 3.5, 9.5], Soi(1))]);
            }
        }
        // La demi-meule sur sa planche ; on la racle, elle raccourcit.
        DEMI_MEULE => {
            let l = 12.0 - etat.min(7) as f32 * 1.3;
            v.extend([([1.0, 0.0, 1.0, 15.0, 1.0, 15.0], NOYER), ([2.0, 1.0, 2.0, 14.0, 8.0, 1.0 + l], Soi(0)), ([2.0, 1.0, 1.0 + l, 14.0, 8.0, 2.0 + l], Soi(1))]);
        }
        TABLEAU_HEURES => v.extend([([0.0, 0.0, 0.0, 16.0, 16.0, 1.0], NOYER), ([1.0, 1.0, 1.0, 15.0, 15.0, 1.5], Soi(0))]),
        // La tete de pylone : une traverse et deux poulies.
        PYLONE => v.extend([([6.0, 0.0, 6.0, 10.0, 12.0, 10.0], FER), ([0.0, 12.0, 7.0, 16.0, 14.0, 9.0], FER), ([0.0, 14.0, 5.0, 2.0, 16.0, 11.0], FONTE), ([14.0, 14.0, 5.0, 16.0, 16.0, 11.0], FONTE), ([4.0, 9.0, 7.0, 6.0, 12.0, 9.0], FER), ([10.0, 9.0, 7.0, 12.0, 12.0, 9.0], FER)]),
        TABLE_JASS => {
            pieds(&mut v, [1.0, 1.0, 15.0, 15.0], 11.0, 2.0, NOYER);
            v.extend([([0.0, 11.0, 0.0, 16.0, 13.0, 16.0], NOYER), ([1.0, 13.0, 1.0, 15.0, 13.4, 15.0], Soi(0))]);
        }
        LAMPION => v.extend([([4.0, 2.0, 4.0, 12.0, 12.0, 12.0], Soi(0)), ([5.0, 1.0, 5.0, 11.0, 2.0, 11.0], FONTE), ([5.0, 12.0, 5.0, 11.0, 13.0, 11.0], FONTE), ([7.75, 13.0, 7.75, 8.25, 16.0, 8.25], FONTE)]),
        // Le poteau de Tell : une perche, un chapeau de planche, la pomme (tombee si `etat` vaut 1).
        POTEAU_POMME => {
            v.extend([([6.0, 0.0, 6.0, 10.0, 9.0, 10.0], EPICEA), ([4.0, 9.0, 4.0, 12.0, 10.0, 12.0], EPICEA)]);
            if etat == 0 {
                v.extend([([6.0, 10.0, 6.0, 10.0, 14.0, 10.0], Soi(0)), ([7.75, 14.0, 7.75, 8.25, 15.5, 8.25], EPICEA)]);
            }
        }
        // La rampe : deux rails de fer releves, d'ou part le palet.
        RAMPE_HORNUSS => v.extend([([5.0, 0.0, 0.0, 11.0, 1.0, 16.0], EPICEA), ([6.0, 1.0, 0.0, 7.0, 3.0, 8.0], FER), ([9.0, 1.0, 0.0, 10.0, 3.0, 8.0], FER), ([6.0, 3.0, 6.0, 7.0, 5.0, 12.0], FER), ([9.0, 3.0, 6.0, 10.0, 5.0, 12.0], FER), ([6.0, 5.0, 10.0, 7.0, 8.0, 16.0], FER), ([9.0, 5.0, 10.0, 10.0, 8.0, 16.0], FER)]),
        // La table a caquelon : le plateau de natte sur une couverture, le poele dessous, la fondue au milieu.
        TABLE_CAQUELON => {
            v.extend([([3.0, 0.0, 3.0, 13.0, 5.0, 13.0], CATELLE), ([0.5, 1.0, 0.5, 15.5, 6.5, 15.5], Laine(14)), ([0.0, 6.5, 0.0, 16.0, 8.0, 16.0], Soi(0)), ([5.0, 8.0, 5.0, 11.0, 9.0, 11.0], FONTE), ([4.5, 9.0, 4.5, 11.5, 11.0, 11.5], Laine(12))]);
            if etat != 0 {
                v.push(([5.0, 11.0, 5.0, 11.0, 11.3, 11.0], Soi(1)));
            }
        }
        // Le paravent : trois feuilles de papier dans un cadre laque.
        PARAVENT => v.extend([([0.0, 0.0, 6.5, 16.0, 1.0, 9.5], NOYER), ([0.0, 1.0, 7.5, 16.0, 15.0, 8.5], Soi(etat & 15)), ([0.0, 15.0, 7.0, 16.0, 16.0, 9.0], NOYER), ([0.0, 1.0, 7.0, 0.8, 15.0, 9.0], NOYER), ([15.2, 1.0, 7.0, 16.0, 15.0, 9.0], NOYER)]),
        // Le jardin de poche : un plateau, la mousse, l'edelweiss, et l'arete de sa cloche de verre.
        JARDIN_POCHE => v.extend([([3.0, 0.0, 3.0, 13.0, 2.0, 13.0], NOYER), ([4.0, 2.0, 4.0, 12.0, 3.5, 12.0], Bloc(blocks::HAIGOKE)), ([9.0, 3.5, 5.0, 11.0, 5.0, 7.0], GNEISS), ([4.0, 3.5, 8.0, 12.0, 10.0, 8.0], Soi(0)), ([8.0, 3.5, 4.0, 8.0, 10.0, 12.0], Soi(0)), ([3.5, 2.0, 3.5, 4.0, 12.0, 4.0], LAITON), ([12.0, 2.0, 3.5, 12.5, 12.0, 4.0], LAITON), ([3.5, 2.0, 12.0, 4.0, 12.0, 12.5], LAITON), ([12.0, 2.0, 12.0, 12.5, 12.0, 12.5], LAITON), ([3.5, 12.0, 3.5, 12.5, 12.6, 12.5], Soi(1)), ([7.0, 12.6, 7.0, 9.0, 14.0, 9.0], LAITON)]),
        // Le planetaire : trois globes, un par pays, autour d'un soleil de laiton.
        // Le laboratoire : une paillasse de carreaux, un ballon sur son feu, un tube, des fioles.
        LABORATOIRE => {
            pieds(&mut v, [1.0, 2.0, 15.0, 14.0], 8.0, 1.5, FER);
            v.extend([([0.0, 8.0, 1.0, 16.0, 9.5, 15.0], CATELLE), ([2.0, 9.5, 5.0, 5.0, 11.0, 8.0], FONTE), ([1.5, 11.0, 4.5, 5.5, 14.5, 8.5], Soi(0)), ([3.0, 14.5, 6.0, 4.0, 16.0, 7.0], Soi(1)), ([4.0, 15.0, 6.2, 10.0, 15.6, 6.8], CUIVRE), ([9.0, 9.5, 5.0, 11.0, 15.6, 8.0], Soi(1)), ([12.5, 9.5, 4.0, 14.5, 12.5, 6.0], Soi(2)), ([12.5, 9.5, 8.0, 14.5, 13.5, 10.0], Soi(0)), ([6.5, 9.5, 11.0, 9.5, 10.2, 14.0], FER)]);
        }
        PLANETAIRE => v.extend([([3.0, 0.0, 3.0, 13.0, 2.0, 13.0], NOYER), ([2.0, 2.0, 2.0, 14.0, 3.0, 14.0], Soi(0)), ([7.5, 3.0, 7.5, 8.5, 9.0, 8.5], LAITON), ([6.0, 9.0, 6.0, 10.0, 13.0, 10.0], Soi(1)), ([1.0, 7.0, 7.6, 15.0, 7.6, 8.4], LAITON), ([7.6, 5.0, 1.0, 8.4, 5.6, 8.0], LAITON), ([0.0, 7.6, 6.5, 3.0, 10.6, 9.5], Laine(14)), ([13.0, 7.6, 6.5, 16.0, 10.6, 9.5], Bloc(BLOC_TURQUOISE)), ([6.5, 5.6, 0.0, 9.5, 8.6, 3.0], CATELLE)]),
        // Le poste des trois mondes : un guichet, neuf cases, un cor de laiton pendu.
        POSTE_MONDES => v.extend([([0.0, 0.0, 1.0, 16.0, 9.0, 15.0], NOYER), ([0.0, 9.0, 1.0, 16.0, 10.0, 16.0], CUIVRE), ([0.0, 10.0, 1.0, 16.0, 16.0, 8.0], Bois(w::ERABLE)), ([1.0, 10.5, 8.0, 15.0, 15.5, 8.4], Soi(0)), ([4.0, 1.0, 15.0, 12.0, 8.0, 15.4], Soi(1)), ([12.0, 10.0, 11.0, 14.0, 11.5, 14.0], LAITON)]),
        VITRAIL_HEURES => v.extend([([0.0, 0.0, 6.0, 16.0, 1.0, 10.0], GNEISS), ([0.0, 1.0, 7.0, 16.0, 16.0, 9.0], Soi(etat & 7))]),
        // Le banquet : une longue nappe, et ce qu'il en reste, de huit parts a rien.
        BANQUET => {
            pieds(&mut v, [1.0, 1.0, 15.0, 15.0], 11.0, 2.0, NOYER);
            v.push(([0.0, 9.0, 0.0, 16.0, 13.2, 16.0], Laine(0)));
            for k in 0..(8 - etat.min(8)) {
                let (x, z) = (1.0 + (k % 4) as f32 * 3.6, if k < 4 { 2.0 } else { 9.5 });
                let m = [Soi(0), Bloc(blocks::KABOCHA), Soi(1), Laine(1)][(k % 4) as usize];
                v.extend([([x, 13.2, z, x + 3.0, 13.7, z + 4.0], Pierre(ishi::MARBRE_POLI)), ([x + 0.6, 13.7, z + 0.8, x + 2.4, 15.2, z + 3.2], m)]);
            }
        }
        // Le tablier : trois planches de hickory, une corde de chaque cote.
        TABLIER => v.extend([([0.0, 13.0, 0.0, 5.0, 14.5, 16.0], Bois(w::HICKORY)), ([5.5, 13.0, 0.0, 10.5, 14.5, 16.0], Bois(w::HICKORY)), ([11.0, 13.0, 0.0, 16.0, 14.5, 16.0], Bois(w::HICKORY)), ([0.0, 12.0, 0.0, 16.0, 13.0, 1.5], FONTE), ([0.0, 12.0, 14.5, 16.0, 13.0, 16.0], FONTE)]),
        // La grande horloge de la manufacture : arretee, puis en marche.
        GRANDE_HORLOGE => v.extend([([0.0, 0.0, 0.0, 16.0, 16.0, 13.0], NOYER), ([1.0, 1.0, 13.0, 15.0, 15.0, 14.0], Soi(etat & 1)), ([0.0, 0.0, 13.0, 16.0, 1.0, 15.0], LAITON), ([0.0, 15.0, 13.0, 16.0, 16.0, 15.0], LAITON), ([0.0, 1.0, 13.0, 1.0, 15.0, 15.0], LAITON), ([15.0, 1.0, 13.0, 16.0, 15.0, 15.0], LAITON)]),
        _ => return None,
    }
    Some(v)
}

/// Un meuble de deux blocs de haut.
pub fn double(b: B) -> bool {
    b == MAT_TRAM
}

/// L'assise d'un siege.
pub fn siege(b: B) -> Option<f64> {
    match b {
        BANC_COIN => Some(8.8 / 16.0),
        FAUTEUIL_VELOURS => Some(9.0 / 16.0),
        _ => None,
    }
}

/// On marche au travers.
pub fn mince(b: B) -> bool {
    matches!(b, VOLET | VOIE_TRAM | MIROIR | TABLEAU_HEURES | LAMPION | RAMPE_HORNUSS)
}

/// Ce que montre un meuble a plusieurs etats : les parts d'une fondue (0 : vide), ce qu'on a racle, la pomme tombee.
pub fn etat(b: B, m: u8) -> Option<u8> {
    match b {
        CAQUELON | DEMI_MEULE | TABLE_CAQUELON => Some(m >> 2 & 7),
        POTEAU_POMME | GRANDE_HORLOGE => Some(m >> 2 & 1),
        PARAVENT | BANQUET => Some(m >> 2 & 15),
        VITRAIL_HEURES => Some(m >> 2 & 7),
        _ => None,
    }
}

/// Jusqu'ou un poele allume chauffe la piece.
pub const CHAUFFE: i32 = 7;

/// Les recettes des meubles : chacun dans son bois.
pub fn recettes(v: &mut Vec<Recipe>) {
    let p = |e| w::planks(e) as Id;
    let pi = |f: usize| ishi::block(f) as Id;
    let laine = |c: u8| dyes::wool(c) as Id;
    let (fer, cuivre, pepite) = (items::IRON_INGOT, items::COPPER_INGOT, items::IRON_NUGGET);
    // Les catelles : de la terre cuite, un email vert.
    add(v, &["BBB", "BDB", "BBB"], &[('B', blocks::BRICK as Id), ('D', dyes::dye(13))], CATELLES as Id, 8);
    add(v, &["CCC", "CFC", "GGG"], &[('C', CATELLES as Id), ('F', blocks::FURNACE as Id), ('G', pi(ishi::GNEISS))], POELE as Id, 1);
    add(v, &["P  ", "PLL", "PPP"], &[('P', p(w::AROLE)), ('L', laine(14))], BANC_COIN as Id, 2);
    add(v, &["P P", "PLP", "S S"], &[('P', p(w::AROLE)), ('L', laine(0)), ('S', STICK)], BERCEAU as Id, 1);
    add(v, &["PR", "PW", "PR"], &[('P', ANY_WOOD_SLAB), ('R', dyes::dye(14)), ('W', dyes::dye(0))], VOLET as Id, 4);
    add_any(v, &[ANY_WOOD_SLAB, blocks::DIRT as Id, crate::flowers::NADESHIKO as Id], GERANIUMS as Id, 2);
    add(v, &["L L", "LLL"], &[('L', w::log(w::MELEZE) as Id)], BASSIN_TRONC as Id, 1);
    add(v, &["GGG", " L "], &[('G', pi(ishi::GNEISS)), ('L', w::log(w::MELEZE) as Id)], DISQUE_PIERRE as Id, 2);
    add(v, &["PSP", "PSP", "PPP"], &[('P', p(w::NOYER)), ('S', blocks::SUYAKI as Id)], VAISSELIER as Id, 1);
    add(v, &[" I ", "I I", "III"], &[('I', fer)], BOILLE as Id, 1);
    add(v, &[" O ", "CTC", " C "], &[('O', cuivre), ('C', CRISTAL_ROCHE), ('T', blocks::TORCH as Id)], LUSTRE as Id, 1);
    add(v, &["III", "N N"], &[('I', fer), ('N', pepite)], BALCON_FER as Id, 1);
    add(v, &["GNG", "NCN", "GNG"], &[('G', blocks::GLASS as Id), ('N', pepite), ('C', CRISTAL_ROCHE)], VITRAIL_ALPESTRE as Id, 8);
    add(v, &["III", " I ", "III"], &[('I', fer)], BITTE as Id, 2);
    add(v, &["I I", "IGI"], &[('I', fer), ('G', blocks::GRAVEL as Id)], VOIE_TRAM as Id, 2);
    add(v, &["IC", "I ", "I "], &[('I', fer), ('C', items::COPPER_INGOT)], MAT_TRAM as Id, 1);
    add(v, &["OGO", "OGO", "OGO"], &[('O', items::GOLD_NUGGET), ('G', blocks::GLASS as Id)], MIROIR as Id, 1);
    add(v, &["R R", "RRR", "P P"], &[('R', laine(14)), ('P', p(w::NOYER))], FAUTEUIL_VELOURS as Id, 1);
    add(v, &["MMM", " I "], &[('M', pi(ishi::MARBRE_POLI)), ('I', fer)], GUERIDON as Id, 2);
    add(v, &["LOL", " I "], &[('L', LENTILLE), ('O', cuivre), ('I', fer)], TELESCOPE as Id, 1);
    add(v, &["LLL", "LCL"], &[('L', items::LEATHER), ('C', blocks::CHEST as Id)], BAGAGES as Id, 2);
    add(v, &["III", "IFI", "BBB"], &[('I', fer), ('F', blocks::FURNACE as Id), ('B', pi(ishi::BRIQUE_ROUGE))], TORREFACTEUR as Id, 1);
    add(v, &["GIG", "PPP"], &[('G', blocks::STONE as Id), ('I', fer), ('P', p(w::NOYER))], BROYEUR as Id, 1);
    add(v, &["B B", "BBB", " I "], &[('B', blocks::BRICK as Id), ('I', fer)], CAQUELON as Id, 1);
    add_any(v, &[RACLER_MI_VIEUX, RACLER_MI_VIEUX, ANY_WOOD_SLAB], DEMI_MEULE as Id, 1);
    add(v, &["IRI", " I "], &[('I', fer), ('R', ROUAGE)], PYLONE as Id, 1);
    // Le papier d'ici se fait de chiffons de lin ; celui du Japon va aussi.
    add(v, &["FFF"], &[('F', FIBRE_LIN)], PAPIER_CHIFFON, 3);
    for papier in [items::WASHI, PAPIER_CHIFFON] {
        add(v, &["PPP", "PWP", "PPP"], &[('P', p(w::NOYER)), ('W', papier)], TABLEAU_HEURES as Id, 1);
        add_any(v, &[TABLE_FERME as Id, laine(13), papier], TABLE_JASS as Id, 1);
        add(v, &["WWW", "WTW", "WWW"], &[('W', papier), ('T', blocks::TORCH as Id)], LAMPION as Id, 4);
    }
    add(v, &["A", "S", "S"], &[('A', items::APPLE), ('S', ANY_PLANKS)], POTEAU_POMME as Id, 1);
    add(v, &["I I", "PPP"], &[('I', fer), ('P', ANY_PLANKS)], RAMPE_HORNUSS as Id, 1);
    // Les cables, les transports, les jeux et le carnet.
    add(v, &["NNN", "SSS", "NNN"], &[('N', pepite), ('S', items::STRING)], CABLE, 4);
    add(v, &["OO ", "O O", "LOO"], &[('O', items::COPPER_NUGGET), ('L', laine(14))], COR_POSTILLON, 1);
    add(v, &["CC", "CC"], &[('C', items::COAL)], PALET, 4);
    add(v, &["PSP", "PPP", " S "], &[('P', ANY_PLANKS), ('S', STICK)], PLANCHETTE, 1);
    add(v, &[" G ", "GGG"], &[('G', pi(ishi::GNEISS))], PIERRE_BERGER, 1);
    add(v, &["I", "G"], &[('I', fer), ('G', pi(ishi::GNEISS))], PIERRE_CURLING, 2);
    add_any(v, &[items::BOOK, CRISTAL_ROCHE], CARNET_SUISSE, 1);
}

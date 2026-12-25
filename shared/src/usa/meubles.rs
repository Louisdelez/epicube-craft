//! Les meubles, la campagne et les machines des USA (lots O3, O4 et O5) : chacun est une liste de petites boites, en
//! seiziemes de bloc, dessinees face a +z et tournees vers celui qui les pose. Un meuble de plus, c'est une ligne de
//! plus dans `boites_de`.
//!
//! La meta : le sens (bits 0 et 1, indice dans `signal::DIRS4`) et la moitie haute des meubles de deux blocs
//! (`DOOR_UPPER`). Une machine (`Genre::Machine`) porte celle des fours (`ro::meta`) : son sens, et son feu.
use crate::apport::*;
use crate::blocks::{self, Box6, Piece, Tile, B, DOOR_UPPER};
use crate::ishi;
use crate::woods as w;

/// De quoi est faite une boite.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat {
    /// Un dessin propre au meuble (le rang de sa texture).
    Soi(u8),
    /// Les planches d'une essence.
    Bois(w::Essence),
    /// Une etoffe de cette couleur.
    Laine(u8),
    /// Une famille de pierre, de mur ou de toit.
    Pierre(usize),
    /// Un bloc du jeu.
    Bloc(B),
}

use Mat::*;

/// Les planches de bambou.
const BAMBOU: Mat = Bois(w::TAKE);

const CLAIR: Mat = Bois(w::CHENE_BLANC);
const SOMBRE: Mat = Bois(w::HICKORY);
const FER: Mat = Bloc(blocks::IRON_BLOCK);
const FONTE: Mat = Bloc(blocks::COAL_BLOCK);
const LAITON: Mat = Bloc(blocks::GOLD_BLOCK);
const CUIVRE: Mat = Bloc(blocks::COPPER_BLOCK);
const BLANC: Mat = Pierre(ishi::PLATRE);

type Morceau = ([f32; 6], Mat);

/// Les boites d'un meuble : `haut` sa moitie haute, `etat` son feu (une machine) ou ce qu'on en a mange (le festin).
fn boites_de(b: B, haut: bool, etat: u8) -> Vec<Morceau> {
    let pieds = |x0: f32, z0: f32, x1: f32, z1: f32, h: f32, e: f32, m: Mat| [(x0, z0), (x1 - e, z0), (x0, z1 - e), (x1 - e, z1 - e)].map(|(x, z)| ([x, 0.0, z, x + e, h, z + e], m));
    if let Some(v) = crate::suisse::fromage::boites(b, etat) {
        return v;
    }
    if let Some(v) = crate::suisse::foin::boites(b).or_else(|| crate::suisse::meubles::boites(b, haut, etat)) {
        return v;
    }
    let mut v: Vec<Morceau> = Vec::new();
    match b {
        FAUTEUIL_BASCULE => {
            v.extend([([2.0, 0.0, 1.0, 3.5, 1.5, 15.0], SOMBRE), ([12.5, 0.0, 1.0, 14.0, 1.5, 15.0], SOMBRE)]);
            v.extend(pieds(2.0, 3.0, 14.0, 13.5, 7.0, 1.5, SOMBRE));
            v.extend([([2.0, 7.0, 3.0, 14.0, 8.5, 14.0], CLAIR), ([2.0, 8.5, 2.5, 3.5, 16.0, 4.0], SOMBRE), ([12.5, 8.5, 2.5, 14.0, 16.0, 4.0], SOMBRE), ([3.5, 14.0, 2.75, 12.5, 16.0, 3.75], SOMBRE)]);
            v.extend([5.0f32, 7.25, 9.5].map(|x| ([x, 8.5, 3.0, x + 1.5, 14.0, 3.5], CLAIR)));
            v.extend([([1.5, 11.5, 4.0, 3.5, 12.5, 13.0], SOMBRE), ([12.5, 11.5, 4.0, 14.5, 12.5, 13.0], SOMBRE), ([2.0, 8.5, 11.5, 3.5, 11.5, 13.0], SOMBRE), ([12.5, 8.5, 11.5, 14.0, 11.5, 13.0], SOMBRE)]);
        }
        TABOURET => v.extend([([4.5, 0.0, 4.5, 11.5, 1.0, 11.5], FER), ([7.25, 1.0, 7.25, 8.75, 10.0, 8.75], FER), ([5.0, 4.0, 5.0, 11.0, 4.75, 11.0], FER), ([3.5, 10.0, 3.5, 12.5, 12.0, 12.5], Laine(14))]),
        CHAISE => {
            v.extend(pieds(3.0, 3.0, 13.0, 13.0, 8.0, 1.5, SOMBRE));
            v.extend([([3.0, 8.0, 3.0, 13.0, 9.0, 13.0], CLAIR), ([3.0, 9.0, 3.0, 4.5, 16.0, 4.5], SOMBRE), ([11.5, 9.0, 3.0, 13.0, 16.0, 4.5], SOMBRE), ([4.5, 14.0, 3.25, 11.5, 15.5, 4.25], SOMBRE), ([4.5, 11.0, 3.25, 11.5, 12.5, 4.25], SOMBRE)]);
        }
        BANC => v.extend([
            ([1.0, 0.0, 4.0, 2.5, 7.0, 12.0], FONTE),
            ([13.5, 0.0, 4.0, 15.0, 7.0, 12.0], FONTE),
            ([0.0, 7.0, 4.0, 16.0, 8.0, 7.5], CLAIR),
            ([0.0, 7.0, 8.5, 16.0, 8.0, 12.0], CLAIR),
            ([1.0, 8.0, 3.0, 2.5, 15.0, 4.0], FONTE),
            ([13.5, 8.0, 3.0, 15.0, 15.0, 4.0], FONTE),
            ([0.0, 9.5, 4.0, 16.0, 11.5, 5.0], CLAIR),
            ([0.0, 12.5, 4.0, 16.0, 14.5, 5.0], CLAIR),
        ]),
        TABLE_FERME => {
            v.extend(pieds(1.0, 1.0, 15.0, 15.0, 13.0, 2.0, SOMBRE));
            v.extend([([0.0, 13.0, 0.0, 16.0, 15.0, 16.0], CLAIR), ([1.0, 11.5, 1.0, 15.0, 13.0, 2.0], SOMBRE), ([1.0, 11.5, 14.0, 15.0, 13.0, 15.0], SOMBRE)]);
        }
        PLAN_CUISINE => v.extend([([0.0, 0.0, 0.0, 16.0, 1.5, 12.5], FONTE), ([0.0, 1.5, 0.0, 16.0, 14.0, 14.0], CLAIR), ([0.0, 14.0, 0.0, 16.0, 16.0, 16.0], BLANC), ([1.0, 3.0, 14.0, 7.5, 12.5, 14.5], BLANC), ([8.5, 3.0, 14.0, 15.0, 12.5, 14.5], BLANC), ([6.0, 8.0, 14.5, 6.8, 9.5, 15.0], LAITON), ([9.2, 8.0, 14.5, 10.0, 9.5, 15.0], LAITON)]),
        HORLOGE_HAUTE if !haut => v.extend([([3.0, 0.0, 4.0, 13.0, 3.0, 13.0], SOMBRE), ([4.0, 3.0, 5.0, 12.0, 16.0, 12.0], SOMBRE), ([5.0, 4.0, 12.0, 11.0, 16.0, 12.2], Soi(0))]),
        HORLOGE_HAUTE => v.extend([([4.0, 0.0, 5.0, 12.0, 2.0, 12.0], SOMBRE), ([3.0, 2.0, 4.0, 13.0, 12.0, 13.0], SOMBRE), ([4.0, 3.0, 13.0, 12.0, 11.0, 13.2], Soi(1)), ([2.5, 12.0, 3.5, 13.5, 13.0, 13.5], SOMBRE), ([5.0, 13.0, 5.0, 11.0, 14.5, 12.0], SOMBRE), ([7.25, 14.5, 7.5, 8.75, 16.0, 9.0], LAITON)]),
        BAIGNOIRE => {
            v.extend(pieds(2.0, 1.0, 14.0, 15.0, 3.0, 2.0, LAITON));
            v.extend([([1.0, 3.0, 0.5, 15.0, 4.5, 15.5], BLANC), ([1.0, 4.5, 0.5, 2.5, 12.0, 15.5], BLANC), ([13.5, 4.5, 0.5, 15.0, 12.0, 15.5], BLANC), ([2.5, 4.5, 0.5, 13.5, 12.0, 2.0], BLANC), ([2.5, 4.5, 14.0, 13.5, 12.0, 15.5], BLANC), ([0.5, 12.0, 0.0, 15.5, 13.0, 1.5], BLANC), ([0.5, 12.0, 14.5, 15.5, 13.0, 16.0], BLANC), ([0.5, 12.0, 1.5, 2.0, 13.0, 14.5], BLANC), ([14.0, 12.0, 1.5, 15.5, 13.0, 14.5], BLANC), ([2.5, 4.5, 2.0, 13.5, 10.5, 14.0], Soi(0)), ([7.25, 13.0, 0.5, 8.75, 16.0, 1.5], LAITON), ([7.25, 15.0, 1.5, 8.75, 16.0, 4.0], LAITON)]);
        }
        BOITE_LETTRES => v.extend([([7.0, 0.0, 7.0, 9.0, 9.0, 9.0], CLAIR), ([5.0, 8.0, 3.0, 11.0, 9.0, 13.0], CLAIR), ([4.5, 9.0, 2.0, 11.5, 13.5, 14.0], FER), ([5.5, 13.5, 2.0, 10.5, 15.0, 14.0], FER), ([5.0, 9.5, 14.0, 11.0, 13.5, 14.3], Soi(0)), ([11.5, 11.0, 5.0, 12.2, 15.5, 6.0], Laine(14)), ([11.5, 13.5, 6.0, 12.2, 15.5, 8.5], Laine(14))]),
        GIROUETTE => v.extend([([7.5, 0.0, 7.5, 8.5, 9.0, 8.5], FONTE), ([6.5, 0.0, 6.5, 9.5, 1.0, 9.5], FONTE), ([1.0, 5.0, 7.75, 15.0, 5.5, 8.25], FONTE), ([7.75, 5.0, 1.0, 8.25, 5.5, 15.0], FONTE), ([7.0, 6.5, 7.0, 9.0, 8.0, 9.0], LAITON), ([0.0, 8.0, 8.0, 16.0, 16.0, 8.0], Soi(0))]),
        ABREUVOIR => {
            v.extend(pieds(1.0, 3.0, 15.0, 13.0, 3.0, 2.0, SOMBRE));
            v.extend([([0.0, 3.0, 2.0, 16.0, 4.5, 14.0], CLAIR), ([0.0, 4.5, 2.0, 16.0, 11.0, 3.5], CLAIR), ([0.0, 4.5, 12.5, 16.0, 11.0, 14.0], CLAIR), ([0.0, 4.5, 3.5, 1.0, 11.0, 12.5], CLAIR), ([15.0, 4.5, 3.5, 16.0, 11.0, 12.5], CLAIR), ([1.0, 4.5, 3.5, 15.0, 9.5, 12.5], Soi(0))]);
        }
        POMPE => v.extend([([4.0, 0.0, 4.0, 12.0, 1.5, 12.0], FONTE), ([6.5, 1.5, 6.5, 9.5, 12.0, 9.5], FONTE), ([6.0, 12.0, 6.0, 10.0, 13.5, 10.0], FONTE), ([7.0, 9.0, 9.5, 9.0, 10.5, 14.0], FONTE), ([7.0, 7.5, 12.5, 9.0, 9.0, 14.0], FONTE), ([7.5, 13.5, 7.5, 8.5, 15.5, 8.5], FER), ([7.5, 14.5, 1.0, 8.5, 15.5, 7.5], FER), ([7.5, 8.0, 0.5, 8.5, 15.0, 1.5], FER)]),
        EPOUVANTAIL if !haut => v.extend([([7.0, 0.0, 7.0, 9.0, 16.0, 9.0], CLAIR), ([4.5, 8.0, 5.5, 11.5, 16.0, 10.5], Laine(11)), ([4.5, 5.0, 5.5, 7.5, 8.0, 10.5], Laine(11)), ([8.5, 6.0, 5.5, 11.5, 8.0, 10.5], Laine(11)), ([5.5, 2.5, 6.5, 7.0, 5.0, 9.5], Bloc(BOTTE_BLE)), ([9.0, 3.5, 6.5, 10.5, 6.0, 9.5], Bloc(BOTTE_BLE))]),
        EPOUVANTAIL => v.extend([([4.5, 0.0, 5.5, 11.5, 4.0, 10.5], Laine(14)), ([0.0, 1.0, 6.5, 4.5, 4.0, 9.5], Laine(14)), ([11.5, 1.0, 6.5, 16.0, 4.0, 9.5], Laine(14)), ([4.5, 4.0, 4.5, 11.5, 11.0, 11.5], Bloc(blocks::KABOCHA)), ([5.5, 5.5, 11.5, 10.5, 10.0, 11.7], Soi(0)), ([2.0, 11.0, 2.0, 14.0, 12.0, 14.0], Bloc(BOTTE_BLE)), ([5.0, 12.0, 5.0, 11.0, 15.5, 11.0], Bloc(BOTTE_BLE))]),
        REVERBERE if !haut => v.extend([([4.5, 0.0, 4.5, 11.5, 2.0, 11.5], FONTE), ([5.5, 2.0, 5.5, 10.5, 5.0, 10.5], FONTE), ([7.0, 5.0, 7.0, 9.0, 16.0, 9.0], FONTE)]),
        REVERBERE => v.extend([([7.0, 0.0, 7.0, 9.0, 5.0, 9.0], FONTE), ([5.0, 4.0, 5.0, 11.0, 5.0, 11.0], FONTE), ([5.0, 5.0, 5.0, 11.0, 12.5, 11.0], Soi(0)), ([4.0, 12.5, 4.0, 12.0, 13.5, 12.0], FONTE), ([6.0, 13.5, 6.0, 10.0, 15.0, 10.0], FONTE)]),
        BOUCHE_INCENDIE => v.extend([([4.5, 0.0, 4.5, 11.5, 1.5, 11.5], Laine(14)), ([5.5, 1.5, 5.5, 10.5, 10.0, 10.5], Laine(14)), ([4.5, 10.0, 4.5, 11.5, 11.0, 11.5], Laine(14)), ([6.0, 11.0, 6.0, 10.0, 13.0, 10.0], Laine(14)), ([7.0, 13.0, 7.0, 9.0, 14.0, 9.0], FER), ([3.5, 6.0, 6.5, 12.5, 9.0, 9.5], FER), ([6.5, 5.5, 10.5, 9.5, 8.5, 12.0], FER)]),
        LAMPE_PETROLE => v.extend([([5.0, 0.0, 5.0, 11.0, 1.0, 11.0], LAITON), ([5.5, 1.0, 5.5, 10.5, 4.0, 10.5], LAITON), ([7.0, 4.0, 7.0, 9.0, 5.0, 9.0], FONTE), ([6.0, 5.0, 6.0, 10.0, 11.5, 10.0], Soi(0)), ([7.0, 11.5, 7.0, 9.0, 13.0, 9.0], FER)]),
        PLAFONNIER => v.extend([([7.5, 12.0, 7.5, 8.5, 16.0, 8.5], LAITON), ([2.0, 11.0, 2.0, 14.0, 12.0, 14.0], LAITON), ([3.0, 8.0, 3.0, 13.0, 11.0, 13.0], Soi(0)), ([5.0, 6.0, 5.0, 11.0, 8.0, 11.0], Soi(0)), ([7.0, 5.0, 7.0, 9.0, 6.0, 9.0], LAITON)]),
        ROUE_CHARIOT => v.extend([([0.0, 0.0, 8.0, 16.0, 16.0, 8.0], Soi(0)), ([7.0, 7.0, 6.5, 9.0, 9.0, 9.5], FER)]),
        BASE_BASEBALL => v.push(([2.0, 0.0, 2.0, 14.0, 1.0, 14.0], Laine(0))),
        COUPE => v.extend([([5.0, 0.0, 5.0, 11.0, 2.0, 11.0], SOMBRE), ([7.0, 2.0, 7.0, 9.0, 5.0, 9.0], LAITON), ([5.5, 5.0, 5.5, 10.5, 11.0, 10.5], LAITON), ([5.0, 10.0, 5.0, 11.0, 12.0, 11.0], LAITON), ([3.5, 6.5, 7.5, 5.5, 10.0, 8.5], LAITON), ([10.5, 6.5, 7.5, 12.5, 10.0, 8.5], LAITON)]),
        CASIER_HOMARDS => v.extend([([0.0, 0.0, 2.0, 16.0, 1.0, 14.0], CLAIR), ([0.0, 1.0, 2.0, 1.5, 9.0, 14.0], Soi(0)), ([14.5, 1.0, 2.0, 16.0, 9.0, 14.0], Soi(0)), ([1.5, 1.0, 2.0, 14.5, 9.0, 3.0], Soi(0)), ([1.5, 1.0, 13.0, 14.5, 9.0, 14.0], Soi(0)), ([0.0, 9.0, 3.5, 16.0, 10.0, 12.5], CLAIR), ([0.0, 10.0, 5.5, 16.0, 11.0, 10.5], CLAIR), ([5.0, 11.0, 6.5, 11.0, 12.5, 9.5], Bloc(blocks::WARA))]),
        PIANO => {
            v.extend([([0.0, 0.0, 2.0, 16.0, 16.0, 10.0], SOMBRE), ([0.0, 7.5, 10.0, 16.0, 9.0, 16.0], SOMBRE), ([0.0, 9.0, 14.5, 1.0, 11.0, 16.0], SOMBRE), ([15.0, 9.0, 14.5, 16.0, 11.0, 16.0], SOMBRE), ([0.0, 9.0, 10.0, 1.0, 11.0, 14.5], SOMBRE), ([15.0, 9.0, 10.0, 16.0, 11.0, 14.5], SOMBRE), ([1.0, 9.0, 10.5, 15.0, 9.75, 15.5], Soi(0)), ([2.0, 10.5, 10.0, 14.0, 15.5, 10.3], Soi(1)), ([1.0, 0.0, 13.5, 2.5, 7.5, 15.0], SOMBRE), ([13.5, 0.0, 13.5, 15.0, 7.5, 15.0], SOMBRE), ([6.0, 1.0, 10.0, 7.5, 1.6, 12.0], LAITON), ([8.5, 1.0, 10.0, 10.0, 1.6, 12.0], LAITON)]);
        }
        SIGNAL if !haut => v.extend([([5.0, 0.0, 5.0, 11.0, 2.0, 11.0], Pierre(ishi::GRANITE_GRIS)), ([7.0, 2.0, 7.0, 9.0, 16.0, 9.0], FONTE), ([9.0, 3.0, 7.5, 11.0, 10.0, 8.5], FER)]),
        SIGNAL => v.extend([([7.0, 0.0, 7.0, 9.0, 15.0, 9.0], FONTE), ([0.0, 9.0, 9.0, 9.5, 12.0, 9.8], Laine(14)), ([0.0, 9.0, 8.9, 2.0, 12.0, 9.9], Laine(0)), ([9.5, 8.0, 8.0, 13.0, 13.0, 10.0], FONTE), ([10.0, 10.5, 10.0, 12.5, 12.5, 10.4], Soi(0)), ([6.5, 15.0, 6.5, 9.5, 16.0, 9.5], FONTE)]),
        FESTIN => {
            let reste = 8 - etat.min(7) as i32;
            v.extend([([0.5, 0.0, 2.0, 15.5, 1.0, 14.0], FER), ([1.0, 1.0, 2.5, 15.0, 1.6, 13.5], BLANC)]);
            if reste > 2 {
                let l = 3.0 + reste as f32;
                v.extend([([3.0, 1.6, 4.5, 3.0 + l - 1.0, 7.0, 11.5], Soi(0)), ([3.5, 7.0, 5.5, 2.5 + l - 1.0, 8.5, 10.5], Soi(0))]);
            }
            if reste > 5 {
                v.extend([([11.0, 2.0, 3.5, 14.5, 4.5, 5.5], Soi(0)), ([11.0, 2.0, 10.5, 14.5, 4.5, 12.5], Soi(0))]);
            }
            v.extend([([1.5, 1.6, 3.0, 3.0, 3.0, 5.0], Laine(1)), ([1.5, 1.6, 10.5, 3.0, 3.0, 12.5], Laine(14))]);
        }
        // Les machines (O5).
        PRESSE_POMMES => {
            v.extend([([1.0, 0.0, 2.0, 3.0, 16.0, 4.0], CLAIR), ([13.0, 0.0, 2.0, 15.0, 16.0, 4.0], CLAIR), ([1.0, 14.0, 4.0, 15.0, 16.0, 12.0], CLAIR), ([1.0, 0.0, 12.0, 3.0, 16.0, 14.0], CLAIR), ([13.0, 0.0, 12.0, 15.0, 16.0, 14.0], CLAIR)]);
            v.extend([([3.0, 3.0, 3.0, 13.0, 4.5, 13.0], SOMBRE), ([4.0, 4.5, 4.0, 12.0, 10.0, 12.0], Soi(0)), ([4.5, 10.0, 4.5, 11.5, 11.0, 11.5], SOMBRE), ([7.25, 11.0, 7.25, 8.75, 16.0, 8.75], FER), ([7.0, 2.0, 13.0, 9.0, 3.5, 15.5], SOMBRE)]);
        }
        EVAPORATEUR => {
            let feu = if etat > 0 { Soi(1) } else { Soi(0) };
            v.extend([([0.0, 0.0, 1.0, 16.0, 9.0, 15.0], Pierre(ishi::BRIQUE_ROUGE)), ([3.0, 1.0, 15.0, 13.0, 8.0, 15.3], feu), ([0.0, 9.0, 0.0, 16.0, 10.0, 16.0], FER), ([0.0, 10.0, 0.0, 16.0, 13.0, 1.0], FER), ([0.0, 10.0, 15.0, 16.0, 13.0, 16.0], FER), ([0.0, 10.0, 1.0, 1.0, 13.0, 15.0], FER), ([15.0, 10.0, 1.0, 16.0, 13.0, 15.0], FER), ([1.0, 10.0, 1.0, 15.0, 12.0, 15.0], Soi(2))]);
        }
        MOULIN_MAIS => v.extend([([2.0, 0.0, 2.0, 14.0, 8.0, 14.0], CLAIR), ([4.0, 1.0, 14.0, 12.0, 5.0, 15.5], SOMBRE), ([3.0, 8.0, 3.0, 13.0, 10.5, 13.0], Pierre(ishi::GRANITE_GRIS)), ([3.0, 10.75, 3.0, 13.0, 13.0, 13.0], Pierre(ishi::GRANITE_GRIS)), ([5.5, 13.0, 5.5, 10.5, 16.0, 10.5], SOMBRE), ([13.0, 11.5, 7.5, 15.5, 12.5, 8.5], FER), ([14.5, 12.5, 7.5, 15.5, 16.0, 8.5], FER)]),
        FUMOIR => {
            let feu = if etat > 0 { Soi(1) } else { Soi(0) };
            v.extend(pieds(2.0, 2.0, 14.0, 14.0, 3.0, 2.0, FONTE));
            v.extend([([0.0, 3.0, 2.0, 16.0, 9.0, 14.0], FONTE), ([0.0, 9.0, 3.0, 16.0, 11.5, 13.0], FONTE), ([0.0, 11.5, 5.0, 16.0, 13.0, 11.0], FONTE), ([2.0, 4.0, 14.0, 14.0, 10.0, 14.4], feu), ([3.0, 10.5, 13.0, 13.0, 11.2, 15.0], FER), ([1.0, 13.0, 6.5, 4.0, 16.0, 9.5], FONTE)]);
        }
        FRITEUSE => {
            let feu = if etat > 0 { Soi(1) } else { Soi(0) };
            v.extend([([1.0, 0.0, 1.0, 15.0, 8.0, 15.0], Pierre(ishi::GRANITE_GRIS)), ([4.0, 1.0, 15.0, 12.0, 7.0, 15.3], feu), ([2.0, 8.0, 2.0, 14.0, 9.0, 14.0], FONTE), ([2.0, 9.0, 2.0, 14.0, 13.0, 3.0], FONTE), ([2.0, 9.0, 13.0, 14.0, 13.0, 14.0], FONTE), ([2.0, 9.0, 3.0, 3.0, 13.0, 13.0], FONTE), ([13.0, 9.0, 3.0, 14.0, 13.0, 13.0], FONTE), ([3.0, 9.0, 3.0, 13.0, 12.0, 13.0], Soi(2)), ([0.0, 11.5, 7.0, 2.0, 12.5, 9.0], FONTE), ([14.0, 11.5, 7.0, 16.0, 12.5, 9.0], FONTE)]);
        }
        SECHOIR => {
            v.extend(pieds(0.0, 1.0, 16.0, 15.0, 16.0, 1.5, CLAIR));
            v.extend([3.0f32, 8.5, 14.0].map(|y| ([0.0, y, 1.5, 16.0, y + 1.0, 2.5], SOMBRE)));
            v.extend([3.0f32, 8.5, 14.0].map(|y| ([0.0, y, 13.5, 16.0, y + 1.0, 14.5], SOMBRE)));
            v.extend([([1.5, 4.0, 2.0, 14.5, 4.5, 14.0], Soi(0)), ([1.5, 9.5, 2.0, 14.5, 10.0, 14.0], Soi(0)), ([1.0, 2.0, 8.0, 15.0, 15.0, 8.0], Soi(1))]);
        }
        MACHINE_COUDRE => v.extend([([1.0, 0.0, 4.0, 2.5, 10.0, 12.0], FONTE), ([13.5, 0.0, 4.0, 15.0, 10.0, 12.0], FONTE), ([2.5, 1.0, 5.0, 13.5, 2.0, 11.0], FONTE), ([0.0, 10.0, 2.5, 16.0, 11.5, 13.5], SOMBRE), ([3.0, 11.5, 6.0, 14.0, 12.2, 10.0], FONTE), ([11.0, 12.2, 6.5, 13.5, 16.0, 9.5], FONTE), ([4.0, 14.5, 7.0, 11.0, 16.0, 9.0], FONTE), ([4.0, 12.6, 7.3, 5.5, 14.5, 8.7], FER), ([13.5, 12.5, 6.0, 14.5, 15.5, 10.0], LAITON), ([2.0, 11.5, 10.0, 9.0, 11.9, 13.0], Laine(11))]),
        DERRICK if !haut => {
            for (x, z) in [(0.0, 0.0), (14.0, 0.0), (0.0, 14.0), (14.0, 14.0)] {
                v.push(([x, 0.0, z, x + 2.0, 8.0, z + 2.0], CLAIR));
            }
            for (x, z) in [(1.0, 1.0), (13.0, 1.0), (1.0, 13.0), (13.0, 13.0)] {
                v.push(([x, 8.0, z, x + 2.0, 16.0, z + 2.0], CLAIR));
            }
            v.extend([([0.5, 7.0, 0.5, 15.5, 8.0, 1.5], SOMBRE), ([0.5, 7.0, 14.5, 15.5, 8.0, 15.5], SOMBRE), ([0.5, 7.0, 1.5, 1.5, 8.0, 14.5], SOMBRE), ([14.5, 7.0, 1.5, 15.5, 8.0, 14.5], SOMBRE), ([7.0, 0.0, 7.0, 9.0, 16.0, 9.0], FER), ([5.0, 0.0, 5.0, 11.0, 3.0, 11.0], FONTE), ([4.0, 0.0, 12.0, 12.0, 5.0, 16.0], Soi(0))]);
        }
        DERRICK => {
            for (a, y0, y1) in [(3.0f32, 0.0f32, 7.0f32), (5.0, 7.0, 13.0)] {
                for (x, z) in [(a, a), (14.0 - a, a), (a, 14.0 - a), (14.0 - a, 14.0 - a)] {
                    v.push(([x, y0, z, x + 2.0, y1, z + 2.0], CLAIR));
                }
            }
            v.extend([([2.5, 6.0, 2.5, 13.5, 7.0, 3.5], SOMBRE), ([2.5, 6.0, 12.5, 13.5, 7.0, 13.5], SOMBRE), ([2.5, 6.0, 3.5, 3.5, 7.0, 12.5], SOMBRE), ([12.5, 6.0, 3.5, 13.5, 7.0, 12.5], SOMBRE), ([4.5, 13.0, 4.5, 11.5, 14.0, 11.5], SOMBRE), ([7.0, 0.0, 7.0, 9.0, 13.0, 9.0], FER), ([6.0, 14.0, 7.0, 10.0, 16.0, 9.0], CUIVRE)]);
        }
        // Les donjons et les rares : l'empreinte d'un pied de geant, a plat.
        EMPREINTE => v.extend([([2.0, 0.0, 0.0, 14.0, 0.3, 16.0], Soi(0)), ([5.0, 0.3, 4.0, 11.0, 0.4, 14.0], Soi(0))]),
        // Les meubles croises (O11, O12). Le telegraphe : son socle, sa clef de laiton, ses bobines de cuivre, la lampe de
        // bambou qui s'allume quand l'autre rive appelle.
        TELEGRAPHE_PORTAILS => {
            let bambou = BAMBOU;
            v.extend([([1.0, 0.0, 2.0, 15.0, 2.0, 14.0], SOMBRE), ([1.5, 2.0, 2.5, 14.5, 3.0, 13.5], bambou)]);
            v.extend([([3.0, 3.0, 8.5, 4.0, 5.0, 11.5], LAITON), ([6.0, 3.0, 8.5, 7.0, 5.0, 11.5], LAITON), ([4.5, if etat & 2 != 0 { 3.5 } else { 4.5 }, 6.0, 5.5, if etat & 2 != 0 { 4.5 } else { 5.5 }, 13.0], LAITON), ([4.0, 3.0, 12.0, 6.0, 3.5, 14.0], FONTE)]);
            v.extend([([9.0, 3.0, 8.0, 11.0, 7.0, 10.0], CUIVRE), ([12.0, 3.0, 8.0, 14.0, 7.0, 10.0], CUIVRE), ([8.5, 7.0, 7.5, 14.5, 7.75, 10.5], FER)]);
            v.extend([([7.25, 3.0, 4.0, 8.75, 12.0, 5.5], bambou), ([6.0, 12.0, 2.75, 10.0, 16.0, 6.75], Soi(etat & 1)), ([5.5, 11.5, 2.25, 10.5, 12.0, 7.25], SOMBRE)]);
        }
        // La malle jumelle : le laque rouge, les ferrures et les coins de hickory ; ouverte, son couvercle se leve.
        MALLE_JUMELLE => {
            v.extend([([1.0, 0.0, 2.0, 15.0, 9.0, 14.0], Soi(0)), ([1.0, 9.0, 2.0, 15.0, 13.0, 14.0], Soi(1))]);
            for x in [0.75f32, 13.75] {
                v.extend([([x, 0.0, 1.75, x + 1.5, 13.25, 3.25], SOMBRE), ([x, 0.0, 12.75, x + 1.5, 13.25, 14.25], SOMBRE)]);
            }
            v.extend([([3.5, 0.0, 1.8, 5.0, 13.2, 14.2], LAITON), ([11.0, 0.0, 1.8, 12.5, 13.2, 14.2], LAITON), ([7.0, 7.0, 14.0, 9.0, 10.5, 14.8], LAITON)]);
        }
        // Le shoji de verre : son cadre de sugi, ses carreaux ; ouvert, le panneau glisse contre le bord.
        SHOJI_VERRE => {
            let (s, verre) = (Bois(w::SUGI), Bloc(blocks::GLASS));
            let (x0, x1, z) = if etat & 1 != 0 { (0.0f32, 3.0f32, 9.0f32) } else { (0.0, 16.0, 7.25) };
            v.extend([([x0, 0.0, z, x0 + 1.0, 16.0, z + 1.5], s), ([x1 - 1.0, 0.0, z, x1, 16.0, z + 1.5], s)]);
            v.push(if haut { ([x0 + 1.0, 14.5, z, x1 - 1.0, 16.0, z + 1.5], s) } else { ([x0 + 1.0, 0.0, z, x1 - 1.0, 3.0, z + 1.5], s) });
            if etat & 1 == 0 {
                let (y0, y1) = if haut { (0.0, 14.5) } else { (3.0, 16.0) };
                v.extend([([1.0, y0, 8.0, 15.0, y1, 8.0], verre), ([7.5, y0, 7.5, 8.5, y1, 8.5], s)]);
                v.extend([4.0f32, 9.0].map(|k| ([1.0, y0 + k, 7.5, 15.0, y0 + k + 1.0, 8.5], s)));
            }
        }
        // Le panneau de serre : un cadre de bambou, sa vitre a plat.
        PANNEAU_SERRE => {
            let bambou = BAMBOU;
            v.extend([([0.0, 13.0, 0.0, 16.0, 16.0, 1.5], bambou), ([0.0, 13.0, 14.5, 16.0, 16.0, 16.0], bambou), ([0.0, 13.0, 1.5, 1.5, 16.0, 14.5], bambou), ([14.5, 13.0, 1.5, 16.0, 16.0, 14.5], bambou)]);
            v.extend([([7.25, 13.5, 1.5, 8.75, 15.5, 14.5], bambou), ([1.5, 14.0, 1.5, 14.5, 15.0, 14.5], Bloc(blocks::GLASS))]);
        }
        // Le vase : ses fentes comblees de turquoise.
        VASE_TURQUOISE => v.extend([([5.0, 0.0, 5.0, 11.0, 1.5, 11.0], Soi(1)), ([3.5, 1.5, 3.5, 12.5, 9.0, 12.5], Soi(0)), ([5.0, 9.0, 5.0, 11.0, 11.0, 11.0], Soi(0)), ([6.0, 11.0, 6.0, 10.0, 13.5, 10.0], Soi(1)), ([4.75, 13.5, 4.75, 11.25, 15.0, 11.25], Soi(0))]),
        // Le bain de bois : des douves de hinoki cerclees, une eau qui fume, un banc de sequoia.
        BAIN_BOIS => {
            let (h, r) = (Bois(w::HINOKI), Bois(w::SEQUOIA_COTIER));
            v.extend([([0.0, 0.0, 0.0, 16.0, 2.0, 16.0], r), ([0.0, 2.0, 0.0, 16.0, 14.0, 1.5], h), ([0.0, 2.0, 14.5, 16.0, 14.0, 16.0], h), ([0.0, 2.0, 1.5, 1.5, 14.0, 14.5], h), ([14.5, 2.0, 1.5, 16.0, 14.0, 14.5], h)]);
            v.extend([([1.5, 2.0, 1.5, 14.5, 5.0, 5.0], r), ([1.5, 10.5, 1.5, 14.5, 11.0, 14.5], Soi(0)), ([0.0, 14.0, 0.0, 16.0, 15.0, 2.0], r), ([0.0, 14.0, 14.0, 16.0, 15.0, 16.0], r), ([0.0, 14.0, 2.0, 2.0, 15.0, 14.0], r), ([14.0, 14.0, 2.0, 16.0, 15.0, 14.0], r)]);
        }
        // La lampe-tempete : la cage de fer, le papier huile, l'anse.
        LAMPE_TEMPETE => {
            v.extend([([4.5, 0.0, 4.5, 11.5, 2.0, 11.5], FONTE), ([5.5, 2.0, 5.5, 10.5, 9.0, 10.5], Soi(0)), ([4.5, 9.0, 4.5, 11.5, 10.5, 11.5], FONTE), ([6.5, 10.5, 6.5, 9.5, 12.0, 9.5], FONTE)]);
            v.extend(pieds(4.5, 4.5, 11.5, 11.5, 9.0, 0.75, FONTE));
            v.extend([([4.0, 8.0, 7.6, 4.6, 14.0, 8.4], FER), ([11.4, 8.0, 7.6, 12.0, 14.0, 8.4], FER), ([4.0, 14.0, 7.6, 12.0, 14.6, 8.4], FER)]);
        }
        // La courtepointe asanoha : contre le mur, sur sa tringle ; seize dessins.
        COURTEPOINTE => v.extend([([0.0, 0.5, 0.0, 16.0, 15.0, 0.75], Soi(etat & 15)), ([0.0, 15.0, 0.0, 16.0, 16.0, 1.0], SOMBRE)]),
        // La boite a musique : le cylindre a picots sous sa vitre, le pavillon, la manivelle.
        BOITE_MUSIQUE => {
            v.extend([([1.0, 0.0, 1.0, 15.0, 2.0, 15.0], BAMBOU), ([2.0, 2.0, 2.0, 14.0, 9.0, 14.0], Soi(0)), ([1.0, 9.0, 1.0, 15.0, 10.5, 15.0], Bois(w::ERABLE))]);
            v.extend([([3.5, 10.5, 4.0, 12.5, 11.5, 12.0], FONTE), ([4.0, 11.5, 6.0, 12.0, 14.5, 10.0], Soi(1)), ([14.0, 5.0, 7.0, 15.0, 6.0, 9.0], LAITON), ([15.0, 5.0, 8.0, 16.0, 9.0, 9.0], LAITON)]);
        }
        // La table de billes : le plateau en pente sous ses clous, les gouttieres, le lanceur.
        TABLE_BILLES => {
            v.extend(pieds(1.0, 1.0, 15.0, 15.0, 10.0, 1.5, Bois(w::ERABLE)));
            v.extend([([0.0, 10.0, 0.0, 16.0, 12.0, 16.0], Bois(w::ERABLE)), ([1.0, 12.0, 1.0, 15.0, 12.5, 15.0], Soi(0))]);
            v.extend([([0.0, 12.0, 0.0, 16.0, 14.5, 1.0], Soi(1)), ([0.0, 12.0, 1.0, 1.0, 13.5, 16.0], BAMBOU), ([15.0, 12.0, 1.0, 16.0, 13.5, 16.0], BAMBOU), ([1.0, 12.0, 15.0, 13.0, 13.0, 16.0], BAMBOU)]);
            for (x, z) in [(4.0f32, 4.0f32), (8.0, 4.0), (6.0, 6.5), (10.0, 6.5), (4.0, 9.0), (8.0, 9.0)] {
                v.push(([x, 12.5, z, x + 0.6, 13.5, z + 0.6], LAITON));
            }
        }
        // Le cerf-volant d'orage : sa bobine plantee dans le sol, le fil, la voile losange qui tire dessus.
        CERF_VOLANT if !haut => v.extend([([6.0, 0.0, 6.0, 10.0, 1.0, 10.0], SOMBRE), ([7.25, 1.0, 7.25, 8.75, 8.0, 8.75], BAMBOU), ([5.5, 4.0, 6.5, 10.5, 7.0, 9.5], Laine(0)), ([7.8, 8.0, 7.8, 8.2, 16.0, 8.2], Laine(0))]),
        CERF_VOLANT => v.extend([([7.8, 0.0, 7.8, 8.2, 5.0, 8.2], Laine(0)), ([0.0, 2.0, 8.0, 16.0, 16.0, 8.0], Soi(0)), ([7.6, 2.5, 8.0, 8.4, 16.0, 8.6], BAMBOU), ([1.0, 10.0, 8.0, 15.0, 10.6, 8.6], BAMBOU)]),
        _ => v.push(([0.0, 0.0, 0.0, 16.0, 16.0, 16.0], Soi(0))),
    }
    v
}

/// Un meuble de deux blocs de haut : sa moitie haute porte `DOOR_UPPER`.
pub fn double(b: B) -> bool {
    matches!(b, HORLOGE_HAUTE | EPOUVANTAIL | REVERBERE | SIGNAL | DERRICK | SHOJI_VERRE | CERF_VOLANT) || crate::suisse::meubles::double(b)
}

/// Le shoji de verre ouvert ; le telegraphe qui recoit, celui dont la clef est baissee ; la boite a musique qui joue.
pub const OUVERT: u8 = 4;
pub const ALLUME: u8 = 4;
pub const BAISSE: u8 = 8;

/// Un siege, et la hauteur de son assise (en blocs).
pub fn siege(b: B) -> Option<f64> {
    Some(match b {
        FAUTEUIL_BASCULE => 8.5 / 16.0,
        TABOURET => 12.0 / 16.0,
        CHAISE => 9.0 / 16.0,
        BANC => 8.0 / 16.0,
        BAIGNOIRE => 5.0 / 16.0,
        BAIN_BOIS => 5.0 / 16.0,
        _ => return crate::suisse::meubles::siege(b),
    })
}

/// Le sens d'un meuble (indice dans `signal::DIRS4`).
pub fn sens(b: B, m: u8) -> u8 {
    if machine_de(b) { crate::ro::facing(m) as u8 & 3 } else { m & 3 }
}

/// La moitie haute ? Une machine de deux blocs (le derrick) aussi la marque.
pub fn haut(b: B, m: u8) -> bool {
    double(b) && m & DOOR_UPPER != 0
}

fn etat(b: B, m: u8) -> u8 {
    if let Some(e) = crate::suisse::meubles::etat(b, m) {
        return e;
    }
    match b {
        _ if machine_de(b) => m & crate::ro::LIT,
        _ if crate::suisse::fromage::est_meule(b) => crate::suisse::fromage::etat(m),
        FESTIN => m >> 2 & 7,
        SHOJI_VERRE => m >> 2 & 1,
        TELEGRAPHE_PORTAILS | BOITE_MUSIQUE => m >> 2 & 3,
        COURTEPOINTE => m >> 2 & 15,
        _ => 0,
    }
}

fn tourne(x: &[f32; 6], d: u8) -> Box6 {
    crate::copper::facing(x.map(|v| v / 16.0), d)
}

fn tuiles(b: B, m: Mat) -> [Tile; 6] {
    match m {
        Soi(k) => [T_BLOCS + (b - BLOCS) * 16 + k as Tile; 6],
        Bois(e) => std::array::from_fn(|f| blocks::tile(w::planks(e), 0, f)),
        Laine(c) => std::array::from_fn(|f| blocks::tile(crate::dyes::wool(c), 0, f)),
        Pierre(k) => std::array::from_fn(|f| blocks::tile(ishi::block(k), 0, f)),
        Bloc(x) => std::array::from_fn(|f| blocks::tile(x, 0, f)),
    }
}

/// La tuile qui represente le meuble (ses eclats quand on le casse) : celle de sa plus grande boite.
pub fn teinte(b: B, f: usize) -> Tile {
    let v = |x: &[f32; 6]| (x[3] - x[0]) * (x[4] - x[1]) * (x[5] - x[2]);
    let t = boites_de(b, false, 0);
    let m = t.iter().max_by(|a, c| v(&a.0).total_cmp(&v(&c.0))).map_or(Soi(0), |x| x.1);
    tuiles(b, m)[f.min(5)]
}

/// Ce qu'on voit : chaque boite et ses tuiles ; une boite sans epaisseur est un dessin a plat.
pub fn parts(b: B, m: u8) -> Vec<Piece> {
    let d = sens(b, m);
    boites_de(b, haut(b, m), etat(b, m))
        .iter()
        .map(|(x, mat)| {
            let bx = tourne(x, d);
            (bx, tuiles(b, *mat), bx[0] == bx[3] || bx[2] == bx[5])
        })
        .collect()
}

/// Le meuble tenu en main et dans le sac : tourne vers soi, ses deux moities l'une sur l'autre, reduites a un bloc.
pub fn en_main(b: B) -> Vec<Piece> {
    let m = if machine_de(b) { crate::ro::meta(2, false) } else { 2 };
    let mut v = parts(b, m);
    if double(b) {
        v.extend(parts(b, m | DOOR_UPPER).into_iter().map(|(x, t, c)| ([x[0], x[1] + 1.0, x[2], x[3], x[4] + 1.0, x[5]], t, c)));
        for (x, _, _) in v.iter_mut() {
            *x = std::array::from_fn(|k| if k % 3 == 1 { x[k] / 2.0 } else { 0.25 + x[k] / 2.0 });
        }
    }
    v
}

/// Ce qui arrete les corps, et ce qu'on vise : le pave qui enferme le meuble, ou l'assise et le dossier d'un siege.
pub fn boites(b: B, m: u8, collide: bool) -> Vec<Box6> {
    let d = sens(b, m);
    if collide && crate::suisse::meubles::mince(b) {
        return vec![];
    }
    if collide && matches!(b, BASE_BASEBALL | ROUE_CHARIOT | GIROUETTE | EMPREINTE | COURTEPOINTE | CERF_VOLANT) {
        return vec![];
    }
    let v: Vec<[f32; 6]> = match b {
        FAUTEUIL_BASCULE => vec![[2.0, 0.0, 1.0, 14.0, 8.5, 15.0], [2.0, 8.5, 2.5, 14.0, 16.0, 4.0]],
        CHAISE => vec![[3.0, 0.0, 3.0, 13.0, 9.0, 13.0], [3.0, 9.0, 3.0, 13.0, 16.0, 4.5]],
        BANC => vec![[0.0, 0.0, 4.0, 16.0, 8.0, 12.0], [0.0, 8.0, 3.0, 16.0, 15.0, 5.0]],
        BAIGNOIRE if collide => vec![[1.0, 0.0, 0.5, 15.0, 4.5, 15.5], [1.0, 4.5, 0.5, 2.5, 12.0, 15.5], [13.5, 4.5, 0.5, 15.0, 12.0, 15.5], [2.5, 4.5, 0.5, 13.5, 12.0, 2.0], [2.5, 4.5, 14.0, 13.5, 12.0, 15.5]],
        PIANO => vec![[0.0, 0.0, 2.0, 16.0, 16.0, 10.0], [0.0, 0.0, 10.0, 16.0, 9.75, 16.0]],
        BAIN_BOIS if collide => vec![[0.0, 0.0, 0.0, 16.0, 5.0, 16.0], [0.0, 5.0, 0.0, 16.0, 15.0, 2.0], [0.0, 5.0, 14.0, 16.0, 15.0, 16.0], [0.0, 5.0, 2.0, 2.0, 15.0, 14.0], [14.0, 5.0, 2.0, 16.0, 15.0, 14.0]],
        PANNEAU_SERRE => vec![[0.0, 13.0, 0.0, 16.0, 16.0, 16.0]],
        COURTEPOINTE => vec![[0.0, 0.0, 0.0, 16.0, 16.0, 1.0]],
        ROUE_CHARIOT => vec![[0.0, 0.0, 7.0, 16.0, 16.0, 9.0]],
        DERRICK | SECHOIR => vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]],
        _ => {
            let t = boites_de(b, haut(b, m), etat(b, m));
            vec![t.iter().fold([16.0f32, 16.0, 16.0, 0.0, 0.0, 0.0], |a, (x, _)| [a[0].min(x[0]), a[1].min(x[1]), a[2].min(x[2]), a[3].max(x[3]), a[4].max(x[4]), a[5].max(x[5])])]
        }
    };
    v.iter().map(|x| tourne(x, d)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque meuble et chaque machine a ses boites, qui tiennent dans leur bloc dans les quatre sens, et chacune de
    /// leurs textures est annoncee dans la table.
    #[test]
    fn chaque_meuble_tient_dans_son_bloc() {
        let mut n = 0;
        for b in (BLOCS..BLOCS_END).filter(|b| meuble_de(*b)) {
            n += 1;
            let f = neuf(b).unwrap();
            for m in 0..64u8 {
                let v = parts(b, m);
                assert!(v.len() > 1 || b == BASE_BASEBALL, "{} n'a pas de boites", f.mot);
                for (x, t, _) in &v {
                    assert!((0..3).all(|k| x[k] >= 0.0 && x[k + 3] <= 1.0 && x[k] <= x[k + 3]), "{} deborde : {x:?}", f.mot);
                    let a_lui = T_BLOCS + (b - BLOCS) * 16;
                    assert!(t[0] < a_lui || t[0] >= a_lui + 16 || t[0] - a_lui < f.textures as Tile, "{} : texture {}", f.mot, t[0] - a_lui);
                }
                assert!(!boites(b, m, false).is_empty());
            }
        }
        assert!(n >= 30, "{n}");
    }
}

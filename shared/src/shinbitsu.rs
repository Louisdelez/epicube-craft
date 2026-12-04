//! Le shinbitsu, le coffre des kami (le coffre de l'Ender de Minecraft 26.3 : EnderChestBlock,
//! PlayerEnderChestContainer) : un coffre d'obsidienne cercle de jade. Ses 27 cases sont a chaque joueur : les memes
//! dans tous les shinbitsu du monde, de Yomi et du Zenith ; ce qu'on y range ne se perd pas a la mort.
//! - 22,5 de durete, 600 de resistance, lumiere 7, a la pioche (de bois au moins) ; il rend huit obsidiennes, lui-meme
//!   au Toucher de soie ; les poussoirs ne le deplacent pas.
//! - Il ne s'ouvre pas sous un bloc plein ; ni la tremie ni la balance onmyo n'y touchent ; l'ouvrir sous les yeux
//!   des inoshishi-bito les fache.
//! - Huit obsidiennes autour d'une perle d'esprit (l'oeil de Ryujin viendra avec les forteresses, E7).
//! - Meta : celle d'un tansu seul (`kura::meta`), son regard.
use crate::blocks::B;

/// Le shinbitsu.
pub const SHINBITSU: B = crate::sasayaki::END;
/// Fin (exclue) de la famille.
pub const END: B = SHINBITSU + 1;
/// Ses cases.
pub const SLOTS: usize = 27;

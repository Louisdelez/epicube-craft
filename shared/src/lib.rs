//! Code partage entre le client et le serveur d'Epicube Craft.
pub mod account;
pub mod blocks;
pub mod nettaigyo;
pub mod panda;
pub mod chunk;
pub mod commands;
pub mod copper;
pub mod craft;
pub mod dyes;
pub mod flowers;
pub mod effects;
pub mod gamerules;
pub mod gen;
pub mod fuki;
pub mod haigoke;
pub mod hirugi;
pub mod kodama;
pub mod kakao;
pub mod saru;
pub mod ishi;
pub mod kura;
pub mod ro;
pub mod ishikiri;
pub mod kendai;
pub mod kajiba;
pub mod shodana;
pub mod soshi;
pub mod jubako;
pub mod dokuro;
pub mod toro;
pub mod sasayaki;
pub mod hanabi;
pub mod shakujo;
pub mod shinbitsu;
pub mod hotaru;
pub mod ench;
pub mod items;
pub mod iomochi;
pub mod kinoko;
pub mod kusa;
pub mod kanban;
pub mod mobs;
pub mod mods;
pub mod mushi;
pub mod nobori;
pub mod orb;
pub mod path;
pub mod potion;
pub mod physics;
pub mod props;
pub mod proto;
pub mod rules;
pub mod script;
pub mod seed;
pub mod signal;
pub mod structures;
pub mod tana;
pub mod trade;
pub mod trees;
pub mod bonsho;
pub mod toride;
pub mod onigashima;
pub mod ryujin;
pub mod tsuta;
pub mod umigame;
pub mod util;
pub mod voice;
pub mod woods;

/// Port par defaut du serveur.
pub const DEFAULT_PORT: u16 = 25600;
/// Duree d'un jour complet, en secondes.
pub const DAY_SECONDS: f64 = 600.0;
/// Bordure du monde, comme dans Minecraft : on ne va pas au-dela de cette coordonnee, en X comme en Z.
/// Le monde fait donc pres de 60 millions de blocs de cote.
pub const WORLD_BORDER: f64 = 29_999_984.0;
/// Ticks serveur par seconde.
pub const TPS: u32 = 20;

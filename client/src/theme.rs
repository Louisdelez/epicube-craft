//! Les couleurs de toute l'interface : des surfaces bleu nuit, un bleu vif pour ce qui est choisi, un jaune pour la seule action que l'on
//! attend de cet ecran. Rien d'autre n'a de couleur, sauf ce qui va bien (vert) ou mal (rouge).
pub type Coul = [f32; 4];

const fn g(v: u32) -> Coul {
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0]
}
/// La meme couleur, a moitie transparente.
pub const fn voile(c: Coul, a: f32) -> Coul {
    [c[0], c[1], c[2], a]
}

/// Du plus profond au plus clair.
pub const NUIT: Coul = g(0x0b0f18);
pub const CREUX: Coul = g(0x0a0e16);
pub const BORD: Coul = g(0x070a10);
pub const FOND: Coul = g(0x121824);
pub const PANNEAU: Coul = g(0x1a2232);
pub const TITRE: Coul = g(0x202a3d);
pub const BOUTON: Coul = g(0x27324a);
pub const FILET: Coul = g(0x33415c);
pub const SURVOL: Coul = g(0x354462);
pub const TEXTE: Coul = g(0xf2f5fa);
pub const DOUX: Coul = g(0xa8b3c7);
pub const PALE: Coul = g(0x6d7a92);
/// Ce qui est choisi.
pub const BLEU: Coul = g(0x2f8df5);
pub const NUANCE: Coul = g(0x1c4780);
/// L'action que l'on attend, et le texte pose dessus.
pub const JAUNE: Coul = g(0xffd23c);
pub const JAUNE_VIF: Coul = g(0xffe178);
pub const ENCRE: Coul = g(0x161204);
pub const VERT: Coul = g(0x3fcf8e);
pub const ORANGE: Coul = g(0xf0963c);
pub const ROUGE: Coul = g(0xe8574c);

/// La largeur de la barre de droite (points de l'interface).
pub const BARRE: f32 = 176.0;

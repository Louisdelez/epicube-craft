//! G107 : le signalement d'un joueur (AbuseReportScreen, ReportReason de Minecraft 26.3) : depuis les interactions
//! sociales (P), on choisit un joueur, puis un motif ; le signalement part aux gardiens du serveur (ses opérateurs et
//! son journal `signalements.txt`) avec les derniers messages du joueur signalé, comme Minecraft joint les messages
//! choisis au signalement qu'il envoie. Un signalement par minute au plus.

/// Les motifs, dans l'ordre de Minecraft (ReportReason), au thème près.
pub const REASONS: [&str; 10] = [
    "Propos haineux",
    "Harcèlement ou intimidation",
    "Menace de faire du mal",
    "Diffamation, usurpation ou fausses informations",
    "Automutilation ou suicide",
    "Alcool, tabac ou drogues",
    "Contenu sexuel non consenti",
    "Exploitation ou abus d'enfants",
    "Terrorisme ou extrémisme violent",
    "Autre",
];

/// Les messages du joueur signalé joints au signalement : les derniers.
pub const EVIDENCE: usize = 10;

/// L'attente entre deux signalements d'un même joueur, en secondes.
pub const COOLDOWN: u64 = 60;

/// Le motif d'un numéro (« Autre » au-delà).
pub fn reason(k: u8) -> &'static str {
    REASONS[(k as usize).min(REASONS.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_reasons() {
        assert_eq!(reason(0), "Propos haineux");
        assert_eq!(reason(200), "Autre");
        assert_eq!(REASONS.len(), 10);
    }
}

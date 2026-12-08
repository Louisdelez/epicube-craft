//! G111 : le chat signe de Minecraft (PlayerChatMessage, SignedMessageBody, SignedMessageLink, ChatTrustLevel), sous
//! le sceau (shuin) de la cle de session.
//!
//! Le service de comptes inscrit la cle publique de session du joueur dans son jeton, comme Mojang certifie la cle de
//! profil. Chaque message d'un joueur part signe de la cle privee de session : son compte, sa session, son rang dans
//! la session, l'heure, un sel et le texte. Le serveur verifie la signature (sinon il renvoie le joueur), refuse un
//! rang qui recule, et relaie la signature telle quelle ; chaque client la verifie avec la cle du jeton de l'auteur,
//! que le serveur lui a transmis et dont il verifie lui-meme la signature du service. Un message sans signature
//! valable, ou recu plus de sept minutes apres son ecriture, est « non sur » ; signe mais montre autrement qu'il ne
//! fut ecrit, « modifie ». L'option « Seulement le chat signe » cache les messages non surs.
use crate::account::Id;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// PlayerChatMessage.MESSAGE_EXPIRES_AFTER_SERVER : cinq minutes ; le client en laisse deux de plus.
pub const EXPIRES_SERVER: u64 = 5 * 60 * 1000;
pub const EXPIRES_CLIENT: u64 = EXPIRES_SERVER + 2 * 60 * 1000;

/// ChatTrustLevel, et l'erreur de validation : sur (sans marque), non sur, modifie, erreur.
pub const SECURE: u8 = 0;
pub const NOT_SECURE: u8 = 1;
pub const MODIFIED: u8 = 2;
pub const ERROR: u8 = 3;

/// GuiMessageTag : la couleur de la barre au bord de la ligne (rien pour un message sur).
pub const COLORS: [u32; 4] = [0, 0xD0D0D0, 0x606060, 0xFF5555];

/// Ce que dit la bulle de la barre.
pub const LABELS: [&str; 4] = ["", "Message non sûr", "Modifié par le serveur", "Erreur de chat"];

/// Le texte tel que le serveur le garde : sans caracteres de controle ni signe des couleurs, borne, sans blancs
/// autour. Le client signe ce texte-la : le serveur n'a rien a y changer.
pub fn clean(text: &str) -> String {
    let kept: String = text.chars().filter(|c| !c.is_control() && *c != '§').take(crate::commands::MAX_LEN).collect();
    kept.trim().to_string()
}

/// Le corps signe : l'auteur (son compte), sa session (sa cle publique), le rang du message dans la session, l'heure
/// (millisecondes depuis 1970), le sel et le texte.
pub fn body(sender: &Id, session: &[u8; 32], index: u32, time: u64, salt: u64, text: &str) -> Vec<u8> {
    let mut b = b"epicube-chat\0".to_vec();
    b.extend_from_slice(sender);
    b.extend_from_slice(session);
    b.extend_from_slice(&index.to_be_bytes());
    b.extend_from_slice(&time.to_be_bytes());
    b.extend_from_slice(&salt.to_be_bytes());
    b.extend_from_slice(&(text.len() as u32).to_be_bytes());
    b.extend_from_slice(text.as_bytes());
    b
}

pub fn sign(secret: &[u8; 32], body: &[u8]) -> Vec<u8> {
    SigningKey::from_bytes(secret).sign(body).to_bytes().to_vec()
}

pub fn check(session: &[u8; 32], body: &[u8], sig: &[u8]) -> bool {
    let (Ok(key), Ok(sig)) = (VerifyingKey::from_bytes(session), <[u8; 64]>::try_from(sig)) else { return false };
    key.verify_strict(body, &Signature::from_bytes(&sig)).is_ok()
}

/// Millisecondes depuis 1970.
pub fn now_ms() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// ChatTrustLevel.evaluate : sans signature valable, ou expire pour le client, non sur ; signe, mais la ligne montree
/// ne contient plus le texte signe, modifie ; sinon sur.
pub fn trust(valid: bool, time: u64, now: u64, signed: &str, shown: &str) -> u8 {
    if !valid || now > time.saturating_add(EXPIRES_CLIENT) {
        NOT_SECURE
    } else if !crate::texte::strip(shown).contains(signed) {
        MODIFIED
    } else {
        SECURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_chat_like_minecraft() {
        let secret = [7u8; 32];
        let session = crate::account::public_of(&secret);
        let me: Id = [1; 16];
        let text = clean("  bonjour\u{7}§c tout le monde  ");
        assert_eq!(text, "bonjourc tout le monde");
        let b = body(&me, &session, 3, 1_000_000, 42, &text);
        let sig = sign(&secret, &b);
        assert!(check(&session, &b, &sig));
        // Un mot change, un autre rang, une autre heure, un autre auteur : la signature ne tient plus.
        assert!(!check(&session, &body(&me, &session, 3, 1_000_000, 42, "bonjour tout le monde"), &sig));
        assert!(!check(&session, &body(&me, &session, 4, 1_000_000, 42, &text), &sig));
        assert!(!check(&session, &body(&me, &session, 3, 1_000_001, 42, &text), &sig));
        assert!(!check(&session, &body(&[2; 16], &session, 3, 1_000_000, 42, &text), &sig));
        assert!(!check(&crate::account::public_of(&[8; 32]), &b, &sig));
        assert!(!check(&session, &b, &sig[..63]));
        // Le niveau de confiance.
        let line = format!("<§aHana§r> {text}");
        assert_eq!(trust(true, 1_000_000, 1_000_000 + EXPIRES_CLIENT, &text, &line), SECURE);
        assert_eq!(trust(true, 1_000_000, 1_000_001 + EXPIRES_CLIENT, &text, &line), NOT_SECURE);
        assert_eq!(trust(false, 1_000_000, 1_000_000, &text, &line), NOT_SECURE);
        assert_eq!(trust(true, 1_000_000, 1_000_000, &text, "<Hana> bonsoir"), MODIFIED);
        assert_eq!((EXPIRES_SERVER, EXPIRES_CLIENT), (300_000, 420_000));
        assert_eq!(COLORS, [0, 13684944, 6316128, 16733525]);
    }
}

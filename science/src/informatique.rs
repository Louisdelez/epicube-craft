//! L'informatique : des puces que l'on dessine en ecrivant ce que chaque fil vaut, que la gravure change en vrais transistors, et qui
//! vivent battement apres battement. Un ordinateur n'est rien de plus : des registres, des portes, et un programme dans une memoire.
//!
//! - `masque` : le langage des dessins ;
//! - `puce` : ce qu'un dessin devient : des fils, des operations, des registres, des memoires, des broches ;
//! - `portes` : les vraies portes, leurs transistors et leur retard ;
//! - `procede` : ce que la finesse du trait donne : tension, vitesse, aire, rendement ;
//! - `assembleur` : des mots aux bits, pour n'importe quel jeu d'instructions ;
//! - `plume` : un petit langage, traduit en instructions ;
//! - `montage` : une puce dans sa piece : ses broches, sa vitre ;
//! - `moteur` : des puces reliees, qui battent.
pub mod assembleur;
pub mod exemples;
pub mod masque;
pub mod montage;
pub mod moteur;
pub mod paquet;
pub mod plume;
pub mod portes;
pub mod procede;
pub mod puce;

use std::sync::{Arc, Mutex};

/// Ce que devient ce texte, grave a cette finesse ; ou ce qui ne va pas. Les derniers dessins se retiennent : l'atelier et chaque piece posee
/// redemandent les memes.
pub fn graver(g: &crate::plan::Gravure, pr: procede::Procede) -> Result<Arc<moteur::Dessin>, String> {
    type Fait = Result<Arc<moteur::Dessin>, String>;
    static FAITS: Mutex<Vec<(u64, Fait)>> = Mutex::new(Vec::new());
    let mut o = [g.circuit.as_bytes(), &[0], g.programme.as_bytes(), &[pr.verre as u8]].concat();
    o.extend(pr.trait_.to_le_bytes());
    let cle = crate::plan::cle_de(&o);
    if let Some(d) = FAITS.lock().unwrap().iter().find(|x| x.0 == cle) {
        return d.1.clone();
    }
    let fait: Fait = (|| {
        let mots = if masque::veut_programme(&g.circuit) { programme(&g.programme).map_err(|e| format!("Programme, {e}"))?.mots } else { Vec::new() };
        let puce = masque::lire(&g.circuit, &mots).map_err(|e| format!("Circuit, {e}"))?;
        Ok(Arc::new(moteur::Dessin::neuf(puce, pr)))
    })();
    let mut l = FAITS.lock().unwrap();
    if l.len() >= 48 {
        l.drain(..16);
    }
    l.push((cle, fait.clone()));
    fait
}

/// Les mots d'une memoire morte, d'apres le texte d'un programme : son premier mot dit sa langue. `plume`, ou l'assembleur sinon.
pub fn programme(texte: &str) -> Result<assembleur::Objet, masque::Erreur> {
    let debut = texte.trim_start();
    if debut.lines().next().is_some_and(|l| masque::nu(l.trim()) == "plume") {
        // La ligne se vide sans disparaitre : les numeros des autres ne bougent pas.
        return plume::traduire(&texte.replacen(debut.lines().next().unwrap(), "", 1), exemples::jeu());
    }
    assembleur::traduire(texte, exemples::jeu())
}

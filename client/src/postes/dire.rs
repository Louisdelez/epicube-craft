//! Ce que l'on lit d'une chose quand on s'y arrete : son nom, ce qu'elle porte, ce qu'elle vaut.
use shared::items::{self, Stack};
use std::collections::HashMap;

/// Ce qu'il faut savoir du jeu pour tout dire d'une chose.
#[derive(Clone, Copy)]
pub struct Lecture<'a> {
    /// Les titres et les auteurs des livres deja vus.
    pub titres: &'a HashMap<u64, (String, String)>,
    /// F3 + H : son usure et son numero.
    pub avance: bool,
    /// Ce qu'une extension y ajoute.
    pub plus: &'a [String],
}

/// Ses lignes, son nom d'abord ; vide, elle ne dit rien d'elle.
pub fn lignes(st: &Stack, l: Lecture) -> Vec<String> {
    let mut tip: Vec<String> = Vec::new();
    match shared::potion::of(st) {
        // Une fiole : son remede, et chaque effet avec sa duree (un quart pour la brume, un
        // huitieme pour une ya enduite).
        Some(p) => {
            tip.push(shared::potion::name(st.id, p));
            let div = match st.id {
                items::LINGERING_POTION => 4,
                items::TIPPED_ARROW => 8,
                _ => 1,
            };
            for e in shared::potion::divided(p, div) {
                let d = &shared::effects::DEFS[e.kind as usize];
                let lvl = if e.amp > 0 { format!(" {}", shared::ench::roman(e.amp + 1)) } else { String::new() };
                if d.instant {
                    tip.push(format!("  {}{lvl}", d.name));
                } else {
                    let secs = e.ticks / 20;
                    tip.push(format!("  {}{lvl} ({}:{:02})", d.name, secs / 60, secs % 60));
                }
            }
            if p == shared::potion::MUNDANE || p == shared::potion::THICK || p == shared::potion::AWKWARD || p == shared::potion::WATER {
                tip.push("  Sans effet".to_string());
            }
        }
        // Un seau de nettaigyo : sa robe.
        None if st.id == items::NETTAIGYO_BUCKET && st.art > 0 => {
            tip.push(items::label(st));
            tip.push(format!("  {}", shared::nettaigyo::describe((st.art - 1) as u16)));
        }
        // Un horagai : son air.
        None if st.id == items::HORAGAI => {
            tip.push(items::label(st));
            tip.push(format!("  {}", items::HORAGAI_TUNES[(st.art as usize).min(7)]));
        }
        // Un soshi : son titre, son auteur et sa generation.
        None if st.id == items::WRITTEN_BOOK => {
            let key = shared::soshi::content(st.art);
            match l.titres.get(&key) {
                Some((title, author)) => {
                    tip.push(title.clone());
                    tip.push(format!("  par {author}"));
                }
                None => tip.push(items::label(st)),
            }
            tip.push(format!("  {}", shared::soshi::GENERATIONS[shared::soshi::generation(st.art) as usize]));
        }
        // Un ezu dessine : son echelle, s'il est fige (comme l'info-bulle d'une carte).
        None if st.id == items::EZU => {
            tip.push(items::label(st));
            if let Some((scale, locked, lieu)) = crate::ezu::info(st.art as u32) {
                tip.push(format!("  Échelle 1:{} ({scale}/4)", 1 << scale));
                if let Some([la, lo]) = lieu {
                    tip.push(format!("  {}", shared::planete::globe::ecrit(la, lo)));
                }
                if locked {
                    tip.push("  Figé".to_string());
                }
            }
        }
        None => tip.push(crate::kinchaku::label(st)),
    }
    // G7 : le nom donne a l'enclume prend la place du nom de son genre ; une bourse dit ce qu'elle tient.
    if let (Some(n), Some(line)) = (crate::kinchaku::given(st), tip.get_mut(0)) {
        *line = n;
    }
    tip.extend(crate::kinchaku::lines(st, None));
    tip.extend(crate::kinchaku::box_lines(st));
    tip.extend(crate::kinchaku::matiere_lines(st));
    // Sa vraie taille : c'est elle qui dit ou il se range.
    tip.push(format!("  {}", shared::taille::dite(st)));
    // Les jumeaux (telegraphe, malle) disent de quelle paire ils sont ; le bento, ce qu'il y reste.
    if matches!(st.id, shared::apport::TELEGRAPHE_PORTAILS | shared::apport::MALLE_JUMELLE) && st.art != 0 {
        tip.push(crate::redire(shared::usa::dits::dit("  Paire n° {}", &[&st.art.to_string()])));
    }
    if st.id == shared::apport::BENTO_VOYAGEUR {
        tip.push(crate::redire(shared::usa::dits::dit("  Repas restants : {}", &[&(3 - st.art.min(2)).to_string()])));
    }
    // G99 : les composants libres de l'objet, et ceux qu'il cache de son info-bulle (tooltip_display).
    let rights = crate::kinchaku::rights(st).unwrap_or_default();
    if !rights.hides("enchantments") {
        tip.extend(st.ench.list().into_iter().map(|(e, l)| format!("  {}", shared::ench::label(e, l))));
    }
    // Un gabarit maki-e, une piece garnie : a quoi il sert, son motif et sa matiere.
    tip.extend(shared::makie::lines(st).into_iter().map(|l| format!("  {l}")));
    // Le cuir teint le dit (DyedItemColor : « Dyed »).
    if shared::somekawa::color(st).is_some() && !rights.hides("dyed_color") {
        tip.push("  Teint".to_string());
    }
    // Une fusee ou une etoile de hanabi : sa duree de vol, ses etoiles.
    tip.extend(shared::hanabi::lines(st).into_iter().map(|l| format!("  {l}")));
    // Un dokyu bande : son trait.
    if let Some((bolt, n)) = items::dokyu_loaded(st) {
        tip.push(format!("  Bandé : {}{}", items::label(&bolt).to_lowercase(), if n > 1 { " ×3" } else { "" }));
    }
    // Une graine : ou elle aime pousser.
    tip.extend(shared::usa::cultures::conseil(st.id).map(|c| format!("  {c}")));
    // Une banniere, ou le bouclier qu'elle pare : ses motifs, du premier tisse au dernier.
    if shared::nobori::banner(st.id).is_some() || st.id == items::SHIELD {
        tip.extend(shared::nobori::lines(st.art).into_iter().map(|line| format!("  {line}")));
    }
    // G99 : le lore (violet), puis les modificateurs d'attributs par place : ceux de l'objet, ou les siens
    // propres (ItemAttributeModifiers.addToTooltip).
    if !rights.hides("lore") {
        tip.extend(rights.lore.iter().map(|l| format!("§5{l}")));
    }
    if !rights.hides("attribute_modifiers") {
        let list = if rights.attributes.is_empty() { shared::aventure::default_attrs(st.id) } else { rights.attributes.clone() };
        tip.extend(shared::aventure::attr_lines(&list));
    }
    // G16 : F3 + H : l'usure et l'identifiant de l'objet (advancedItemTooltips).
    if l.avance {
        let max = items::max_dur(st.id);
        if max > 0 {
            tip.push(format!("Durabilité : {} / {max}", st.dur));
        }
        let key = items::place_block(st.id).and_then(shared::props::key).map(str::to_string).unwrap_or_else(|| shared::commands::plain(&items::name(st.id)).replace(' ', "_"));
        tip.push(format!("epicube:{key} (n° {})", st.id));
    }
    // Les lignes des extensions (`OnTooltip`).
    tip.extend(l.plus.iter().cloned());
    // Une info-bulle cachee toute entiere ne se montre pas.
    if rights.hide_tooltip {
        tip.clear();
    }
    tip
}

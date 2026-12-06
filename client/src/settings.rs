//! Parametres du joueur, conserves dans le fichier epicube-craft.cfg.
use std::fs;

const FILE: &str = "epicube-craft.cfg";
const OLD_FILE: &str = "voxterra.cfg";

#[derive(Clone, PartialEq)]
pub struct Settings {
    /// Distance de vue en chunks.
    pub view: i32,
    /// Champ de vision vertical, en degres.
    pub fov: f32,
    /// Sensibilite de la souris (1 = normale).
    pub sens: f32,
    /// Taille de l'interface : 0 = automatique, sinon le facteur.
    pub gui: u32,
    pub vsync: bool,
    pub fullscreen: bool,
    pub clouds: bool,
    /// Balancement de la camera en marchant.
    pub bobbing: bool,
    /// Contours a l'encre autour des formes.
    pub ink: bool,
    /// Ouvre la partie solo aux autres machines du reseau.
    pub lan: bool,
    /// Resolution d'affichage : 0 = automatique (celle de l'ecran, divisee par sa densite), sinon 50, 75 ou 100 %.
    pub res: u32,
    /// macOS : dessiner aussi l'interface en basse resolution, que le systeme agrandit. Plus rapide,
    /// mais le texte et l'interface sont faits de plus gros pixels.
    pub lowres: bool,
    /// Images par seconde au plus ; 0 = sans limite.
    pub fps_max: u32,
    /// Micro : 0 = coupe, 1 = appuyer sur V pour parler, 2 = declenchement par la voix, 3 = ouvert en permanence.
    pub mic: u8,
    /// Niveau sonore a partir duquel la voix declenche la transmission (mode 2).
    pub mic_gate: f32,
    pub vol_voice: f32,
    /// Volumes de 0 a 1 : general, musique, ambiance, et les sept categories de bruitages (`audio::CATS`).
    pub vol_master: f32,
    pub vol_music: f32,
    pub vol_cats: [f32; 7],
    pub vol_ambience: f32,
    /// Les sous-titres des sons ; la frequence de la musique (0 ordinaire, 1 frequente, 2 continue) ; l'annonce du
    /// morceau (0 jamais, 1 au menu de pause, 2 au menu et en jeu).
    pub subtitles: bool,
    pub music_freq: u8,
    pub music_toast: u8,
    pub name: String,
    pub address: String,
    /// Touches du jeu.
    pub controls: crate::controls::Controls,
    /// Luminosite (le gamma de Minecraft) : 0 sombre, 1 lumineux.
    pub brightness: f32,
    /// Particules : 0 toutes, 1 reduites, 2 minimales.
    pub particles: u8,
    /// La souris inversee de haut en bas ; le saut automatique ; accroupi et course qu'on enclenche d'un appui.
    pub invert_y: bool,
    pub auto_jump: bool,
    pub toggle_sneak: bool,
    pub toggle_sprint: bool,
    /// Accessibilite : force des distorsions (nausee, porte), des effets sur le champ de vision, de l'inclinaison au
    /// coup recu, de la pulsation de l'obscurite ; les eclairs sans eclat ; l'opacite du fond des textes.
    pub distortion: f32,
    pub fov_effects: f32,
    pub damage_tilt: f32,
    pub darkness_pulse: f32,
    pub hide_lightning: bool,
    pub text_bg: f32,
    /// Indicateur d'attaque : 0 sous le viseur, 1 a cote de la barre rapide, 2 aucun.
    pub attack_indicator: u8,
    /// Contour du bloc vise a fort contraste.
    pub outline: bool,
    /// G16 : pause quand la fenetre perd le focus (F3 + P) ; infobulles avancees (F3 + H) ; souris inversee de gauche a
    /// droite ; fenetre du double appui pour courir, en ticks (0 a 10, 7 par defaut) ; infos de debogage reduites ;
    /// attaquer et utiliser a bascule ; limite d'images quand on ne joue plus ; duree des notifications (facteur).
    pub pause_focus: bool,
    pub adv_tips: bool,
    pub invert_x: bool,
    pub sprint_window: u8,
    pub reduced_info: bool,
    pub toggle_attack: bool,
    pub toggle_use: bool,
    pub idle_afk: bool,
    pub toast_time: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            view: 12,
            fov: 70.0,
            sens: 1.0,
            gui: 0,
            vsync: true,
            fullscreen: false,
            clouds: true,
            bobbing: true,
            ink: true,
            lan: false,
            res: 0,
            lowres: true,
            fps_max: 0,
            mic: 0,
            mic_gate: 0.02,
            vol_voice: 1.0,
            vol_master: 1.0,
            vol_music: 1.0,
            vol_cats: [1.0; 7],
            subtitles: false,
            music_freq: 0,
            music_toast: 2,
            vol_ambience: 1.0,
            name: "Joueur".to_string(),
            address: "127.0.0.1".to_string(),
            controls: Default::default(),
            brightness: 0.5,
            particles: 0,
            invert_y: false,
            auto_jump: false,
            toggle_sneak: false,
            toggle_sprint: false,
            distortion: 1.0,
            fov_effects: 1.0,
            damage_tilt: 1.0,
            darkness_pulse: 1.0,
            hide_lightning: false,
            text_bg: 0.5,
            attack_indicator: 0,
            outline: false,
            pause_focus: true,
            adv_tips: false,
            invert_x: false,
            sprint_window: 7,
            reduced_info: false,
            toggle_attack: false,
            toggle_use: false,
            idle_afk: true,
            toast_time: 1.0,
        }
    }
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        // Le fichier portait l'ancien nom du jeu : on le reprend tel quel.
        if !std::path::Path::new(FILE).exists() && std::path::Path::new(OLD_FILE).exists() {
            let _ = fs::rename(OLD_FILE, FILE);
        }
        let Some(text) = crate::plat::load(FILE).and_then(|b| String::from_utf8(b).ok()) else { return s };
        let mut keys_version = 1;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let flag = v == "1" || v == "true";
            match k {
                "vue" => s.view = v.parse().unwrap_or(s.view).clamp(2, 32),
                "champ" => s.fov = v.parse().unwrap_or(s.fov).clamp(30.0, 110.0),
                "sensibilite" => s.sens = v.parse().unwrap_or(s.sens).clamp(0.0, 2.0),
                "luminosite" => s.brightness = v.parse().unwrap_or(s.brightness).clamp(0.0, 1.0),
                "particules" => s.particles = v.parse().unwrap_or(0).min(2),
                "souris_inversee" => s.invert_y = flag,
                "saut_auto" => s.auto_jump = flag,
                "accroupi_bascule" => s.toggle_sneak = flag,
                "course_bascule" => s.toggle_sprint = flag,
                "distorsion" => s.distortion = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "effets_champ" => s.fov_effects = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "inclinaison" => s.damage_tilt = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "pulsation" => s.darkness_pulse = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "eclairs_masques" => s.hide_lightning = flag,
                "fond_texte" => s.text_bg = v.parse().unwrap_or(0.5f32).clamp(0.0, 1.0),
                "indicateur" => s.attack_indicator = v.parse().unwrap_or(0).min(2),
                "contour_contraste" => s.outline = flag,
                "pause_focus" => s.pause_focus = flag,
                "infobulles_avancees" => s.adv_tips = flag,
                "souris_inversee_x" => s.invert_x = flag,
                "fenetre_course" => s.sprint_window = v.parse().unwrap_or(7u8).min(10),
                "infos_reduites" => s.reduced_info = flag,
                "attaque_bascule" => s.toggle_attack = flag,
                "utiliser_bascule" => s.toggle_use = flag,
                "images_inactivite" => s.idle_afk = flag,
                "duree_notifications" => s.toast_time = v.parse().unwrap_or(1.0f32).clamp(0.5, 10.0),
                "interface" => s.gui = v.parse().unwrap_or(0).min(4),
                "vsync" => s.vsync = flag,
                "plein_ecran" => s.fullscreen = flag,
                "nuages" => s.clouds = flag,
                "balancement" => s.bobbing = flag,
                "contours" => s.ink = flag,
                "reseau_local" => s.lan = flag,
                "resolution" => s.res = v.parse().ok().filter(|r| [0, 50, 75, 100].contains(r)).unwrap_or(0),
                "interface_basse_resolution" => s.lowres = flag,
                "images_max" => s.fps_max = v.parse().unwrap_or(0).min(1000),
                "micro" => s.mic = v.parse().unwrap_or(0).min(3),
                "seuil_micro" => s.mic_gate = v.parse().unwrap_or(s.mic_gate).clamp(0.002, 0.2),
                "voix" => s.vol_voice = v.parse().unwrap_or(s.vol_voice).clamp(0.0, 1.0),
                "volume" => s.vol_master = v.parse().unwrap_or(s.vol_master).clamp(0.0, 1.0),
                "musique" => s.vol_music = v.parse().unwrap_or(s.vol_music).clamp(0.0, 1.0),
                // L'ancien reglage unique des bruitages vaut pour toutes les categories.
                "bruitages" => s.vol_cats = [v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0); 7],
                k if crate::audio::CATS.iter().any(|c| c.1 == k) => {
                    let i = crate::audio::CATS.iter().position(|c| c.1 == k).unwrap_or(0);
                    s.vol_cats[i] = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0);
                }
                "sous_titres" => s.subtitles = flag,
                "frequence_musique" => s.music_freq = v.parse().unwrap_or(0).min(2),
                "annonce_musique" => s.music_toast = v.parse().unwrap_or(2).min(2),
                "ambiance" => s.vol_ambience = v.parse().unwrap_or(s.vol_ambience).clamp(0.0, 1.0),
                "pseudo" if !v.is_empty() => s.name = v.chars().take(16).collect(),
                "adresse" if !v.is_empty() => s.address = v.chars().take(40).collect(),
                "touches_version" => keys_version = v.parse().unwrap_or(1),
                _ => {
                    s.controls.parse(k, v);
                }
            }
        }
        s.controls.upgrade(keys_version);
        s
    }

    pub fn save(&self) {
        let text = format!(
            "vue={}\nchamp={}\nsensibilite={}\ninterface={}\nvsync={}\nplein_ecran={}\nnuages={}\nbalancement={}\ncontours={}\nreseau_local={}\nresolution={}\ninterface_basse_resolution={}\nimages_max={}\nmicro={}\nseuil_micro={}\nvoix={}\nvolume={}\nmusique={}\nambiance={}\npseudo={}\nadresse={}\n",
            self.view,
            self.fov,
            self.sens,
            self.gui,
            self.vsync as u8,
            self.fullscreen as u8,
            self.clouds as u8,
            self.bobbing as u8,
            self.ink as u8,
            self.lan as u8,
            self.res,
            self.lowres as u8,
            self.fps_max,
            self.mic,
            self.mic_gate,
            self.vol_voice,
            self.vol_master,
            self.vol_music,
            self.vol_ambience,
            self.name,
            self.address
        );
        let text = text
            + &format!(
                "luminosite={}\nparticules={}\nsouris_inversee={}\nsaut_auto={}\naccroupi_bascule={}\ncourse_bascule={}\ndistorsion={}\neffets_champ={}\ninclinaison={}\npulsation={}\neclairs_masques={}\nfond_texte={}\nindicateur={}\ncontour_contraste={}\n",
                self.brightness,
                self.particles,
                self.invert_y as u8,
                self.auto_jump as u8,
                self.toggle_sneak as u8,
                self.toggle_sprint as u8,
                self.distortion,
                self.fov_effects,
                self.damage_tilt,
                self.darkness_pulse,
                self.hide_lightning as u8,
                self.text_bg,
                self.attack_indicator,
                self.outline as u8
            )
            + &format!("sous_titres={}\nfrequence_musique={}\nannonce_musique={}\n", self.subtitles as u8, self.music_freq, self.music_toast)
            + &format!(
                "pause_focus={}\ninfobulles_avancees={}\nsouris_inversee_x={}\nfenetre_course={}\ninfos_reduites={}\nattaque_bascule={}\nutiliser_bascule={}\nimages_inactivite={}\nduree_notifications={}\n",
                self.pause_focus as u8,
                self.adv_tips as u8,
                self.invert_x as u8,
                self.sprint_window,
                self.reduced_info as u8,
                self.toggle_attack as u8,
                self.toggle_use as u8,
                self.idle_afk as u8,
                self.toast_time
            )
            + &crate::audio::CATS.iter().zip(self.vol_cats).map(|(c, v)| format!("{}={v}\n", c.1)).collect::<String>()
            + &self.controls.to_text();
        if let Err(e) = crate::plat::store(FILE, text.as_bytes()) {
            eprintln!("Parametres non enregistres : {e}");
        }
    }

    /// Part de la resolution de la fenetre a dessiner, pour un ecran de densite `density`.
    pub fn res_scale(&self, density: f64) -> f32 {
        match self.res {
            // Automatique : les pixels « logiques » de l'ecran, ceux que dessine toute application ordinaire.
            0 => (1.0 / density.max(1.0)) as f32,
            r => r as f32 / 100.0,
        }
    }

    pub fn volumes(&self) -> crate::audio::Volumes {
        crate::audio::Volumes {
            voice: self.vol_voice,
            master: self.vol_master,
            cats: self.vol_cats,
            ambience: self.vol_ambience,
            music: self.vol_music,
            subtitles: self.subtitles,
            music_freq: self.music_freq,
        }
    }

    /// Facteur d'echelle de l'interface pour un ecran de `w` x `h` pixels. Sur un ecran etroit (une fenetre
    /// de navigateur, un telephone), c'est la largeur qui decide : les menus doivent y tenir.
    pub fn fit(&self, w: f32, h: f32) -> f32 {
        self.scale(h.min(w * 9.0 / 16.0))
    }

    /// Facteur d'echelle de l'interface pour une fenetre de hauteur `h`.
    pub fn scale(&self, h: f32) -> f32 {
        if self.gui == 0 {
            (h / 360.0).floor().max(1.0)
        } else {
            (self.gui as f32).min((h / 240.0).floor().max(1.0))
        }
    }
}

//! Parametres du joueur, conserves dans le fichier epicube-craft.cfg.
use std::fs;

pub const FILE: &str = "epicube-craft.cfg";
const OLD_FILE: &str = "voxterra.cfg";

#[derive(Clone, PartialEq)]
pub struct Settings {
    /// Distance de vue en chunks.
    pub view: i32,
    /// n° 45 : le terrain lointain, en chunks (0 : sans) ; au-dela de `view`, des tuiles simplifiees.
    pub far_view: i32,
    /// Champ de vision vertical, en degres.
    pub fov: f32,
    /// Sensibilite de la souris (1 = normale).
    pub sens: f32,
    /// Taille de l'interface : 0 = automatique, sinon le facteur.
    pub gui: u32,
    pub vsync: bool,
    pub fullscreen: bool,
    /// G34 : la definition du plein ecran, parmi celles de l'ecran (-1 : l'actuelle, sans changer de mode).
    pub fs_mode: i32,
    pub clouds: bool,
    /// G29 : nuages rapides (a plat) plutot que detailles ; et leur distance, en chunks (2 a 128).
    pub cloud_fast: bool,
    pub cloud_dist: i32,
    /// G29 : le lissage de la lumiere, et le rayon du melange des biomes (0 a 7).
    pub smooth_light: bool,
    pub biome_blend: u8,
    /// Balancement de la camera en marchant.
    pub bobbing: bool,
    /// Contours a l'encre autour des formes.
    pub ink: bool,
    /// Resolution d'affichage : 0 = automatique (celle de l'ecran, divisee par sa densite), 1 = dynamique (n° 70 :
    /// l'automatique, reduite par pas de 5 % quand les images tardent), sinon 50, 75 ou 100 %.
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
    /// G104 : l'audio directionnel (rendu binaural).
    pub directional: bool,
    /// G32 : l'etape du tutoriel des premiers pas (0 se deplacer, 1 trouver un arbre, 2 l'abattre, 3 ouvrir
    /// l'inventaire, 4 fabriquer des planches, 5 fini), gardee comme `tutorialStep` dans Minecraft.
    pub tutorial: u8,
    pub name: String,
    pub address: String,
    /// Touches du jeu.
    pub controls: crate::controls::Controls,
    /// Les boutons de la manette (page « Manette » des controles) et la force de ses vibrations, de 0 a 1.
    pub pad: crate::pad::Binds,
    pub vibrations: f32,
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
    /// Vague 6 : enregistrer chaque partie pour la revoir (l'ecran « Relectures »).
    pub record: bool,
    pub adv_tips: bool,
    pub invert_x: bool,
    pub sprint_window: u8,
    pub reduced_info: bool,
    pub toggle_attack: bool,
    pub toggle_use: bool,
    pub idle_afk: bool,
    pub toast_time: f32,
    /// G21 : le narrateur (0 coupe, 1 tout, 2 le chat, 3 le systeme) et son raccourci Ctrl + B ; la langue (0 le
    /// francais, 1 l'anglais, voir `langue`) ; les options du chat de Minecraft (visibilite 0 montre, 1 commandes
    /// seulement, 2 cache ; couleurs ; liens et leur confirmation ; opacite, taille, interligne, delai en secondes,
    /// largeur et hauteurs en part de leur course ; noms masques ; chat signe seulement ; brouillon garde) ; la
    /// distance de simulation ; les ombres et la distance des entites ; mipmaps (0 a 4), filtrage (0 aucun, 1 RGSS,
    /// 2 anisotrope) et anisotropie (2^n) ; le fondu des chunks (s) ; feuilles decoupees ; transparence amelioree ;
    /// la sortie du son (vide : celle du systeme) ; la molette (sensibilite, defilement discret) ; Ctrl + clic =
    /// clic droit ; l'onglet des objets d'operateur ; le contraste eleve ; le flou des menus (0 a 10) ; la lueur des
    /// enchantements (vitesse, force) ; le titre (vitesse du panorama, logo monochrome, phrases masquees) ; tourner
    /// avec le chariot.
    pub narrator: u8,
    pub narrator_hotkey: bool,
    pub lang: u8,
    pub chat_shown: u8,
    pub chat_colors: bool,
    pub chat_links: bool,
    pub chat_link_prompt: bool,
    pub chat_opacity: f32,
    pub chat_scale: f32,
    pub chat_spacing: f32,
    pub chat_delay: f32,
    pub chat_width: f32,
    pub chat_focused: f32,
    pub chat_unfocused: f32,
    pub hide_matched: bool,
    pub secure_only: bool,
    pub chat_drafts: bool,
    pub sim_distance: i32,
    pub entity_shadows: bool,
    pub entity_distance: f32,
    pub mipmaps: u8,
    pub filtering: u8,
    pub aniso: u8,
    pub chunk_fade: f32,
    pub cutout_leaves: bool,
    /// Les faces entre deux feuilles decoupees (`mesh::LEAVES_*`) : toutes, cachees, creux.
    pub leaf_faces: u8,
    /// n° 120 : le tick des creatures sur plusieurs fils (`server::partage` : non, auto, oui).
    pub tick_shared: u8,
    pub improved_transparency: bool,
    /// n° 71 : l'anticrenelage FXAA de la passe finale (non par defaut : le pixel art reste net).
    pub fxaa: bool,
    /// n° 72 : l'anticrenelage MSAA 4 x du terrain (les aretes des blocs ; les textures restent nettes).
    pub msaa: bool,
    /// n° 76 de l'audit Horizon : le rythme des images sous une limite : efficace (on dort toute l'attente, les images
    /// tombent sur une grille fixe) ou precis (on dort, puis on attend activement la fin, comme Minecraft).
    pub precise_pacing: bool,
    /// n° 77 : le mode batterie : 60 images par seconde en partie (30 dans les menus et fenetre au second plan), la
    /// moitie des fils de travail.
    pub battery: bool,
    pub sound_device: String,
    pub wheel_sens: f32,
    pub discrete_scroll: bool,
    pub ctrl_click: bool,
    pub op_tab: bool,
    pub high_contrast: bool,
    pub menu_blur: u8,
    pub glint_speed: f32,
    pub glint_strength: f32,
    pub panorama_speed: f32,
    /// La mini-carte : montree ou non, sa portee (64, 128 ou 256 blocs), le lieu et les coordonnees dessous.
    pub minicarte: bool,
    pub minicarte_portee: u8,
    pub minicarte_lieu: bool,
    pub rotate_cart: bool,
    /// G75 : « Police Unicode forcée » : tout le texte avec la police japonaise (l'ASCII en demi-chasse).
    pub unicode_font: bool,
    /// Vague 6 des extensions (C18) : la taille des captures F2 (`shashin::SIZES` : l'ecran, 2x, 4x, 8K, 16K) et
    /// les captures sans l'interface (ni barre, ni main, ni menu, comme F1).
    pub shot_size: u8,
    pub shot_bare: bool,
    /// Les extensions que le joueur a allumees ou eteintes (voir `extensions`) ; une extension absente garde son
    /// etat d'origine.
    pub extensions: std::collections::BTreeMap<String, bool>,
    /// Les reglages des extensions (la roue a cote de l'interrupteur), par « id.reglage » ; un reglage absent garde sa
    /// valeur d'origine (voir `extensions::params`).
    pub ext_opts: std::collections::BTreeMap<String, f32>,
    /// Textures : la resolution des blocs (0 = 16, 1 = 32, 2 = 64, 3 = 128 ; voir `texres`), les variantes des blocs,
    /// le relief des blocs, les ombres des coins et la force des aplats de lumiere (0 a 1).
    pub tex_res: u8,
    pub variants: bool,
    pub relief: f32,
    pub corner_shadows: f32,
    pub light_steps: f32,
    /// Les packs de ressources allumes, du plus prioritaire au moins prioritaire (voir `packs`).
    pub packs: Vec<String>,
    /// Le relief : 0 simple (la lumiere seule), 1 profond (les textures se creusent, vues de biais), 2 profond avec
    /// ses ombres (les bosses ombrent les creux). Ordinateur seulement au-dela de 0.
    pub relief_mode: u8,
    /// Les aretes des blocs adoucies, comme biseautees (0 a 1).
    pub bevel: f32,
    /// Des touffes d'herbe en volume sur les blocs d'herbe.
    pub tufts: bool,
    /// Les vitres et les shoji voisins se raccordent : un seul grand panneau.
    pub connected_glass: bool,
    /// L'eau : 0 simple, 1 vagues et reflets du ciel et du soleil, 2 sa vraie optique (le fond au travers, bleui par l'epaisseur, les
    /// rives et le ciel renvoyes).
    pub water: u8,
    /// Les ombres du soleil : 0 aucune, 1 fines, 2 tres fines (ordinateur).
    pub sun_shadows: u8,
    /// Le halo autour des lumieres (lave, lanternes, torches...), de 0 a 1 (ordinateur).
    pub bloom: f32,
    /// Les rayons du soleil a travers les feuillages et les reliefs (ordinateur).
    pub god_rays: bool,
    /// Les nuages en volume, a la place des nuages en cases (ordinateur).
    pub vol_clouds: bool,
    /// L'ambiance de chaque contree : chaude au desert, fraiche dans la neige, vive dans la jungle...
    pub grading: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            view: 12,
            far_view: if cfg!(any(target_os = "windows", target_os = "macos", target_os = "linux")) { 64 } else { 0 },
            fov: 70.0,
            sens: 1.0,
            gui: 0,
            vsync: true,
            fullscreen: false,
            fs_mode: -1,
            clouds: true,
            cloud_fast: false,
            cloud_dist: 128,
            smooth_light: true,
            biome_blend: 2,
            bobbing: true,
            ink: false,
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
            music_toast: 0,
            directional: false,
            tutorial: 0,
            vol_ambience: 1.0,
            name: "Joueur".to_string(),
            address: "127.0.0.1".to_string(),
            controls: Default::default(),
            pad: Default::default(),
            vibrations: 1.0,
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
            record: false,
            adv_tips: false,
            invert_x: false,
            sprint_window: 7,
            reduced_info: false,
            toggle_attack: false,
            toggle_use: false,
            idle_afk: true,
            toast_time: 1.0,
            narrator: 0,
            narrator_hotkey: true,
            lang: 0,
            chat_shown: 0,
            chat_colors: true,
            chat_links: true,
            chat_link_prompt: true,
            chat_opacity: 1.0,
            chat_scale: 1.0,
            chat_spacing: 0.0,
            chat_delay: 0.0,
            chat_width: 1.0,
            chat_focused: 1.0,
            chat_unfocused: 0.4375,
            hide_matched: true,
            secure_only: false,
            chat_drafts: false,
            sim_distance: 12,
            entity_shadows: true,
            entity_distance: 1.0,
            mipmaps: 4,
            filtering: 0,
            aniso: 2,
            chunk_fade: 0.75,
            cutout_leaves: true,
            leaf_faces: crate::mesh::LEAVES_HOLLOW,
            tick_shared: server::partage::NON,
            improved_transparency: false,
            fxaa: false,
            msaa: false,
            precise_pacing: false,
            battery: false,
            sound_device: String::new(),
            wheel_sens: 1.0,
            discrete_scroll: false,
            ctrl_click: true,
            op_tab: false,
            high_contrast: false,
            menu_blur: 5,
            glint_speed: 0.5,
            glint_strength: 0.75,
            panorama_speed: 1.0,
            minicarte: true,
            minicarte_portee: 0,
            minicarte_lieu: true,
            rotate_cart: false,
            unicode_font: false,
            shot_size: 0,
            shot_bare: false,
            extensions: Default::default(),
            ext_opts: Default::default(),
            tex_res: crate::texres::DEFAULT,
            variants: true,
            relief: 0.0,
            corner_shadows: 0.6,
            light_steps: 0.0,
            packs: Vec::new(),
            relief_mode: 0,
            bevel: 0.0,
            tufts: false,
            connected_glass: true,
            water: 2,
            sun_shadows: 0,
            bloom: 0.0,
            god_rays: false,
            vol_clouds: true,
            grading: false,
        }
    }
}

/// G33 : les preregages graphiques de Minecraft 26.3 (GraphicsPreset) : rapide, detaille, fabuleux.
pub const PRESETS: [&str; 4] = ["rapide", "détaillé", "fabuleux", "personnalisé"];

impl Settings {
    /// G33 : les reglages d'un prereglage (0 rapide, 1 detaille, 2 fabuleux), comme GraphicsPreset.apply.
    pub fn apply_preset(&mut self, p: u8) {
        let (blend, view, sim, ao, fast, parts, mips, shadows, ent, blur, cloud, cutout, transp, aniso, filt) = match p {
            0 => (1, 8, 6, false, true, 1, 2, false, 0.75, 2, 32, false, false, 1, 0),
            1 => (2, 16, 12, true, false, 0, 4, true, 1.0, 5, 64, true, false, 1, 1),
            _ => (2, 32, 12, true, false, 0, 4, true, 1.25, 5, 128, true, true, 2, 2),
        };
        self.biome_blend = blend;
        self.view = view;
        self.sim_distance = sim;
        self.smooth_light = ao;
        self.clouds = true;
        self.cloud_fast = fast;
        self.particles = parts;
        self.mipmaps = mips;
        self.entity_shadows = shadows;
        self.entity_distance = ent;
        self.menu_blur = blur;
        self.cloud_dist = cloud;
        self.cutout_leaves = cutout;
        self.improved_transparency = transp;
        self.aniso = aniso;
        self.filtering = filt;
        // Le relief, les ombres du soleil, l'eau, la lumiere et les nuages.
        {
            // Rapide et detaille : des blocs nets (rapide, les nuages a plat et l'eau simple) ; fabuleux : tous les effets.
            let (relief, shadows, water, bloom, rays, vol, tufts) = match p {
                0 | 1 => (0, 0, p * 2, 0.0, false, p == 1, false),
                _ => (2, 2, 2, 0.6, true, true, true),
            };
            self.relief_mode = relief;
            self.relief = if relief > 0 { 0.6 } else { 0.0 };
            self.sun_shadows = shadows;
            self.water = water;
            self.bloom = bloom;
            self.god_rays = rays;
            self.vol_clouds = vol;
            self.tufts = tufts;
        }
    }

    /// G33 : le prereglage que suivent les reglages, 3 (personnalise) si aucun.
    pub fn preset(&self) -> u8 {
        (0..3).find(|p| {
            let mut s = self.clone();
            s.apply_preset(*p);
            s == *self
        }).unwrap_or(3)
    }

    pub fn load() -> Settings {
        let mut s = Settings::default();
        // Le fichier portait l'ancien nom du jeu : on le reprend tel quel.
        if !std::path::Path::new(FILE).exists() && std::path::Path::new(OLD_FILE).exists() {
            let _ = fs::rename(OLD_FILE, FILE);
        }
        let Some(text) = crate::plat::load(FILE).and_then(|b| String::from_utf8(b).ok()) else { return s };
        let mut keys_version = 1;
        let mut look_version = 1;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let flag = v == "1" || v == "true";
            match k {
                "vue" => s.view = v.parse().unwrap_or(s.view).clamp(2, 128),
                "terrain_lointain" => s.far_view = v.parse().unwrap_or(s.far_view).clamp(0, crate::lointain::MAX_CHUNKS as i32),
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
                "enregistrer_parties" => s.record = flag,
                "infobulles_avancees" => s.adv_tips = flag,
                "souris_inversee_x" => s.invert_x = flag,
                "fenetre_course" => s.sprint_window = v.parse().unwrap_or(7u8).min(10),
                "infos_reduites" => s.reduced_info = flag,
                "attaque_bascule" => s.toggle_attack = flag,
                "utiliser_bascule" => s.toggle_use = flag,
                "images_inactivite" => s.idle_afk = flag,
                "duree_notifications" => s.toast_time = v.parse().unwrap_or(1.0f32).clamp(0.5, 10.0),
                "narrateur" => s.narrator = v.parse().unwrap_or(0u8).min(3),
                "raccourci_narrateur" => s.narrator_hotkey = flag,
                "langue" => s.lang = crate::langue::of_code(v).unwrap_or(0),
                "chat_visible" => s.chat_shown = v.parse().unwrap_or(0u8).min(2),
                "chat_couleurs" => s.chat_colors = flag,
                "chat_liens" => s.chat_links = flag,
                "chat_liens_confirmer" => s.chat_link_prompt = flag,
                "chat_opacite" => s.chat_opacity = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "chat_taille" => s.chat_scale = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "chat_interligne" => s.chat_spacing = v.parse().unwrap_or(0.0f32).clamp(0.0, 1.0),
                "chat_delai" => s.chat_delay = v.parse().unwrap_or(0.0f32).clamp(0.0, 6.0),
                "chat_largeur" => s.chat_width = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "chat_hauteur_ouvert" => s.chat_focused = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "chat_hauteur_ferme" => s.chat_unfocused = v.parse().unwrap_or(0.4375f32).clamp(0.0, 1.0),
                "noms_masques" => s.hide_matched = flag,
                "chat_signe" => s.secure_only = flag,
                "chat_brouillon" => s.chat_drafts = flag,
                "simulation" => s.sim_distance = v.parse().unwrap_or(12i32).clamp(5, 32),
                "ombres" => s.entity_shadows = flag,
                "distance_entites" => s.entity_distance = v.parse().unwrap_or(1.0f32).clamp(0.5, 5.0),
                "mipmaps" => s.mipmaps = v.parse().unwrap_or(4u8).min(4),
                "filtrage" => s.filtering = v.parse().unwrap_or(0u8).min(2),
                "anisotropie" => s.aniso = v.parse().unwrap_or(2u8).clamp(1, 3),
                "fondu_chunks" => s.chunk_fade = v.parse().unwrap_or(0.75f32).clamp(0.0, 2.0),
                "feuilles_decoupees" => s.cutout_leaves = flag,
                "faces_feuilles" => s.leaf_faces = v.parse().unwrap_or(crate::mesh::LEAVES_HOLLOW).min(2),
                "tick_partage" => s.tick_shared = v.parse().unwrap_or(server::partage::NON).min(2),
                "transparence_amelioree" => s.improved_transparency = flag,
                "anticrenelage" => s.fxaa = flag,
                "msaa" => s.msaa = flag,
                "rythme_images" => s.precise_pacing = v == "precis",
                "mode_batterie" => s.battery = flag,
                "sortie_son" => s.sound_device = v.chars().take(80).collect(),
                "molette" => s.wheel_sens = v.parse().unwrap_or(1.0f32).clamp(0.01, 10.0),
                "molette_discrete" => s.discrete_scroll = flag,
                "ctrl_clic" => s.ctrl_click = flag,
                "onglet_operateur" => s.op_tab = flag,
                "contraste_eleve" => s.high_contrast = flag,
                "flou_menus" => s.menu_blur = v.parse().unwrap_or(5u8).min(10),
                "lueur_vitesse" => s.glint_speed = v.parse().unwrap_or(0.5f32).clamp(0.0, 1.0),
                "lueur_force" => s.glint_strength = v.parse().unwrap_or(0.75f32).clamp(0.0, 1.0),
                "vitesse_panorama" => s.panorama_speed = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                "minicarte" => s.minicarte = flag,
                "minicarte_portee" => s.minicarte_portee = v.parse().unwrap_or(0u8).min(2),
                "minicarte_lieu" => s.minicarte_lieu = flag,
                "tourner_chariot" => s.rotate_cart = flag,
                "police_unicode" => s.unicode_font = flag,
                "taille_captures" => s.shot_size = v.parse().unwrap_or(0u8).min(crate::shashin::SIZES.len() as u8 - 1),
                "captures_sans_interface" => s.shot_bare = flag,
                "interface" => s.gui = v.parse().unwrap_or(0).min(4),
                "vsync" => s.vsync = flag,
                "plein_ecran" => s.fullscreen = flag,
                "nuages" => s.clouds = flag,
                "balancement" => s.bobbing = flag,
                "contours" => s.ink = flag,
                "resolution" => s.res = v.parse().ok().filter(|r| [0, 1, 50, 75, 100].contains(r)).unwrap_or(0),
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
                "audio_directionnel" => s.directional = flag,
                "frequence_musique" => s.music_freq = v.parse().unwrap_or(0).min(2),
                "annonce_musique" => s.music_toast = v.parse().unwrap_or(0).min(2),
                "nuages_rapides" => s.cloud_fast = flag,
                "tutoriel" => s.tutorial = v.parse().unwrap_or(5u8).min(5),
                "mode_plein_ecran" => s.fs_mode = v.parse().unwrap_or(-1i32).max(-1),
                "distance_nuages" => s.cloud_dist = v.parse().unwrap_or(128i32).clamp(2, 128),
                "lumiere_lissee" => s.smooth_light = flag,
                "melange_biomes" => s.biome_blend = v.parse().unwrap_or(2u8).min(7),
                "ambiance" => s.vol_ambience = v.parse().unwrap_or(s.vol_ambience).clamp(0.0, 1.0),
                "pseudo" if !v.is_empty() => s.name = v.chars().take(16).collect(),
                "adresse" if !v.is_empty() => s.address = v.chars().take(40).collect(),
                "touches_version" => keys_version = v.parse().unwrap_or(1),
                "rendu_version" => look_version = v.parse().unwrap_or(1),
                "textures_resolution" => s.tex_res = v.parse().unwrap_or(crate::texres::DEFAULT).min(3),
                "variantes_blocs" => s.variants = flag,
                "relief_blocs" => s.relief = v.parse().unwrap_or(s.relief).clamp(0.0, 1.0),
                "ombres_coins" => s.corner_shadows = v.parse().unwrap_or(s.corner_shadows).clamp(0.0, 1.0),
                "aplats_lumiere" => s.light_steps = v.parse().unwrap_or(s.light_steps).clamp(0.0, 1.0),
                "packs" => s.packs = v.split(',').filter(|id| shared::mods::valid_id(id)).map(str::to_string).collect(),
                "relief_profond" => s.relief_mode = v.parse().unwrap_or(s.relief_mode).min(2),
                "aretes_adoucies" => s.bevel = v.parse().unwrap_or(s.bevel).clamp(0.0, 1.0),
                "touffes_herbe" => s.tufts = flag,
                "vitres_raccordees" => s.connected_glass = flag,
                "eau" => s.water = v.parse().unwrap_or(s.water).min(2),
                "ombres_soleil" => s.sun_shadows = v.parse().unwrap_or(s.sun_shadows).min(2),
                "halo" => s.bloom = v.parse().unwrap_or(s.bloom).clamp(0.0, 1.0),
                "rayons_soleil" => s.god_rays = flag,
                "nuages_volume" => s.vol_clouds = flag,
                "ambiance_contrees" => s.grading = flag,
                "vibrations" => s.vibrations = v.parse().unwrap_or(1.0f32).clamp(0.0, 1.0),
                k if k.starts_with("manette_") => {
                    s.pad.parse(k, v);
                }
                k if k.starts_with("reglage_") => {
                    if let (Some((id, key)), Ok(x)) = (k["reglage_".len()..].split_once('.'), v.parse::<f32>()) {
                        if shared::mods::valid_id(id) && !key.is_empty() && key.bytes().all(|c| c.is_ascii_lowercase()) && x.is_finite() {
                            s.ext_opts.insert(format!("{id}.{key}"), x);
                        }
                    }
                }
                k if k.starts_with("extension_") => {
                    let id = &k["extension_".len()..];
                    if shared::mods::valid_id(id) {
                        s.extensions.insert(id.to_string(), flag);
                    }
                }
                _ => {
                    s.controls.parse(k, v);
                }
            }
        }
        s.controls.upgrade(keys_version);
        // Le rendu change de style (des blocs nets, comme les jeux de blocs, sans relief ni contours) : les reglages
        // d'aspect reprennent une fois leur valeur par defaut. Les effets restent a choisir dans Parametres > Textures.
        if look_version < 2 {
            let d = Settings::default();
            (s.ink, s.light_steps, s.relief, s.relief_mode, s.bevel, s.tufts) = (d.ink, d.light_steps, d.relief, d.relief_mode, d.bevel, d.tufts);
            (s.water, s.sun_shadows, s.bloom, s.god_rays, s.grading) = (d.water, d.sun_shadows, d.bloom, d.god_rays, d.grading);
        }
        // Les nuages sont des nuages : en volume, plus en grappes de boules. Et l'eau est de l'eau.
        if look_version < 3 && !s.cloud_fast {
            (s.vol_clouds, s.water) = (true, 2);
        }
        s
    }

    pub fn save(&self) {
        if let Err(e) = crate::plat::store(FILE, self.text().as_bytes()) {
            eprintln!("Parametres non enregistres : {e}");
        }
    }

    /// G108 : les reglages tels qu'ils sont ecrits (le fichier d'options que joint l'archive de F3 + L).
    pub fn text(&self) -> String {
        let text = format!(
            "vue={}\nchamp={}\nsensibilite={}\ninterface={}\nvsync={}\nplein_ecran={}\nnuages={}\nbalancement={}\ncontours={}\nresolution={}\ninterface_basse_resolution={}\nimages_max={}\nmicro={}\nseuil_micro={}\nvoix={}\nvolume={}\nmusique={}\nambiance={}\npseudo={}\nadresse={}\n",
            self.view,
            self.fov,
            self.sens,
            self.gui,
            self.vsync as u8,
            self.fullscreen as u8,
            self.clouds as u8,
            self.bobbing as u8,
            self.ink as u8,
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
            + &format!("sous_titres={}\nfrequence_musique={}\nannonce_musique={}\naudio_directionnel={}\n", self.subtitles as u8, self.music_freq, self.music_toast, self.directional as u8)
            + &format!("mode_plein_ecran={}\n", self.fs_mode)
            + &format!("nuages_rapides={}\ndistance_nuages={}\nlumiere_lissee={}\nmelange_biomes={}\ntutoriel={}\n", self.cloud_fast as u8, self.cloud_dist, self.smooth_light as u8, self.biome_blend, self.tutorial)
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
            + &format!("narrateur={}\nraccourci_narrateur={}\nlangue={}\nchat_visible={}\nchat_couleurs={}\nchat_liens={}\nchat_liens_confirmer={}\nchat_opacite={}\nchat_taille={}\nchat_interligne={}\nchat_delai={}\nchat_largeur={}\nchat_hauteur_ouvert={}\nchat_hauteur_ferme={}\nnoms_masques={}\nchat_signe={}\nchat_brouillon={}\nsimulation={}\nombres={}\ndistance_entites={}\nmipmaps={}\nfiltrage={}\nanisotropie={}\nfondu_chunks={}\nfeuilles_decoupees={}\nfaces_feuilles={}\ntick_partage={}\ntransparence_amelioree={}\nsortie_son={}\nmolette={}\nmolette_discrete={}\nctrl_clic={}\nonglet_operateur={}\ncontraste_eleve={}\nflou_menus={}\nlueur_vitesse={}\nlueur_force={}\nvitesse_panorama={}\nminicarte={}\nminicarte_portee={}\nminicarte_lieu={}\ntourner_chariot={}\npolice_unicode={}\n", self.narrator, self.narrator_hotkey as u8, crate::langue::LANGS[self.lang as usize].0, self.chat_shown, self.chat_colors as u8, self.chat_links as u8, self.chat_link_prompt as u8, self.chat_opacity, self.chat_scale, self.chat_spacing, self.chat_delay, self.chat_width, self.chat_focused, self.chat_unfocused, self.hide_matched as u8, self.secure_only as u8, self.chat_drafts as u8, self.sim_distance, self.entity_shadows as u8, self.entity_distance, self.mipmaps, self.filtering, self.aniso, self.chunk_fade, self.cutout_leaves as u8, self.leaf_faces, self.tick_shared, self.improved_transparency as u8, self.sound_device, self.wheel_sens, self.discrete_scroll as u8, self.ctrl_click as u8, self.op_tab as u8, self.high_contrast as u8, self.menu_blur, self.glint_speed, self.glint_strength, self.panorama_speed, self.minicarte as u8, self.minicarte_portee, self.minicarte_lieu as u8, self.rotate_cart as u8, self.unicode_font as u8)
            + &format!("terrain_lointain={}\nanticrenelage={}\nmsaa={}\n", self.far_view, self.fxaa as u8, self.msaa as u8)
            + &format!("taille_captures={}\ncaptures_sans_interface={}\n", self.shot_size, self.shot_bare as u8)
            + &format!("rythme_images={}\nmode_batterie={}\n", if self.precise_pacing { "precis" } else { "efficace" }, self.battery as u8)
            + &format!("enregistrer_parties={}\n", self.record as u8)
            + "rendu_version=3\n"
            + &format!("textures_resolution={}\nvariantes_blocs={}\nrelief_blocs={}\nombres_coins={}\naplats_lumiere={}\npacks={}\n", self.tex_res, self.variants as u8, self.relief, self.corner_shadows, self.light_steps, self.packs.join(","))
            + &format!(
                "relief_profond={}\naretes_adoucies={}\ntouffes_herbe={}\nvitres_raccordees={}\neau={}\nombres_soleil={}\nhalo={}\nrayons_soleil={}\nnuages_volume={}\nambiance_contrees={}\n",
                self.relief_mode, self.bevel, self.tufts as u8, self.connected_glass as u8, self.water, self.sun_shadows, self.bloom, self.god_rays as u8, self.vol_clouds as u8, self.grading as u8
            )
            + &self.extensions.iter().map(|(id, on)| format!("extension_{id}={}\n", *on as u8)).collect::<String>()
            + &self.ext_opts.iter().map(|(k, v)| format!("reglage_{k}={v}\n")).collect::<String>()
            + &crate::audio::CATS.iter().zip(self.vol_cats).map(|(c, v)| format!("{}={v}\n", c.1)).collect::<String>()
            + &format!("vibrations={}\n", self.vibrations)
            + &self.pad.to_text()
            + &self.controls.to_text();
        text
    }

    /// Part de la resolution de la fenetre a dessiner, pour un ecran de densite `density`.
    pub fn res_scale(&self, density: f64) -> f32 {
        match self.res {
            // Automatique : les pixels « logiques » de l'ecran, ceux que dessine toute application ordinaire.
            0 | 1 => (1.0 / density.max(1.0)) as f32,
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
            directional: self.directional,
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

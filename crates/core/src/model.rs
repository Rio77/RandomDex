use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Franchise {
    Pokemon,
    Digimon,
    YuGiOh,
    Medabots,
    MonsterHunter,
}

impl Franchise {
    pub const ALL: [Franchise; 5] = [
        Franchise::Pokemon,
        Franchise::Digimon,
        Franchise::YuGiOh,
        Franchise::Medabots,
        Franchise::MonsterHunter,
    ];

    pub fn slug(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "pokemon",
            Franchise::Digimon => "digimon",
            Franchise::YuGiOh => "yugioh",
            Franchise::Medabots => "medabots",
            Franchise::MonsterHunter => "monster_hunter",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "Pokémon",
            Franchise::Digimon => "Digimon",
            Franchise::YuGiOh => "Yu-Gi-Oh!",
            Franchise::Medabots => "Medabots",
            Franchise::MonsterHunter => "Monster Hunter",
        }
    }

    pub fn short_badge(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "PKMN",
            Franchise::Digimon => "DIGI",
            Franchise::YuGiOh => "YGO",
            Franchise::Medabots => "MEDA",
            Franchise::MonsterHunter => "MH",
        }
    }

    pub fn accent_color(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "#facc15",
            Franchise::Digimon => "#38bdf8",
            Franchise::YuGiOh => "#c084fc",
            Franchise::Medabots => "#fb923c",
            Franchise::MonsterHunter => "#34d399",
        }
    }

    pub fn secondary_color(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "#ef4444",
            Franchise::Digimon => "#2563eb",
            Franchise::YuGiOh => "#7c3aed",
            Franchise::Medabots => "#ea580c",
            Franchise::MonsterHunter => "#059669",
        }
    }

    pub fn data_file(&self) -> &'static str {
        match self {
            Franchise::Pokemon => "data/pokemon.json",
            Franchise::Digimon => "data/digimon.json",
            Franchise::YuGiOh => "data/yugioh.json",
            Franchise::Medabots => "data/medabots.json",
            Franchise::MonsterHunter => "data/monster_hunter.json",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvoRef {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_es: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_kind: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldBadge {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GalleryImage {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FranchiseDetails {
    Pokemon {
        national_id: u32,
        generation: u8,
        is_alt_form: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        abilities: Vec<String>,
        stats: [u16; 6],
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        evolutions: Vec<EvoRef>,
    },
    Digimon {
        #[serde(skip_serializing_if = "Option::is_none")]
        level: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        attribute: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        digi_type: Option<String>,
        #[serde(default)]
        x_antibody: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fields: Vec<FieldBadge>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        prior_evolutions: Vec<EvoRef>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        next_evolutions: Vec<EvoRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    YuGiOh {
        card_id: u64,
        frame_type: String,
        race: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        attribute: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        level: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        atk: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        def: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        archetype: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        alt_card_ids: Vec<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        desc: Option<String>,
    },
    Medabots {
        model_code: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        gender: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        head: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        right_arm: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        left_arm: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        legs: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        leg_type: Option<String>,
    },
    MonsterHunter {
        species: String,
        is_large: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        elements: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ailments: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        weaknesses: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        games: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        danger: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub id: String,
    pub franchise: Franchise,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex_number: Option<String>,
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_image: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gallery: Vec<GalleryImage>,
    pub details: FranchiseDetails,
}

impl Creature {
    pub fn resolve_image_url(&self, ygo_base_url: &str, use_secondary: bool, allow_ygo_direct: bool) -> Option<String> {
        let raw = if use_secondary {
            self.secondary_image.as_deref().unwrap_or(&self.image)
        } else {
            &self.image
        };

        if raw.is_empty() {
            return None;
        }

        if self.franchise == Franchise::YuGiOh && !raw.starts_with("http://") && !raw.starts_with("https://") {
            let trimmed = ygo_base_url.trim().trim_end_matches('/');
            let key = raw.trim_start_matches('/');
            if !trimmed.is_empty() {
                return Some(format!("{trimmed}/{key}"));
            }
            if allow_ygo_direct {
                return Some(format!("https://images.ygoprodeck.com/images/{key}"));
            }
            return None;
        }

        Some(raw.to_string())
    }

    /// Lightweight thumbnail URL for horizontal roulette cards so spins decode tiny
    /// bitmaps instead of full high-resolution official artwork (major RAM/cache saver).
    pub fn reel_thumb_url(&self, ygo_base_url: &str, allow_ygo_direct: bool) -> Option<String> {
        match self.franchise {
            Franchise::Pokemon => {
                let raw_id = self.id.strip_prefix("pkmn:").unwrap_or("");
                if !raw_id.is_empty() {
                    Some(format!(
                        "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/{raw_id}.png"
                    ))
                } else {
                    self.resolve_image_url(ygo_base_url, false, allow_ygo_direct)
                }
            }
            Franchise::MonsterHunter => {
                if let Some(ref icon) = self.secondary_image {
                    if !icon.is_empty() {
                        return Some(icon.clone());
                    }
                }
                self.resolve_image_url(ygo_base_url, false, allow_ygo_direct)
            }
            _ => self.resolve_image_url(ygo_base_url, false, allow_ygo_direct),
        }
    }

    pub fn resolve_ygo_key(key: &str, ygo_base_url: &str, allow_ygo_direct: bool) -> Option<String> {
        let trimmed = ygo_base_url.trim().trim_end_matches('/');
        let k = key.trim_start_matches('/');
        if !trimmed.is_empty() {
            return Some(format!("{trimmed}/{k}"));
        }
        if allow_ygo_direct {
            return Some(format!("https://images.ygoprodeck.com/images/{k}"));
        }
        None
    }

    pub fn all_gallery_images(&self, ygo_base_url: &str, allow_ygo_direct: bool) -> Vec<GalleryImage> {
        let mut out: Vec<GalleryImage> = Vec::new();
        let mut push_unique = |label: String, url: String| {
            if !url.is_empty() && !out.iter().any(|g| g.url == url) {
                out.push(GalleryImage { label, url });
            }
        };

        match self.franchise {
            Franchise::Pokemon => {
                let raw_id = self.id.strip_prefix("pkmn:").unwrap_or("");
                if !raw_id.is_empty() {
                    let base = "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon";
                    push_unique(
                        "Artwork Oficial".into(),
                        format!("{base}/other/official-artwork/{raw_id}.png"),
                    );
                    push_unique(
                        "Artwork Shiny".into(),
                        format!("{base}/other/official-artwork/shiny/{raw_id}.png"),
                    );
                    push_unique(
                        "Pokémon HOME 3D".into(),
                        format!("{base}/other/home/{raw_id}.png"),
                    );
                    push_unique(
                        "HOME Shiny".into(),
                        format!("{base}/other/home/shiny/{raw_id}.png"),
                    );
                    push_unique("Sprite Clásico".into(), format!("{base}/{raw_id}.png"));
                    push_unique("Sprite Shiny".into(), format!("{base}/shiny/{raw_id}.png"));
                    push_unique(
                        "Showdown Animado".into(),
                        format!("{base}/other/showdown/{raw_id}.gif"),
                    );
                }
            }
            Franchise::YuGiOh => {
                if let FranchiseDetails::YuGiOh {
                    card_id,
                    alt_card_ids,
                    ..
                } = &self.details
                {
                    let mut ids = vec![*card_id];
                    for alt in alt_card_ids {
                        if !ids.contains(alt) {
                            ids.push(*alt);
                        }
                    }
                    for (idx, cid) in ids.into_iter().enumerate() {
                        let suffix = if idx == 0 {
                            String::new()
                        } else {
                            format!(" Alt #{idx}")
                        };
                        if let Some(u) = Self::resolve_ygo_key(
                            &format!("cards_cropped/{cid}.jpg"),
                            ygo_base_url,
                            allow_ygo_direct,
                        ) {
                            push_unique(format!("Arte{suffix}"), u);
                        }
                        if let Some(u) = Self::resolve_ygo_key(
                            &format!("cards/{cid}.jpg"),
                            ygo_base_url,
                            allow_ygo_direct,
                        ) {
                            push_unique(format!("Carta{suffix}"), u);
                        }
                    }
                }
            }
            Franchise::MonsterHunter => {
                if let Some(u) = self.resolve_image_url(ygo_base_url, false, allow_ygo_direct) {
                    push_unique("Render Oficial".into(), u);
                }
                if let Some(ref sec) = self.secondary_image {
                    push_unique("Icono de Gremio".into(), sec.clone());
                }
            }
            Franchise::Digimon | Franchise::Medabots => {
                if let Some(u) = self.resolve_image_url(ygo_base_url, false, allow_ygo_direct) {
                    push_unique("Principal".into(), u);
                }
                if let Some(ref sec) = self.secondary_image {
                    push_unique("Alternativa".into(), sec.clone());
                }
            }
        }

        for extra in &self.gallery {
            push_unique(extra.label.clone(), extra.url.clone());
        }

        out
    }

    pub fn palette_fallback(&self) -> Vec<String> {
        let mut colors = Vec::new();
        for tag in &self.tags {
            if let Some(c) = tag_color_hex(tag) {
                if !colors.contains(&c.to_string()) {
                    colors.push(c.to_string());
                }
            }
        }
        if colors.is_empty() {
            colors.push(self.franchise.accent_color().to_string());
            colors.push(self.franchise.secondary_color().to_string());
        }
        let defaults = ["#0f172a", "#334155", "#64748b", "#e2e8f0", "#f8fafc"];
        for d in defaults {
            if colors.len() >= 5 {
                break;
            }
            if !colors.iter().any(|c| c == d) {
                colors.push(d.to_string());
            }
        }
        colors.truncate(5);
        colors
    }
}

pub fn tag_color_hex(tag: &str) -> Option<&'static str> {
    match tag.to_lowercase().as_str() {
        "fuego" | "fire" => Some("#f97316"),
        "agua" | "water" => Some("#3b82f6"),
        "planta" | "grass" => Some("#22c55e"),
        "eléctrico" | "electric" | "thunder" | "lightning" => Some("#eab308"),
        "hielo" | "ice" => Some("#38bdf8"),
        "lucha" | "fighting" => Some("#dc2626"),
        "veneno" | "poison" => Some("#a855f7"),
        "tierra" | "ground" | "earth" => Some("#a16207"),
        "volador" | "flying" | "wind" => Some("#818cf8"),
        "psíquico" | "psychic" => Some("#ec4899"),
        "bicho" | "bug" | "insect" => Some("#84cc16"),
        "roca" | "rock" => Some("#b45309"),
        "fantasma" | "ghost" => Some("#6366f1"),
        "dragón" | "dragon" => Some("#7c3aed"),
        "siniestro" | "dark" => Some("#475569"),
        "acero" | "steel" | "machine" => Some("#94a3b8"),
        "hada" | "fairy" => Some("#f472b6"),
        "light" | "vaccine" => Some("#fde047"),
        "virus" => Some("#e11d48"),
        "data" => Some("#06b6d4"),
        "normal" | "free" => Some("#cbd5e1"),
        "divine" => Some("#f59e0b"),
        "blast" => Some("#fb7185"),
        "sleep" => Some("#60a5fa"),
        "paralysis" => Some("#facc15"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FranchiseCatalogInfo {
    pub count: usize,
    pub file: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogManifest {
    pub version: u32,
    pub updated_at: String,
    pub total: usize,
    pub franchises: HashMap<Franchise, FranchiseCatalogInfo>,
}

pub fn pokemon_generation_for_id(national_id: u32) -> u8 {
    match national_id {
        1..=151 => 1,
        152..=251 => 2,
        252..=386 => 3,
        387..=493 => 4,
        494..=649 => 5,
        650..=721 => 6,
        722..=809 => 7,
        810..=905 => 8,
        906..=1025 => 9,
        _ => 10,
    }
}

pub fn translate_pokemon_type(type_name: &str) -> &'static str {
    match type_name.to_lowercase().as_str() {
        "steel" => "Acero",
        "water" => "Agua",
        "bug" => "Bicho",
        "dragon" => "Dragón",
        "electric" => "Eléctrico",
        "ghost" => "Fantasma",
        "fire" => "Fuego",
        "fairy" => "Hada",
        "ice" => "Hielo",
        "fighting" => "Lucha",
        "normal" => "Normal",
        "grass" => "Planta",
        "psychic" => "Psíquico",
        "rock" => "Roca",
        "dark" => "Siniestro",
        "ground" => "Tierra",
        "poison" => "Veneno",
        "flying" => "Volador",
        _ => "Normal",
    }
}

pub fn translate_pokemon_type_en(es_type: &str) -> &'static str {
    match es_type.to_lowercase().as_str() {
        "acero" | "steel" => "Steel",
        "agua" | "water" => "Water",
        "bicho" | "bug" => "Bug",
        "dragón" | "dragon" => "Dragon",
        "eléctrico" | "electrico" | "electric" => "Electric",
        "fantasma" | "ghost" => "Ghost",
        "fuego" | "fire" => "Fire",
        "hada" | "fairy" => "Fairy",
        "hielo" | "ice" => "Ice",
        "lucha" | "fighting" => "Fighting",
        "normal" => "Normal",
        "planta" | "grass" => "Grass",
        "psíquico" | "psiquico" | "psychic" => "Psychic",
        "roca" | "rock" => "Rock",
        "siniestro" | "dark" => "Dark",
        "tierra" | "ground" => "Ground",
        "veneno" | "poison" => "Poison",
        "volador" | "flying" => "Flying",
        _ => "Normal",
    }
}

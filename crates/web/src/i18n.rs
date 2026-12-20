use randomdex_core::BlueprintTemplate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Es,
    En,
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Language::Es => Language::En,
            Language::En => Language::Es,
        }
    }

    pub fn is_en(self) -> bool {
        self == Language::En
    }
}

pub fn t(lang: Language, es: &'static str, en: &'static str) -> &'static str {
    match lang {
        Language::Es => es,
        Language::En => en,
    }
}

pub fn template_label(lang: Language, tpl: BlueprintTemplate) -> &'static str {
    match (lang, tpl) {
        (Language::Es, BlueprintTemplate::ClassicAnatomy) => "Anatomía (11)",
        (Language::En, BlueprintTemplate::ClassicAnatomy) => "Anatomy (11)",
        (Language::Es, BlueprintTemplate::QuickChallenge) => "Rápido (4)",
        (Language::En, BlueprintTemplate::QuickChallenge) => "Quick (4)",
        (Language::Es, BlueprintTemplate::MedabotMecha) => "Medabot (5)",
        (Language::En, BlueprintTemplate::MedabotMecha) => "Medabot (5)",
        (_, BlueprintTemplate::Custom) => "Custom",
    }
}

pub fn translate_slot_label(lang: Language, label: &str) -> String {
    if lang == Language::Es {
        return label.to_string();
    }
    match label {
        "Cabeza" => "Head",
        "Orejas" => "Ears",
        "Ojos" => "Eyes",
        "Boca" => "Mouth",
        "Cuerpo ↑" => "Upper Body",
        "Cuerpo ↓" => "Lower Body",
        "Patas Delanteras" => "Front Limbs",
        "Patas Traseras" => "Back Limbs",
        "Cola" => "Tail",
        "Paleta de Color" => "Color Palette",
        "Detalles" => "Details",
        "Cuerpo Base" => "Base Body",
        "Brazo Derecho" => "Right Arm",
        "Brazo Izquierdo" => "Left Arm",
        "Piernas" => "Legs",
        "Medalla / Estilo" => "Medal / Style",
        "Base" => "Base",
        "Extremidades" => "Limbs",
        "Color" => "Color",
        other => other,
    }
    .to_string()
}

pub fn pokemon_stat_labels(lang: Language) -> [&'static str; 6] {
    match lang {
        Language::Es => ["PS", "Ataque", "Defensa", "At. Esp.", "Def. Esp.", "Velocidad"],
        Language::En => ["HP", "Attack", "Defense", "Sp. Atk", "Sp. Def", "Speed"],
    }
}

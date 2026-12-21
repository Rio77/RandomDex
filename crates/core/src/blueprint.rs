use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlueprintTemplate {
    ClassicAnatomy,
    QuickChallenge,
    MedabotMecha,
    Custom,
}

impl BlueprintTemplate {
    pub fn display_name(&self) -> &'static str {
        match self {
            BlueprintTemplate::ClassicAnatomy => "Anatomía (11)",
            BlueprintTemplate::QuickChallenge => "Rápido (4)",
            BlueprintTemplate::MedabotMecha => "Medabot (5)",
            BlueprintTemplate::Custom => "Custom",
        }
    }

    pub fn default_labels(&self) -> &'static [&'static str] {
        match self {
            BlueprintTemplate::ClassicAnatomy => &[
                "Cabeza",
                "Orejas",
                "Ojos",
                "Boca",
                "Cuerpo ↑",
                "Cuerpo ↓",
                "Patas Delanteras",
                "Patas Traseras",
                "Cola",
                "Paleta de Color",
                "Detalles",
            ],
            BlueprintTemplate::QuickChallenge => &["Cuerpo Base", "Cabeza", "Detalles", "Paleta de Color"],
            BlueprintTemplate::MedabotMecha => &[
                "Cabeza",
                "Brazo Derecho",
                "Brazo Izquierdo",
                "Piernas",
                "Medalla / Estilo",
            ],
            BlueprintTemplate::Custom => &["Base", "Cabeza", "Extremidades", "Color"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSlot {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_id: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shiny: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blueprint {
    pub name: String,
    pub template: BlueprintTemplate,
    pub slots: Vec<PartSlot>,
    pub seed: u64,
}

impl Blueprint {
    pub fn from_template(template: BlueprintTemplate, seed: u64) -> Self {
        let slots = template
            .default_labels()
            .iter()
            .enumerate()
            .map(|(i, label)| PartSlot {
                id: format!("slot-{i}"),
                label: (*label).to_string(),
                creature_id: None,
                shiny: false,
                locked: false,
                note: String::new(),
            })
            .collect();

        Self {
            name: match template {
                BlueprintTemplate::ClassicAnatomy => "Criatura Completa".to_string(),
                BlueprintTemplate::QuickChallenge => "Reto Rápido".to_string(),
                BlueprintTemplate::MedabotMecha => "Ensamblaje Mecha".to_string(),
                BlueprintTemplate::Custom => "Blueprint Custom".to_string(),
            },
            template,
            slots,
            seed,
        }
    }

    pub fn assigned_ids(&self) -> HashSet<String> {
        self.slots
            .iter()
            .filter_map(|s| s.creature_id.clone())
            .collect()
    }

    pub fn first_empty_unlocked_index(&self) -> Option<usize> {
        self.slots
            .iter()
            .position(|s| !s.locked && s.creature_id.is_none())
    }

    pub fn unlocked_slot_indices(&self) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| if !s.locked { Some(i) } else { None })
            .collect()
    }

    pub fn clear_unlocked(&mut self) {
        for slot in &mut self.slots {
            if !slot.locked {
                slot.creature_id = None;
                slot.shiny = false;
                slot.note.clear();
            }
        }
    }

    pub fn swap_slots(&mut self, a: usize, b: usize) {
        if a < self.slots.len() && b < self.slots.len() && a != b {
            let ca = self.slots[a].creature_id.clone();
            let sa = self.slots[a].shiny;
            let na = self.slots[a].note.clone();
            self.slots[a].creature_id = self.slots[b].creature_id.clone();
            self.slots[a].shiny = self.slots[b].shiny;
            self.slots[a].note = self.slots[b].note.clone();
            self.slots[b].creature_id = ca;
            self.slots[b].shiny = sa;
            self.slots[b].note = na;
        }
    }

    pub fn add_custom_slot(&mut self, label: String) {
        let next = self.slots.len();
        self.template = BlueprintTemplate::Custom;
        self.slots.push(PartSlot {
            id: format!("custom-{next}-{}", self.seed % 997),
            label: label.trim().to_string(),
            creature_id: None,
            shiny: false,
            locked: false,
            note: String::new(),
        });
    }

    pub fn remove_slot(&mut self, index: usize) {
        if self.slots.len() > 1 && index < self.slots.len() {
            self.slots.remove(index);
            self.template = BlueprintTemplate::Custom;
        }
    }

    pub fn encode_url_safe(&self) -> Result<String, serde_json::Error> {
        let json = serde_json::to_vec(self)?;
        Ok(URL_SAFE_NO_PAD.encode(json))
    }

    pub fn decode_url_safe(encoded: &str) -> Result<Self, String> {
        let bytes = URL_SAFE_NO_PAD
            .decode(encoded.trim())
            .map_err(|e| format!("Invalid base64 blueprint: {e}"))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("Invalid blueprint JSON: {e}"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedBlueprint {
    pub id: String,
    pub saved_at: String,
    pub blueprint: Blueprint,
}

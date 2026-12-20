use crate::model::{Creature, Franchise, FranchiseDetails};
use crate::search::normalize_text;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollFilter {
    pub enabled_franchises: HashSet<Franchise>,
    pub franchise_weights: HashMap<Franchise, f64>,
    pub exclude_ids: HashSet<String>,
    pub avoid_duplicates: bool,

    // Pokémon
    pub pokemon_include_alt_forms: bool,
    pub pokemon_generations: Vec<u8>,
    #[serde(default)]
    pub pokemon_types: Vec<String>,
    #[serde(default)]
    pub pokemon_min_bst: Option<u16>,

    // Digimon
    pub digimon_x_antibody_only: bool,
    pub digimon_levels: Vec<String>,
    #[serde(default)]
    pub digimon_attributes: Vec<String>,

    // Yu-Gi-Oh!
    pub ygo_frame_types: Vec<String>,
    #[serde(default)]
    pub ygo_attributes: Vec<String>,
    #[serde(default)]
    pub ygo_min_atk: Option<i32>,

    // Medabots
    pub medabot_leg_types: Vec<String>,
    #[serde(default)]
    pub medabot_series: Vec<String>,
    #[serde(default)]
    pub medabot_complete_parts_only: bool,

    // Monster Hunter
    pub mh_large_only: bool,
    #[serde(default)]
    pub mh_species: Vec<String>,
    #[serde(default)]
    pub mh_elements: Vec<String>,

    // Global tag/name query
    pub tag_query: Option<String>,
}

impl Default for RollFilter {
    fn default() -> Self {
        let mut enabled_franchises = HashSet::new();
        let mut franchise_weights = HashMap::new();
        for f in Franchise::ALL {
            enabled_franchises.insert(f);
            franchise_weights.insert(f, 1.0);
        }
        Self {
            enabled_franchises,
            franchise_weights,
            exclude_ids: HashSet::new(),
            avoid_duplicates: true,
            pokemon_include_alt_forms: true,
            pokemon_generations: Vec::new(),
            pokemon_types: Vec::new(),
            pokemon_min_bst: None,
            digimon_x_antibody_only: false,
            digimon_levels: Vec::new(),
            digimon_attributes: Vec::new(),
            ygo_frame_types: Vec::new(),
            ygo_attributes: Vec::new(),
            ygo_min_atk: None,
            medabot_leg_types: Vec::new(),
            medabot_series: Vec::new(),
            medabot_complete_parts_only: false,
            mh_large_only: false,
            mh_species: Vec::new(),
            mh_elements: Vec::new(),
            tag_query: None,
        }
    }
}

impl RollFilter {
    pub fn only_franchise(franchise: Franchise) -> Self {
        let mut filter = Self::default();
        filter.enabled_franchises.clear();
        filter.enabled_franchises.insert(franchise);
        filter
    }

    pub fn weight_for(&self, franchise: Franchise) -> f64 {
        self.franchise_weights
            .get(&franchise)
            .copied()
            .unwrap_or(1.0)
            .max(0.0)
    }

    pub fn active_filter_count(&self) -> usize {
        let mut count = 0;
        if !self.pokemon_include_alt_forms {
            count += 1;
        }
        if !self.pokemon_generations.is_empty() {
            count += 1;
        }
        if !self.pokemon_types.is_empty() {
            count += 1;
        }
        if self.pokemon_min_bst.is_some() {
            count += 1;
        }
        if self.digimon_x_antibody_only {
            count += 1;
        }
        if !self.digimon_levels.is_empty() {
            count += 1;
        }
        if !self.digimon_attributes.is_empty() {
            count += 1;
        }
        if !self.ygo_frame_types.is_empty() {
            count += 1;
        }
        if !self.ygo_attributes.is_empty() {
            count += 1;
        }
        if self.ygo_min_atk.is_some() {
            count += 1;
        }
        if !self.medabot_leg_types.is_empty() {
            count += 1;
        }
        if !self.medabot_series.is_empty() {
            count += 1;
        }
        if self.medabot_complete_parts_only {
            count += 1;
        }
        if self.mh_large_only {
            count += 1;
        }
        if !self.mh_species.is_empty() {
            count += 1;
        }
        if !self.mh_elements.is_empty() {
            count += 1;
        }
        if self
            .tag_query
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        {
            count += 1;
        }
        count
    }

    pub fn matches(&self, creature: &Creature) -> bool {
        if !self.enabled_franchises.contains(&creature.franchise) {
            return false;
        }
        if self.avoid_duplicates && self.exclude_ids.contains(&creature.id) {
            return false;
        }

        if let Some(ref raw_tag) = self.tag_query {
            let needle = normalize_text(raw_tag.trim());
            if !needle.is_empty() {
                let matches_tag = creature
                    .tags
                    .iter()
                    .any(|t| normalize_text(t).contains(&needle))
                    || normalize_text(&creature.name).contains(&needle);
                if !matches_tag {
                    return false;
                }
            }
        }

        match &creature.details {
            FranchiseDetails::Pokemon {
                generation,
                is_alt_form,
                stats,
                ..
            } => {
                if !self.pokemon_include_alt_forms && *is_alt_form {
                    return false;
                }
                if !self.pokemon_generations.is_empty()
                    && !self.pokemon_generations.contains(generation)
                {
                    return false;
                }
                if !self.pokemon_types.is_empty() {
                    let ok = self.pokemon_types.iter().any(|wanted| {
                        let w = normalize_text(wanted);
                        creature.tags.iter().any(|t| normalize_text(t) == w)
                    });
                    if !ok {
                        return false;
                    }
                }
                if let Some(min_bst) = self.pokemon_min_bst {
                    let bst: u16 = stats.iter().sum();
                    if bst < min_bst {
                        return false;
                    }
                }
            }
            FranchiseDetails::Digimon {
                level,
                attribute,
                x_antibody,
                ..
            } => {
                if self.digimon_x_antibody_only && !*x_antibody {
                    return false;
                }
                if !self.digimon_levels.is_empty() {
                    let lvl_norm = level.as_deref().map(normalize_text).unwrap_or_default();
                    let ok = self
                        .digimon_levels
                        .iter()
                        .any(|l| normalize_text(l) == lvl_norm);
                    if !ok {
                        return false;
                    }
                }
                if !self.digimon_attributes.is_empty() {
                    let attr_norm = attribute.as_deref().map(normalize_text).unwrap_or_default();
                    let ok = self
                        .digimon_attributes
                        .iter()
                        .any(|a| normalize_text(a) == attr_norm);
                    if !ok {
                        return false;
                    }
                }
            }
            FranchiseDetails::YuGiOh {
                frame_type,
                attribute,
                atk,
                ..
            } => {
                if !self.ygo_frame_types.is_empty() {
                    let ft_norm = normalize_text(frame_type);
                    let ok = self
                        .ygo_frame_types
                        .iter()
                        .any(|f| ft_norm.contains(&normalize_text(f)));
                    if !ok {
                        return false;
                    }
                }
                if !self.ygo_attributes.is_empty() {
                    let attr_norm = attribute.as_deref().map(normalize_text).unwrap_or_default();
                    let ok = self
                        .ygo_attributes
                        .iter()
                        .any(|a| normalize_text(a) == attr_norm);
                    if !ok {
                        return false;
                    }
                }
                if let Some(min_atk) = self.ygo_min_atk {
                    if atk.unwrap_or(-1) < min_atk {
                        return false;
                    }
                }
            }
            FranchiseDetails::Medabots {
                model_code,
                head,
                right_arm,
                left_arm,
                legs,
                leg_type,
                ..
            } => {
                if !self.medabot_leg_types.is_empty() {
                    let lt_norm = leg_type.as_deref().map(normalize_text).unwrap_or_default();
                    let ok = self
                        .medabot_leg_types
                        .iter()
                        .any(|t| normalize_text(t) == lt_norm);
                    if !ok {
                        return false;
                    }
                }
                if !self.medabot_series.is_empty() {
                    let mc_norm = normalize_text(model_code);
                    let ok = self
                        .medabot_series
                        .iter()
                        .any(|s| mc_norm.starts_with(&normalize_text(s)));
                    if !ok {
                        return false;
                    }
                }
                if self.medabot_complete_parts_only
                    && (head.is_none() || right_arm.is_none() || left_arm.is_none() || legs.is_none())
                {
                    return false;
                }
            }
            FranchiseDetails::MonsterHunter {
                species,
                is_large,
                elements,
                ..
            } => {
                if self.mh_large_only && !*is_large {
                    return false;
                }
                if !self.mh_species.is_empty() {
                    let sp_norm = normalize_text(species);
                    let ok = self
                        .mh_species
                        .iter()
                        .any(|s| sp_norm == normalize_text(s));
                    if !ok {
                        return false;
                    }
                }
                if !self.mh_elements.is_empty() {
                    let ok = self.mh_elements.iter().any(|wanted| {
                        let w = normalize_text(wanted);
                        elements.iter().any(|e| normalize_text(e) == w)
                    });
                    if !ok {
                        return false;
                    }
                }
            }
        }

        true
    }
}

pub fn filter_creatures(creatures: &[Creature], filter: &RollFilter) -> Vec<usize> {
    creatures
        .iter()
        .enumerate()
        .filter_map(|(idx, c)| if filter.matches(c) { Some(idx) } else { None })
        .collect()
}

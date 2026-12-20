use anyhow::{Context, Result};
use randomdex_core::model::{pokemon_generation_for_id, translate_pokemon_type};
use randomdex_core::{Creature, EvoRef, Franchise, FranchiseDetails};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;

const GRAPHQL_URL: &str = "https://graphql.pokeapi.co/v1beta2";

const EXCLUDED_SUBSTRINGS: &[&str] = &[
    "-totem",
    "-starter",
    "-gorging",
    "-gulping",
    "-limited-build",
    "-sprinting-build",
    "-swimming-build",
    "-gliding-build",
    "-low-power-mode",
    "-drive-mode",
    "-aquatic-mode",
    "-glide-mode",
    "-cap",
    "-busted",
    "-meteor",
    "-mini",
];

#[derive(Debug, Deserialize)]
struct GqlResponse<T> {
    data: Option<T>,
    errors: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct PokemonQueryData {
    pokemon: Vec<GqlPokemon>,
}

#[derive(Debug, Deserialize)]
struct GqlPokemon {
    id: u32,
    name: String,
    pokemon_species_id: u32,
    is_default: bool,
    pokemonspecy: Option<GqlSpecies>,
    pokemontypes: Vec<GqlTypeSlot>,
    pokemonabilities: Vec<GqlAbilitySlot>,
    pokemonstats: Vec<GqlStatSlot>,
}

#[derive(Debug, Deserialize)]
struct GqlSpecies {
    evolution_chain_id: Option<u32>,
    pokemonspeciesnames: Vec<GqlName>,
}

#[derive(Debug, Deserialize)]
struct GqlName {
    name: String,
}

#[derive(Debug, Deserialize)]
struct GqlTypeSlot {
    #[serde(rename = "type")]
    kind: GqlNamed,
}

#[derive(Debug, Deserialize)]
struct GqlAbilitySlot {
    ability: GqlAbility,
}

#[derive(Debug, Deserialize)]
struct GqlAbility {
    name: String,
    abilitynames: Vec<GqlName>,
}

#[derive(Debug, Deserialize)]
struct GqlStatSlot {
    base_stat: u16,
    stat: GqlNamed,
}

#[derive(Debug, Deserialize)]
struct GqlNamed {
    name: String,
}

fn title_case(s: &str) -> String {
    s.split('-')
        .filter(|p| !p.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_excluded_form(name: &str, is_default: bool) -> bool {
    if is_default {
        return false;
    }
    EXCLUDED_SUBSTRINGS.iter().any(|s| name.contains(s))
}

fn format_form_label(full_name: &str, base_slug: &str) -> Option<String> {
    let suffix = full_name.strip_prefix(base_slug)?.trim_start_matches('-');
    if suffix.is_empty() {
        return None;
    }
    Some(title_case(suffix))
}

pub async fn fetch_all(client: &Client) -> Result<Vec<Creature>> {
    let query = r#"{
      pokemon(order_by: {id: asc}) {
        id
        name
        pokemon_species_id
        is_default
        pokemonspecy {
          evolution_chain_id
          pokemonspeciesnames(where: {language_id: {_eq: 7}}) { name }
        }
        pokemontypes(order_by: {slot: asc}) { type { name } }
        pokemonabilities(order_by: {slot: asc}) {
          ability {
            name
            abilitynames(where: {language_id: {_eq: 7}}) { name }
          }
        }
        pokemonstats {
          base_stat
          stat { name }
        }
      }
    }"#;

    let resp: GqlResponse<PokemonQueryData> = client
        .post(GRAPHQL_URL)
        .json(&serde_json::json!({ "query": query }))
        .send()
        .await
        .context("requesting PokéAPI GraphQL")?
        .error_for_status()?
        .json()
        .await
        .context("parsing PokéAPI GraphQL response")?;

    if let Some(errs) = resp.errors {
        anyhow::bail!("PokéAPI GraphQL errors: {errs}");
    }

    let raw_list = resp
        .data
        .context("PokéAPI GraphQL returned empty data")?
        .pokemon;

    // First pass: map species_id -> default slug for consistent alternate form labels
    let mut default_slug_by_species: HashMap<u32, String> = HashMap::new();
    for p in &raw_list {
        if p.is_default {
            default_slug_by_species.insert(p.pokemon_species_id, p.name.clone());
        }
    }

    // Second pass: collect ALL non-excluded forms (including Mega, Gmax, regional forms)
    let mut chain_members: HashMap<u32, Vec<(u32, bool, u32, String)>> = HashMap::new();
    for p in &raw_list {
        if is_excluded_form(&p.name, p.is_default) {
            continue;
        }
        let species_name = p
            .pokemonspecy
            .as_ref()
            .and_then(|s| s.pokemonspeciesnames.first())
            .map(|n| n.name.clone())
            .unwrap_or_else(|| title_case(&p.name));

        let base_slug = default_slug_by_species
            .get(&p.pokemon_species_id)
            .map(|s| s.as_str())
            .unwrap_or(p.name.as_str());

        let form_label = if !p.is_default {
            format_form_label(&p.name, base_slug)
        } else {
            None
        };

        let display_name = match form_label {
            Some(label) => format!("{species_name} ({label})"),
            None => species_name,
        };

        if let Some(chain_id) = p.pokemonspecy.as_ref().and_then(|s| s.evolution_chain_id) {
            chain_members
                .entry(chain_id)
                .or_default()
                .push((p.pokemon_species_id, !p.is_default, p.id, display_name));
        }
    }

    for members in chain_members.values_mut() {
        members.sort_by_key(|(sp_id, is_alt, id, _)| (*sp_id, *is_alt, *id));
        members.dedup_by_key(|(_, _, id, _)| *id);
    }

    let mut creatures = Vec::with_capacity(raw_list.len());
    for p in raw_list {
        if is_excluded_form(&p.name, p.is_default) {
            continue;
        }

        let species_name = p
            .pokemonspecy
            .as_ref()
            .and_then(|s| s.pokemonspeciesnames.first())
            .map(|n| n.name.clone())
            .unwrap_or_else(|| title_case(&p.name));

        let base_slug = default_slug_by_species
            .get(&p.pokemon_species_id)
            .map(|s| s.as_str())
            .unwrap_or(p.name.as_str());

        let form_label = if !p.is_default {
            format_form_label(&p.name, base_slug)
        } else {
            None
        };

        let display_name = match &form_label {
            Some(label) => format!("{species_name} ({label})"),
            None => species_name,
        };

        let tags: Vec<String> = p
            .pokemontypes
            .iter()
            .map(|t| translate_pokemon_type(&t.kind.name).to_string())
            .collect();

        let abilities: Vec<String> = p
            .pokemonabilities
            .iter()
            .map(|a| {
                a.ability
                    .abilitynames
                    .first()
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| title_case(&a.ability.name))
            })
            .collect();

        let mut stats = [0u16; 6];
        for s in &p.pokemonstats {
            match s.stat.name.as_str() {
                "hp" => stats[0] = s.base_stat,
                "attack" => stats[1] = s.base_stat,
                "defense" => stats[2] = s.base_stat,
                "special-attack" => stats[3] = s.base_stat,
                "special-defense" => stats[4] = s.base_stat,
                "speed" => stats[5] = s.base_stat,
                _ => {}
            }
        }

        let evolutions = p
            .pokemonspecy
            .as_ref()
            .and_then(|s| s.evolution_chain_id)
            .and_then(|cid| chain_members.get(&cid))
            .map(|members| {
                if members.len() <= 1 {
                    Vec::new()
                } else {
                    members
                        .iter()
                        .map(|(_, _, evo_id, evo_name)| EvoRef {
                            id: format!("pkmn:{evo_id}"),
                            name: evo_name.clone(),
                            image: Some(format!(
                                "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/{evo_id}.png"
                            )),
                        })
                        .collect()
                }
            })
            .unwrap_or_default();

        let official = format!(
            "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/{}.png",
            p.id
        );
        let shiny = format!(
            "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/shiny/{}.png",
            p.id
        );

        creatures.push(Creature {
            id: format!("pkmn:{}", p.id),
            franchise: Franchise::Pokemon,
            name: display_name,
            alt_name: Some(p.name),
            dex_number: Some(format!("#{:04}", p.pokemon_species_id)),
            image: official,
            secondary_image: Some(shiny),
            tags,
            gallery: Vec::new(),
            details: FranchiseDetails::Pokemon {
                national_id: p.pokemon_species_id,
                generation: pokemon_generation_for_id(p.pokemon_species_id),
                is_alt_form: !p.is_default,
                abilities,
                stats,
                evolutions,
            },
        });
    }

    Ok(creatures)
}

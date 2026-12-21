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
    evolves_from_species_id: Option<u32>,
    pokemonspeciesnames: Vec<GqlName>,
    #[serde(default)]
    pokemonevolutions: Vec<GqlEvolution>,
}

#[derive(Debug, Deserialize, Default)]
struct GqlEvolution {
    min_level: Option<u16>,
    min_happiness: Option<u16>,
    min_affection: Option<u16>,
    min_beauty: Option<u16>,
    time_of_day: Option<String>,
    needs_overworld_rain: Option<bool>,
    turn_upside_down: Option<bool>,
    gender_id: Option<u8>,
    relative_physical_stats: Option<i8>,
    min_steps: Option<u32>,
    min_damage_taken: Option<u32>,
    needs_multiplayer: Option<bool>,
    evolutiontrigger: Option<GqlNamed>,
    item: Option<GqlItem>,
    #[serde(rename = "ItemByHeldItemId")]
    held_item: Option<GqlItem>,
    #[serde(rename = "move")]
    evo_move: Option<GqlMove>,
    #[serde(rename = "type")]
    evo_type: Option<GqlNamed>,
    location: Option<GqlNamed>,
    #[serde(rename = "PokemonspecyByTradeSpeciesId")]
    trade_species: Option<GqlNamed>,
    #[serde(rename = "PokemonspecyByPartySpeciesId")]
    party_species: Option<GqlNamed>,
}

#[derive(Debug, Deserialize)]
struct GqlItem {
    name: String,
    #[serde(default)]
    itemnames: Vec<GqlName>,
}

#[derive(Debug, Deserialize)]
struct GqlMove {
    name: String,
    #[serde(default)]
    movenames: Vec<GqlName>,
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

fn item_sprite(slug: &str) -> String {
    format!("https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/items/{slug}.png")
}

fn stage_for_species(species_id: u32, evolves_from: &HashMap<u32, Option<u32>>) -> u8 {
    let mut stage = 0u8;
    let mut cur = species_id;
    for _ in 0..5 {
        match evolves_from.get(&cur).copied().flatten() {
            Some(parent) if parent != cur => {
                stage += 1;
                cur = parent;
            }
            _ => break,
        }
    }
    stage
}

fn evo_info_score(ev: &GqlEvolution) -> u8 {
    let mut score = 0u8;
    if ev.item.is_some() {
        score += 5;
    }
    if ev.held_item.is_some() {
        score += 5;
    }
    if ev.min_level.is_some() {
        score += 4;
    }
    if ev.min_happiness.is_some() || ev.min_affection.is_some() {
        score += 3;
    }
    if ev.evo_move.is_some() || ev.evo_type.is_some() {
        score += 3;
    }
    if ev.evolutiontrigger.is_some() {
        score += 1;
    }
    score
}

fn format_evo_from_row(ev: &GqlEvolution) -> (String, String, Option<String>, String) {
    let mut es_parts: Vec<String> = Vec::new();
    let mut en_parts: Vec<String> = Vec::new();
    let mut icon: Option<String> = None;
    let mut kind = String::new();

    let trigger = ev
        .evolutiontrigger
        .as_ref()
        .map(|t| t.name.as_str())
        .unwrap_or("");

    if trigger == "trade" {
        es_parts.push("Intercambio".to_string());
        en_parts.push("Trade".to_string());
        kind = "trade".to_string();
        if let Some(ref it) = ev.held_item {
            icon = Some(item_sprite(&it.name));
            let es_name = it
                .itemnames
                .first()
                .map(|n| n.name.clone())
                .unwrap_or_else(|| title_case(&it.name));
            es_parts.push(es_name);
            en_parts.push(title_case(&it.name));
        }
        if let Some(ref sp) = ev.trade_species {
            let n = title_case(&sp.name);
            es_parts.push(n.clone());
            en_parts.push(n);
        }
    } else if let Some(ref it) = ev.item {
        icon = Some(item_sprite(&it.name));
        kind = "item".to_string();
        let es_name = it
            .itemnames
            .first()
            .map(|n| n.name.clone())
            .unwrap_or_else(|| title_case(&it.name));
        es_parts.push(es_name);
        en_parts.push(title_case(&it.name));
    }

    if let Some(lv) = ev.min_level {
        es_parts.push(format!("Nv. {lv}"));
        en_parts.push(format!("Lv. {lv}"));
        if kind.is_empty() {
            kind = "level".to_string();
        }
    }

    if trigger != "trade" {
        if let Some(ref it) = ev.held_item {
            if icon.is_none() {
                icon = Some(item_sprite(&it.name));
            }
            let es_name = it
                .itemnames
                .first()
                .map(|n| n.name.clone())
                .unwrap_or_else(|| title_case(&it.name));
            es_parts.push(es_name);
            en_parts.push(title_case(&it.name));
            if kind.is_empty() || kind == "level" {
                kind = "item".to_string();
            }
        }
    }

    if ev.min_happiness.is_some() {
        es_parts.push("Amistad".to_string());
        en_parts.push("Friendship".to_string());
        if kind.is_empty() {
            kind = "happiness".to_string();
        }
    }
    if ev.min_affection.is_some() {
        es_parts.push("Afecto".to_string());
        en_parts.push("Affection".to_string());
        if kind.is_empty() {
            kind = "happiness".to_string();
        }
    }
    if ev.min_beauty.is_some() {
        es_parts.push("Belleza".to_string());
        en_parts.push("Beauty".to_string());
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }
    if let Some(ref mv) = ev.evo_move {
        let es_name = mv
            .movenames
            .first()
            .map(|n| n.name.clone())
            .unwrap_or_else(|| title_case(&mv.name));
        es_parts.push(es_name);
        en_parts.push(title_case(&mv.name));
        if kind.is_empty() {
            kind = "move".to_string();
        }
    }
    if let Some(ref tp) = ev.evo_type {
        es_parts.push(format!("Mov. {}", translate_pokemon_type(&tp.name)));
        en_parts.push(format!("{} move", title_case(&tp.name)));
        if kind.is_empty() {
            kind = "move".to_string();
        }
    }
    if let Some(ref tod) = ev.time_of_day {
        match tod.as_str() {
            "day" => {
                es_parts.push("Día".to_string());
                en_parts.push("Day".to_string());
                if kind.is_empty() {
                    kind = "day".to_string();
                }
            }
            "night" => {
                es_parts.push("Noche".to_string());
                en_parts.push("Night".to_string());
                if kind.is_empty() {
                    kind = "night".to_string();
                }
            }
            "dusk" => {
                es_parts.push("Atardecer".to_string());
                en_parts.push("Dusk".to_string());
                if kind.is_empty() {
                    kind = "dusk".to_string();
                }
            }
            _ => {}
        }
    }
    if ev.needs_overworld_rain == Some(true) {
        es_parts.push("Lluvia".to_string());
        en_parts.push("Rain".to_string());
        if kind.is_empty() {
            kind = "rain".to_string();
        }
    }
    if ev.turn_upside_down == Some(true) {
        es_parts.push("Girar consola".to_string());
        en_parts.push("Upside down".to_string());
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }
    match ev.gender_id {
        Some(1) => {
            es_parts.push("♀".to_string());
            en_parts.push("♀".to_string());
        }
        Some(2) => {
            es_parts.push("♂".to_string());
            en_parts.push("♂".to_string());
        }
        _ => {}
    }
    match ev.relative_physical_stats {
        Some(1) => {
            es_parts.push("Atq > Def".to_string());
            en_parts.push("Atk > Def".to_string());
        }
        Some(-1) => {
            es_parts.push("Atq < Def".to_string());
            en_parts.push("Atk < Def".to_string());
        }
        Some(0) => {
            es_parts.push("Atq = Def".to_string());
            en_parts.push("Atk = Def".to_string());
        }
        _ => {}
    }
    if let Some(steps) = ev.min_steps {
        es_parts.push(format!("{steps} pasos"));
        en_parts.push(format!("{steps} steps"));
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }
    if ev.needs_multiplayer == Some(true) {
        es_parts.push("Multijugador".to_string());
        en_parts.push("Co-op".to_string());
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }
    if let Some(dmg) = ev.min_damage_taken {
        es_parts.push(format!("Recibir {dmg} PS"));
        en_parts.push(format!("Take {dmg} dmg"));
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }
    if let Some(ref sp) = ev.party_species {
        let n = title_case(&sp.name);
        es_parts.push(format!("Con {n} en equipo"));
        en_parts.push(format!("With {n} in party"));
        if kind.is_empty() {
            kind = "special".to_string();
        }
    }

    match trigger {
        "shed" => {
            es_parts.push("Espacio + Poké Ball".to_string());
            en_parts.push("Empty slot + Poké Ball".to_string());
            if kind.is_empty() {
                kind = "special".to_string();
            }
        }
        "spin" => {
            es_parts.push("Girar".to_string());
            en_parts.push("Spin".to_string());
            if kind.is_empty() {
                kind = "special".to_string();
            }
        }
        "three-critical-hits" => {
            es_parts.push("3 golpes críticos".to_string());
            en_parts.push("3 critical hits".to_string());
            if kind.is_empty() {
                kind = "special".to_string();
            }
        }
        "tower-of-darkness" => {
            es_parts.push("Torre de las Sombras".to_string());
            en_parts.push("Tower of Darkness".to_string());
            if kind.is_empty() {
                kind = "region".to_string();
            }
        }
        "tower-of-waters" => {
            es_parts.push("Torre de las Aguas".to_string());
            en_parts.push("Tower of Waters".to_string());
            if kind.is_empty() {
                kind = "region".to_string();
            }
        }
        "take-damage" => {
            if ev.min_damage_taken.is_none() {
                es_parts.push("Recibir daño".to_string());
                en_parts.push("Take damage".to_string());
            }
            if kind.is_empty() {
                kind = "special".to_string();
            }
        }
        "agile-style-move" => {
            es_parts.push("Estilo Rápido".to_string());
            en_parts.push("Agile Style".to_string());
            if kind.is_empty() {
                kind = "move".to_string();
            }
        }
        "strong-style-move" => {
            es_parts.push("Estilo Fuerte".to_string());
            en_parts.push("Strong Style".to_string());
            if kind.is_empty() {
                kind = "move".to_string();
            }
        }
        "recoil-damage" => {
            es_parts.push("Daño retroceso".to_string());
            en_parts.push("Recoil damage".to_string());
            if kind.is_empty() {
                kind = "special".to_string();
            }
        }
        _ => {}
    }

    if es_parts.is_empty() {
        if let Some(ref loc) = ev.location {
            let n = title_case(&loc.name);
            es_parts.push(n.clone());
            en_parts.push(n);
            kind = "region".to_string();
        }
    }
    if es_parts.is_empty() {
        es_parts.push("Especial".to_string());
        en_parts.push("Special".to_string());
        kind = "special".to_string();
    }
    if kind.is_empty() {
        kind = "special".to_string();
    }

    (es_parts.join(" · "), en_parts.join(" · "), icon, kind)
}

fn regional_name(name: &str) -> Option<&'static str> {
    if name.contains("-alola") {
        Some("Alola")
    } else if name.contains("-galar") {
        Some("Galar")
    } else if name.contains("-hisui") {
        Some("Hisui")
    } else if name.contains("-paldea") {
        Some("Paldea")
    } else {
        None
    }
}

fn build_evo_condition(
    p: &GqlPokemon,
    stage: u8,
) -> (Option<String>, Option<String>, Option<String>, Option<String>) {
    let best_row = p
        .pokemonspecy
        .as_ref()
        .and_then(|s| s.pokemonevolutions.iter().max_by_key(|ev| evo_info_score(ev)));

    if !p.is_default {
        if p.name.contains("-mega") {
            return (
                Some("Megaevolución".to_string()),
                Some("Mega Evolution".to_string()),
                None,
                Some("mega".to_string()),
            );
        }
        if p.name.contains("-gmax") {
            return (
                Some("Gigamax".to_string()),
                Some("Gigantamax".to_string()),
                None,
                Some("gmax".to_string()),
            );
        }
        if let Some(region) = regional_name(&p.name) {
            if stage == 0 {
                return (
                    Some(format!("Forma {region}")),
                    Some(format!("{region} Form")),
                    None,
                    Some("region".to_string()),
                );
            }
            if let Some(ev) = best_row {
                let (es, en, icon, kind) = format_evo_from_row(ev);
                return (
                    Some(format!("{es} · {region}")),
                    Some(format!("{en} · {region}")),
                    icon,
                    Some(kind),
                );
            }
            return (
                Some(format!("Forma {region}")),
                Some(format!("{region} Form")),
                None,
                Some("region".to_string()),
            );
        }
        return (
            Some("Forma alt.".to_string()),
            Some("Alt form".to_string()),
            None,
            Some("form".to_string()),
        );
    }

    if stage == 0 {
        return (
            Some("Base".to_string()),
            Some("Base".to_string()),
            None,
            Some("base".to_string()),
        );
    }

    if let Some(ev) = best_row {
        let (es, en, icon, kind) = format_evo_from_row(ev);
        (Some(es), Some(en), icon, Some(kind))
    } else {
        (
            Some("Especial".to_string()),
            Some("Special".to_string()),
            None,
            Some("special".to_string()),
        )
    }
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
          evolves_from_species_id
          pokemonspeciesnames(where: {language_id: {_eq: 7}}) { name }
          pokemonevolutions(order_by: {id: asc}) {
            min_level
            min_happiness
            min_affection
            min_beauty
            time_of_day
            needs_overworld_rain
            turn_upside_down
            gender_id
            relative_physical_stats
            min_steps
            min_damage_taken
            needs_multiplayer
            evolutiontrigger { name }
            item {
              name
              itemnames(where: {language_id: {_eq: 7}}) { name }
            }
            ItemByHeldItemId {
              name
              itemnames(where: {language_id: {_eq: 7}}) { name }
            }
            move {
              name
              movenames(where: {language_id: {_eq: 7}}) { name }
            }
            type { name }
            location { name }
            PokemonspecyByTradeSpeciesId { name }
            PokemonspecyByPartySpeciesId { name }
          }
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

    // First pass: map species_id -> default slug and evolves_from_species_id
    let mut default_slug_by_species: HashMap<u32, String> = HashMap::new();
    let mut evolves_from_by_species: HashMap<u32, Option<u32>> = HashMap::new();
    for p in &raw_list {
        if p.is_default {
            default_slug_by_species.insert(p.pokemon_species_id, p.name.clone());
        }
        if let Some(ref sp) = p.pokemonspecy {
            evolves_from_by_species
                .entry(p.pokemon_species_id)
                .or_insert(sp.evolves_from_species_id);
        }
    }

    struct ChainMember {
        stage: u8,
        species_id: u32,
        is_alt: bool,
        id: u32,
        name: String,
        cond_es: Option<String>,
        cond_en: Option<String>,
        cond_icon: Option<String>,
        cond_kind: Option<String>,
    }

    // Second pass: collect ALL non-excluded forms (including Mega, Gmax, regional forms)
    let mut chain_members: HashMap<u32, Vec<ChainMember>> = HashMap::new();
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

        let stage = stage_for_species(p.pokemon_species_id, &evolves_from_by_species);
        let (cond_es, cond_en, cond_icon, cond_kind) = build_evo_condition(p, stage);

        if let Some(chain_id) = p.pokemonspecy.as_ref().and_then(|s| s.evolution_chain_id) {
            chain_members
                .entry(chain_id)
                .or_default()
                .push(ChainMember {
                    stage,
                    species_id: p.pokemon_species_id,
                    is_alt: !p.is_default,
                    id: p.id,
                    name: display_name,
                    cond_es,
                    cond_en,
                    cond_icon,
                    cond_kind,
                });
        }
    }

    for members in chain_members.values_mut() {
        members.sort_by_key(|m| (m.stage, m.species_id, m.is_alt, m.id));
        members.dedup_by_key(|m| m.id);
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
                        .map(|m| EvoRef {
                            id: format!("pkmn:{}", m.id),
                            name: m.name.clone(),
                            image: Some(format!(
                                "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/{}.png",
                                m.id
                            )),
                            stage: Some(m.stage),
                            condition_es: m.cond_es.clone(),
                            condition_en: m.cond_en.clone(),
                            condition_icon: m.cond_icon.clone(),
                            condition_kind: m.cond_kind.clone(),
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

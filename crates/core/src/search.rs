use crate::model::{Creature, Franchise};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub index: usize,
    pub score: i32,
}

/// Lowercases text and strips common Latin diacritics for accent-insensitive matching.
pub fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars().flat_map(|c| c.to_lowercase()) {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        out.push(mapped);
    }
    out
}

/// Lowercases text, strips diacritics, and keeps only alphanumeric chars so
/// queries like "Armalizamon" match "Arma Lizamon" and "WarGreymon" matches "War Greymon".
pub fn normalize_compact(input: &str) -> String {
    normalize_text(input)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn fuzzy_subsequence_score(haystack: &str, needle: &str) -> Option<i32> {
    let mut h_chars = haystack.chars().enumerate();
    let mut prev_pos: Option<usize> = None;
    let mut score = 0;

    for n_ch in needle.chars() {
        let mut matched = None;
        for (pos, h_ch) in h_chars.by_ref() {
            if h_ch == n_ch {
                matched = Some(pos);
                break;
            }
        }
        let pos = matched?;
        if let Some(prev) = prev_pos {
            if pos == prev + 1 {
                score += 12;
            } else {
                score -= ((pos - prev) as i32).min(8);
            }
        } else {
            score += (20 - pos as i32).max(0);
        }
        prev_pos = Some(pos);
    }

    Some(score.max(1))
}

fn score_field(field: &str, needle: &str, base_weight: i32) -> i32 {
    if field.is_empty() {
        return 0;
    }
    if field == needle {
        return 1000 + base_weight;
    }
    if field.starts_with(needle) {
        let len_bonus = (60 - (field.len() as i32 - needle.len() as i32).max(0)).max(0);
        return 700 + base_weight + len_bonus;
    }
    if let Some(pos) = field.find(needle) {
        let pos_bonus = (40 - pos as i32).max(0);
        return 400 + base_weight + pos_bonus;
    }
    if needle.len() >= 3 {
        if let Some(fuzz) = fuzzy_subsequence_score(field, needle) {
            return 100 + base_weight + fuzz;
        }
    }
    0
}

pub fn search_creatures(
    creatures: &[Creature],
    query: &str,
    franchises: Option<&HashSet<Franchise>>,
    limit: usize,
) -> Vec<SearchHit> {
    let needle = normalize_text(query.trim());
    let needle_compact = normalize_compact(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }

    let mut hits = Vec::new();
    for (index, creature) in creatures.iter().enumerate() {
        if let Some(allowed) = franchises {
            if !allowed.contains(&creature.franchise) {
                continue;
            }
        }

        let name_norm = normalize_text(&creature.name);
        let mut best = score_field(&name_norm, &needle, 100);
        if !needle_compact.is_empty() {
            best = best.max(score_field(&normalize_compact(&creature.name), &needle_compact, 96));
        }

        if let Some(ref alt) = creature.alt_name {
            for alias in alt.split(['/', ',', '|', '·']).map(str::trim).filter(|s| !s.is_empty()) {
                best = best.max(score_field(&normalize_text(alias), &needle, 95));
                if !needle_compact.is_empty() {
                    best = best.max(score_field(&normalize_compact(alias), &needle_compact, 92));
                }
            }
        }
        if let Some(ref dex) = creature.dex_number {
            let dex_norm = normalize_text(dex).trim_start_matches('#').to_string();
            let q_dex = needle.trim_start_matches('#');
            best = best.max(score_field(&dex_norm, q_dex, 60));
        }
        if best == 0 {
            for tag in &creature.tags {
                let ts = score_field(&normalize_text(tag), &needle, 10);
                if ts > 0 {
                    best = best.max(ts / 2);
                }
            }
        }

        if best > 0 {
            hits.push(SearchHit { index, score: best });
        }
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.index.cmp(&b.index)));
    hits.truncate(limit);
    hits
}

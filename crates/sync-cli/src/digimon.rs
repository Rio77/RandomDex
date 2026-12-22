use anyhow::{Context, Result};
use futures::stream::{self, StreamExt};
use randomdex_core::{Creature, EvoRef, FieldBadge, Franchise, FranchiseDetails};
use regex::Regex;
use reqwest::Client;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use std::time::Duration;

const WIKIMON_API: &str = "https://wikimon.net/api.php";
const BATCH_SIZE: usize = 50;
const MAX_BOLD_EVOS: usize = 12;
const MAX_FALLBACK_EVOS: usize = 8;

struct ParsedDigimon {
    pageid: u64,
    title: String,
    alt_name: Option<String>,
    drb_num: Option<u32>,
    image_file: String,
    level: Option<String>,
    attribute: Option<String>,
    digi_type: Option<String>,
    x_antibody: bool,
    fields: Vec<FieldBadge>,
    profile: Option<String>,
    profile_digimental: Option<String>,
    evolves_from_raw: String,
    evolves_to_raw: String,
}

#[derive(Clone)]
struct EvoCandidate {
    target_id: String,
    target_name: String,
    target_image: String,
    is_bold: bool,
    ref_count: usize,
    condition_es: Option<String>,
    condition_en: Option<String>,
    condition_icon: Option<String>,
    condition_kind: Option<String>,
}

fn re_html_comment() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<!--.*?-->").unwrap())
}

fn re_ref_pair() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)<ref\b[^>]*>.*?</ref>").unwrap())
}

fn re_ref_self() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)<ref\b[^>]*/\s*>").unwrap())
}

fn re_html_tag() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<[^>]+>").unwrap())
}

fn re_drb_num() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(\d+)").unwrap())
}

fn re_digimental() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)Digimental(?:s)?\s+(?:of\s+)?(?:\[\[Digimental of )?([A-Za-z]+)").unwrap()
    })
}

fn re_spirit() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)(Human|Beast)?\s*Spirit of ([A-Za-z]+)").unwrap())
}

fn re_wikilink() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|([^\]]+))?\]\]").unwrap())
}

fn re_bold_wikilink() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"'''\s*\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|([^\]]+))?\]\]\s*'''").unwrap())
}

fn re_section_from() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)==\s*Evolves?\s+From\s*==\s*(.*?)(?:\n==[^=]|\z)").unwrap())
}

fn re_section_to() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)==\s*Evolves?\s+To\s*==\s*(.*?)(?:\n==[^=]|\z)").unwrap())
}

fn re_leading_link() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"^\*\s*(''')?\s*\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|([^\]]+))?\]\](?:''')?").unwrap()
    })
}

fn re_cite_count() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)(<ref\b|\{\{\s*(?:ref|rfc|rfe)\s*\|)").unwrap())
}

fn re_with_clause() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\bwith\b(.+)$").unwrap())
}

async fn post_wikimon(client: &Client, params: &[(&str, String)]) -> Result<Value> {
    let mut last_err = None;
    for attempt in 0..4 {
        let resp = client
            .post(WIKIMON_API)
            .header("User-Agent", "RandomDex/2.0 (https://github.com/Rio77/RandomDex)")
            .form(params)
            .send()
            .await;
        match resp {
            Ok(r) if r.status().is_success() => match r.json::<Value>().await {
                Ok(v) => return Ok(v),
                Err(e) => last_err = Some(anyhow::anyhow!(e)),
            },
            Ok(r) => {
                let code = r.status();
                last_err = Some(anyhow::anyhow!("HTTP {code}"));
                if code.as_u16() == 429 || code.is_server_error() {
                    tokio::time::sleep(Duration::from_millis(700 * (attempt + 1) as u64)).await;
                    continue;
                }
            }
            Err(e) => {
                last_err = Some(anyhow::anyhow!(e));
            }
        }
        tokio::time::sleep(Duration::from_millis(400 * (attempt + 1) as u64)).await;
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Wikimon request failed")))
}

/// Removes balanced `{{...}}` templates (optionally keeping nothing).
fn strip_templates(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut depth = 0usize;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '{' && chars[i + 1] == '{' {
            depth += 1;
            i += 2;
            continue;
        }
        if depth > 0 && i + 1 < chars.len() && chars[i] == '}' && chars[i + 1] == '}' {
            depth -= 1;
            i += 2;
            continue;
        }
        if depth == 0 {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

fn strip_refs_and_templates(input: &str) -> String {
    let s = re_html_comment().replace_all(input, "");
    let s = re_ref_pair().replace_all(&s, "");
    let s = re_ref_self().replace_all(&s, "");
    let s = strip_templates(&s);
    re_html_tag().replace_all(&s, "").into_owned()
}

fn unwrap_inline_profile_templates(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '{' && chars[i + 1] == '{' {
            let start = i + 2;
            let mut depth = 1usize;
            let mut j = start;
            while j < chars.len() {
                if j + 1 < chars.len() && chars[j] == '{' && chars[j + 1] == '{' {
                    depth += 1;
                    j += 2;
                    continue;
                }
                if j + 1 < chars.len() && chars[j] == '}' && chars[j + 1] == '}' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    j += 2;
                    continue;
                }
                j += 1;
            }
            if depth == 0 {
                let inner: String = chars[start..j].iter().collect();
                let mut parts: Vec<String> = Vec::new();
                let mut cur = String::new();
                let mut bd = 0usize;
                let mut kd = 0usize;
                let inner_chars: Vec<char> = inner.chars().collect();
                let mut p = 0;
                while p < inner_chars.len() {
                    if p + 1 < inner_chars.len() && inner_chars[p] == '{' && inner_chars[p + 1] == '{' {
                        bd += 1;
                        cur.push_str("{{");
                        p += 2;
                        continue;
                    }
                    if bd > 0 && p + 1 < inner_chars.len() && inner_chars[p] == '}' && inner_chars[p + 1] == '}' {
                        bd -= 1;
                        cur.push_str("}}");
                        p += 2;
                        continue;
                    }
                    if p + 1 < inner_chars.len() && inner_chars[p] == '[' && inner_chars[p + 1] == '[' {
                        kd += 1;
                        cur.push_str("[[");
                        p += 2;
                        continue;
                    }
                    if kd > 0 && p + 1 < inner_chars.len() && inner_chars[p] == ']' && inner_chars[p + 1] == ']' {
                        kd -= 1;
                        cur.push_str("]]");
                        p += 2;
                        continue;
                    }
                    if inner_chars[p] == '|' && bd == 0 && kd == 0 {
                        parts.push(std::mem::take(&mut cur));
                        p += 1;
                        continue;
                    }
                    cur.push(inner_chars[p]);
                    p += 1;
                }
                parts.push(cur);

                let tname = parts
                    .first()
                    .map(|s| s.trim().to_lowercase())
                    .unwrap_or_default();
                let positional: Vec<&str> = parts
                    .iter()
                    .skip(1)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty() && !s.contains('='))
                    .collect();

                match tname.as_str() {
                    "br" => out.push(' '),
                    "at" | "eqo" | "fgm" => {
                        if let Some(val) = positional.first() {
                            out.push_str(val);
                        }
                    }
                    "w" => {
                        if let Some(val) = positional.get(1).or_else(|| positional.first()) {
                            out.push_str(val);
                        }
                    }
                    _ => {}
                }
                i = j + 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn clean_profile_text(raw: &str) -> String {
    let no_comments = re_html_comment().replace_all(raw, "");
    let no_refs = re_ref_pair().replace_all(&no_comments, "");
    let no_refs = re_ref_self().replace_all(&no_refs, "");
    let unwrapped = unwrap_inline_profile_templates(&no_refs);
    let spaced_br = unwrapped
        .replace("<br/>", " ")
        .replace("<br />", " ")
        .replace("<br>", " ")
        .replace("<BR/>", " ")
        .replace("<BR />", " ")
        .replace("<BR>", " ");
    strip_wiki_markup(&spaced_br)
}

fn strip_wiki_markup(input: &str) -> String {
    let cleaned = strip_refs_and_templates(input);
    let unlinked = re_wikilink().replace_all(&cleaned, |caps: &regex::Captures| {
        caps.get(2)
            .or_else(|| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default()
    });
    let no_bold = unlinked.replace("'''", "").replace("''", "");
    no_bold
        .replace("&nbsp;", " ")
        .replace('\u{200e}', "")
        .replace('\u{200f}', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Extracts top-level `|key=value` parameters from the first `{{S2 ...}}` or `{{S| ...}}` infobox.
fn parse_s2_template(wikitext: &str) -> Option<HashMap<String, String>> {
    let start = wikitext
        .find("{{S2")
        .or_else(|| wikitext.find("{{s2"))
        .or_else(|| wikitext.find("{{S\n"))
        .or_else(|| wikitext.find("{{S|"))?;

    let slice = &wikitext[start + 2..];
    let chars: Vec<char> = slice.chars().collect();
    let mut brace_depth = 1usize;
    let mut bracket_depth = 0usize;
    let mut end_idx = chars.len();
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '{' && chars[i + 1] == '{' {
            brace_depth += 1;
            i += 2;
            continue;
        }
        if i + 1 < chars.len() && chars[i] == '}' && chars[i + 1] == '}' {
            brace_depth -= 1;
            if brace_depth == 0 {
                end_idx = i;
                break;
            }
            i += 2;
            continue;
        }
        if i + 1 < chars.len() && chars[i] == '[' && chars[i + 1] == '[' {
            bracket_depth += 1;
            i += 2;
            continue;
        }
        if bracket_depth > 0 && i + 1 < chars.len() && chars[i] == ']' && chars[i + 1] == ']' {
            bracket_depth -= 1;
            i += 2;
            continue;
        }
        i += 1;
    }

    // Split top-level `|` segments inside the template body
    let body = &chars[..end_idx];
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    brace_depth = 0;
    bracket_depth = 0;
    i = 0;
    while i < body.len() {
        if i + 1 < body.len() && body[i] == '{' && body[i + 1] == '{' {
            brace_depth += 1;
            cur.push_str("{{");
            i += 2;
            continue;
        }
        if brace_depth > 0 && i + 1 < body.len() && body[i] == '}' && body[i + 1] == '}' {
            brace_depth -= 1;
            cur.push_str("}}");
            i += 2;
            continue;
        }
        if i + 1 < body.len() && body[i] == '[' && body[i + 1] == '[' {
            bracket_depth += 1;
            cur.push_str("[[");
            i += 2;
            continue;
        }
        if bracket_depth > 0 && i + 1 < body.len() && body[i] == ']' && body[i + 1] == ']' {
            bracket_depth -= 1;
            cur.push_str("]]");
            i += 2;
            continue;
        }
        if body[i] == '|' && brace_depth == 0 && bracket_depth == 0 {
            parts.push(std::mem::take(&mut cur));
            i += 1;
            continue;
        }
        cur.push(body[i]);
        i += 1;
    }
    if !cur.is_empty() {
        parts.push(cur);
    }

    let mut map = HashMap::new();
    for seg in parts.into_iter().skip(1) {
        if let Some((k, v)) = seg.split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim().to_string();
            if !key.is_empty() {
                map.entry(key).or_insert(val);
            }
        }
    }
    Some(map)
}

fn map_level(raw: &str) -> Option<String> {
    let clean = strip_wiki_markup(raw);
    let lower = clean.to_lowercase();
    let mapped = match lower.as_str() {
        "" => return None,
        "baby i" | "fresh" => "Fresh",
        "baby ii" | "in-training" | "in training" => "In Training",
        "child" | "rookie" => "Rookie",
        "adult" | "champion" => "Champion",
        "perfect" | "ultimate" => "Ultimate",
        "ultimate (mega)" | "mega" | "super ultimate" => "Mega",
        "armor" | "armour" => "Armor",
        "hybrid" => "Hybrid",
        "unknown" | "no level" | "none" | "-" => return Some("Unknown".to_string()),
        _ => {
            // Note: on Wikimon Japanese levels use "Ultimate" for Mega!
            return Some(clean);
        }
    };
    // Handle exact Wikimon Japanese term "Ultimate" -> "Mega" above via match ordering:
    Some(mapped.to_string())
}

fn map_wikimon_level(raw: &str) -> Option<String> {
    let clean = strip_wiki_markup(raw);
    let lower = clean.to_lowercase();
    if lower.is_empty() {
        return None;
    }
    let mapped = match lower.as_str() {
        "baby i" => "Fresh",
        "baby ii" => "In Training",
        "child" => "Rookie",
        "adult" => "Champion",
        "perfect" => "Ultimate",
        "ultimate" | "super ultimate" => "Mega",
        "armor" | "armour" => "Armor",
        "hybrid" => "Hybrid",
        "no level" | "unknown" | "none" | "-" => "Unknown",
        _ => return map_level(raw),
    };
    Some(mapped.to_string())
}

fn digimental_info(raw_name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match raw_name.to_lowercase().as_str() {
        "courage" => Some((
            "Digimental del Valor",
            "Digimental of Courage",
            "https://wikimon.net/images/2/26/Digimental_courage.png",
        )),
        "friendship" => Some((
            "Digimental de la Amistad",
            "Digimental of Friendship",
            "https://wikimon.net/images/5/51/Digimental_friendship.png",
        )),
        "love" => Some((
            "Digimental del Amor",
            "Digimental of Love",
            "https://wikimon.net/images/1/16/Digimental_love.png",
        )),
        "purity" => Some((
            "Digimental de la Pureza",
            "Digimental of Purity",
            "https://wikimon.net/images/7/7b/Digimental_purity.png",
        )),
        "sincerity" | "reliability" => Some((
            "Digimental de la Sinceridad",
            "Digimental of Sincerity",
            "https://wikimon.net/images/e/ee/Digimental_faith.png",
        )),
        "knowledge" => Some((
            "Digimental del Conocimiento",
            "Digimental of Knowledge",
            "https://wikimon.net/images/e/e0/Digimental_knowledge.png",
        )),
        "hope" => Some((
            "Digimental de la Esperanza",
            "Digimental of Hope",
            "https://wikimon.net/images/2/2d/Digimental_hope.png",
        )),
        "light" => Some((
            "Digimental de la Luz",
            "Digimental of Light",
            "https://wikimon.net/images/0/0b/Digimental_light.png",
        )),
        "kindness" => Some((
            "Digimental de la Amabilidad",
            "Digimental of Kindness",
            "https://wikimon.net/images/6/6b/Digimental_kindness.png",
        )),
        "miracles" => Some((
            "Digimental de los Milagros",
            "Digimental of Miracles",
            "https://wikimon.net/images/d/de/Digimental_miracles.png",
        )),
        "fate" | "destiny" => Some((
            "Digimental del Destino",
            "Digimental of Fate",
            "https://wikimon.net/images/c/c2/Digimental_fate.png",
        )),
        "darkness" => Some((
            "Digimental de la Oscuridad",
            "Digimental of Darkness",
            "https://wikimon.net/images/b/b4/Digimental_darkness.png",
        )),
        _ => None,
    }
}

fn spirit_element_es(elem: &str) -> &'static str {
    match elem.to_lowercase().as_str() {
        "fire" | "flame" => "Fuego",
        "light" => "Luz",
        "ice" => "Hielo",
        "wind" => "Viento",
        "thunder" | "lightning" => "Trueno",
        "earth" => "Tierra",
        "wood" => "Madera",
        "water" => "Agua",
        "steel" | "metal" => "Acero",
        "darkness" | "dark" => "Oscuridad",
        _ => "Especial",
    }
}

fn normalize_title_key(s: &str) -> String {
    s.replace('_', " ")
        .replace('\u{200e}', "")
        .replace('\u{200f}', "")
        .trim()
        .to_lowercase()
}

fn parse_page_value(page: &Value) -> Option<ParsedDigimon> {
    let pageid = page.get("pageid")?.as_u64()?;
    let title = page.get("title")?.as_str()?.trim().to_string();
    if title.is_empty() || title.starts_with("List of ") {
        return None;
    }

    let rev = page.get("revisions")?.get(0)?;
    let wikitext = rev
        .pointer("/slots/main/*")
        .or_else(|| rev.get("*"))
        .and_then(|v| v.as_str())?;

    let params = parse_s2_template(wikitext)?;

    let raw_image = params.get("image").map(|s| strip_wiki_markup(s)).unwrap_or_default();
    let image_file = raw_image
        .strip_prefix("File:")
        .or_else(|| raw_image.strip_prefix("file:"))
        .unwrap_or(&raw_image)
        .trim()
        .to_string();
    if image_file.is_empty() || image_file.to_lowercase().contains("noimage") {
        return None;
    }

    // Localized/dub official names (dub, dub2..dub5)
    let mut aliases: Vec<String> = Vec::new();
    let title_lower = title.to_lowercase();
    for key in ["dub", "dub2", "dub3", "dub4", "dub5"] {
        if let Some(raw) = params.get(key) {
            let cleaned = strip_wiki_markup(raw);
            let cleaned = cleaned.trim().to_string();
            if cleaned.is_empty() {
                continue;
            }
            let c_low = cleaned.to_lowercase();
            if c_low == title_lower || aliases.iter().any(|a| a.to_lowercase() == c_low) {
                continue;
            }
            aliases.push(cleaned);
        }
    }
    let alt_name = if aliases.is_empty() {
        None
    } else {
        Some(aliases.join(" / "))
    };

    let drb_num = params
        .get("drbentry")
        .and_then(|s| re_drb_num().captures(s))
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok());

    let level = params.get("l1").and_then(|s| map_wikimon_level(s));
    let attribute = params
        .get("a1")
        .map(|s| strip_wiki_markup(s))
        .filter(|s| !s.is_empty());
    let digi_type = params
        .get("t1")
        .map(|s| strip_wiki_markup(s))
        .filter(|s| !s.is_empty());

    let x_antibody =
        title.contains("X-Antibody") || wikitext.contains("Category:X-Antibody Digimon");

    let mut fields: Vec<FieldBadge> = Vec::new();
    let mut seen_fields: HashSet<String> = HashSet::new();
    for idx in 1..=9 {
        let key = format!("f{idx}");
        if let Some(raw) = params.get(&key) {
            let cleaned = strip_wiki_markup(raw);
            let lower = cleaned.to_lowercase();
            if cleaned.is_empty()
                || lower == "unknown"
                || lower == "none"
                || lower == "-"
                || !seen_fields.insert(lower)
            {
                continue;
            }
            fields.push(FieldBadge {
                name: cleaned,
                image: None,
            });
        }
    }

    let profile = [
        "pe", "e", "pe1a", "pe1", "e1a", "e1", "pe2a", "pe2", "e2a", "e2", "pe3a", "pe3", "e3a",
        "e3", "pe1b", "pe4", "e4", "pe5", "e5",
    ]
    .into_iter()
    .find_map(|key| {
        let raw = params.get(key)?;
        let raw_trim = raw.trim();
        if raw_trim.to_lowercase().starts_with("{{sameprofile") {
            return None;
        }
        let clean = clean_profile_text(raw_trim);
        let trimmed = clean.trim();
        if trimmed.chars().count() < 12 {
            None
        } else {
            Some(trimmed.to_string())
        }
    });

    let profile_digimental = profile.as_deref().and_then(|clean| {
        re_digimental()
            .captures(clean)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .filter(|name| digimental_info(name).is_some())
    });

    let evolves_from_raw = re_section_from()
        .captures(wikitext)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let evolves_to_raw = re_section_to()
        .captures(wikitext)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    Some(ParsedDigimon {
        pageid,
        title,
        alt_name,
        drb_num,
        image_file,
        level,
        attribute,
        digi_type,
        x_antibody,
        fields,
        profile,
        profile_digimental,
        evolves_from_raw,
        evolves_to_raw,
    })
}

fn extract_condition(
    rest_raw: &str,
    source_name: &str,
    target_name: &str,
    armor_digimental_fallback: Option<&str>,
    title_to_entry: &HashMap<String, (String, String, String)>,
) -> (Option<String>, Option<String>, Option<String>, Option<String>) {
    let stripped = strip_refs_and_templates(rest_raw);
    let stripped_lower = stripped.to_lowercase();

    // 1. Digimental (Armor Evolution) — only singular "Digimental of X" or Armor fallback
    let is_plural_digimentals = stripped_lower.contains("digimentals of")
        || stripped_lower.contains("digimentals]] of");
    if !is_plural_digimentals {
        if let Some(caps) = re_digimental().captures(&stripped) {
            if let Some(m) = caps.get(1) {
                if let Some((es, en, icon)) = digimental_info(m.as_str()) {
                    return (
                        Some(es.to_string()),
                        Some(en.to_string()),
                        Some(icon.to_string()),
                        Some("digimental".to_string()),
                    );
                }
            }
        }
    }
    if let Some(fallback_name) = armor_digimental_fallback {
        if let Some((es, en, icon)) = digimental_info(fallback_name) {
            return (
                Some(es.to_string()),
                Some(en.to_string()),
                Some(icon.to_string()),
                Some("digimental".to_string()),
            );
        }
    }

    // 2. Spirit Evolution (Hybrid)
    if let Some(caps) = re_spirit().captures(&stripped) {
        let kind_word = caps.get(1).map(|m| m.as_str().to_lowercase());
        let elem = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let elem_es = spirit_element_es(elem);
        let (es, en) = match kind_word.as_deref() {
            Some("human") => (
                format!("Espíritu Humano ({elem_es})"),
                format!("Human Spirit ({elem})"),
            ),
            Some("beast") => (
                format!("Espíritu Bestia ({elem_es})"),
                format!("Beast Spirit ({elem})"),
            ),
            _ => (format!("Espíritu ({elem_es})"), format!("Spirit ({elem})")),
        };
        return (Some(es), Some(en), None, Some("spirit".to_string()));
    }

    // 3. X-Antibody (avoid matching optional partner like "Metal Garurumon (X-Antibody)")
    let has_x_item = stripped_lower.contains("[[x-antibody]]")
        || stripped_lower.contains("the x-antibody")
        || stripped_lower.contains("x-antibody]]");
    if has_x_item
        || (target_name.contains("(X-Antibody)") && !source_name.contains("(X-Antibody)"))
    {
        return (
            Some("Anticuerpo X".to_string()),
            Some("X-Antibody".to_string()),
            None,
            Some("x_antibody".to_string()),
        );
    }

    // 4. Warp Evolution
    if stripped_lower.contains("warp evolution") {
        return (
            Some("Evolución Warp".to_string()),
            Some("Warp Evolution".to_string()),
            None,
            Some("warp".to_string()),
        );
    }

    // 5. Jogress / DNA Digivolution — prefer bolded partner inside "with ..." clause
    // so non-canonical filler options don't pollute standard evolutions.
    if let Some(caps) = re_with_clause().captures(&stripped) {
        let with_body = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let mut partner: Option<String> = None;
        for bc in re_bold_wikilink().captures_iter(with_body) {
            let link = bc.get(1).map(|m| m.as_str()).unwrap_or("");
            let key = normalize_title_key(link);
            if let Some((_, p_name, _)) = title_to_entry.get(&key) {
                if p_name != source_name && p_name != target_name {
                    partner = Some(p_name.clone());
                    break;
                }
            }
        }
        if let Some(p_name) = partner {
            return (
                Some(format!("Jogress + {p_name}")),
                Some(format!("Jogress + {p_name}")),
                None,
                Some("jogress".to_string()),
            );
        }
    }

    // 6. DigiXros
    if stripped_lower.contains("digixros") {
        return (
            Some("DigiXros".to_string()),
            Some("DigiXros".to_string()),
            None,
            Some("digixros".to_string()),
        );
    }

    // 7. Special modes / items
    if stripped_lower.contains("black digitron") {
        return (
            Some("Black Digitron".to_string()),
            Some("Black Digitron".to_string()),
            None,
            Some("special".to_string()),
        );
    }
    if stripped_lower.contains("burst mode") || stripped_lower.contains("burst evolution") {
        return (
            Some("Burst Mode".to_string()),
            Some("Burst Mode".to_string()),
            None,
            Some("mode".to_string()),
        );
    }
    if stripped_lower.contains("blast evolution") {
        return (
            Some("Blast Evolution".to_string()),
            Some("Blast Evolution".to_string()),
            None,
            Some("mode".to_string()),
        );
    }
    if stripped_lower.contains("slide evolution") {
        return (
            Some("Slide Evolution".to_string()),
            Some("Slide Evolution".to_string()),
            None,
            Some("mode".to_string()),
        );
    }
    if stripped_lower.contains("dark evolution") {
        return (
            Some("Evolución Oscura".to_string()),
            Some("Dark Evolution".to_string()),
            None,
            Some("special".to_string()),
        );
    }

    (None, None, None, None)
}

fn parse_evolutions_section(
    section_raw: &str,
    self_id: &str,
    self_name: &str,
    self_armor_digimental: Option<&str>,
    is_prior_section: bool,
    title_to_entry: &HashMap<String, (String, String, String)>,
    id_to_digimental: &HashMap<String, String>,
) -> Vec<EvoRef> {
    let mut by_id: HashMap<String, EvoCandidate> = HashMap::new();

    for line in section_raw.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('*') || trimmed.starts_with("**") {
            continue;
        }
        let Some(caps) = re_leading_link().captures(trimmed) else {
            continue;
        };
        let is_bold = caps.get(1).is_some();
        let target_raw = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        // Only skip bullets whose PRIMARY target is a generic TCG/category/meta link
        if target_raw.contains("Final Xros Units")
            || target_raw.contains("Every Digimon")
            || target_raw.contains("Digimon Card Game Colors")
            || target_raw.contains("Battle Spirits")
            || target_raw.starts_with(":Category:")
            || target_raw.starts_with("Category:")
            || target_raw.starts_with("Any ")
            || trimmed.contains("Every Digimon from the Digital World")
        {
            continue;
        }
        let target_key = normalize_title_key(target_raw);

        let Some((target_id, target_name, target_image)) = title_to_entry.get(&target_key) else {
            continue;
        };
        if target_id == self_id {
            continue;
        }

        let full_match = caps.get(0).unwrap();
        let rest = &trimmed[full_match.end()..];
        let ref_count = re_cite_count().find_iter(trimmed).count();

        let armor_fallback = if is_prior_section {
            self_armor_digimental
        } else {
            id_to_digimental.get(target_id).map(|s| s.as_str())
        };

        let (cond_es, cond_en, cond_icon, cond_kind) =
            extract_condition(rest, self_name, target_name, armor_fallback, title_to_entry);

        let candidate = EvoCandidate {
            target_id: target_id.clone(),
            target_name: target_name.clone(),
            target_image: target_image.clone(),
            is_bold,
            ref_count,
            condition_es: cond_es,
            condition_en: cond_en,
            condition_icon: cond_icon,
            condition_kind: cond_kind,
        };

        by_id
            .entry(target_id.clone())
            .and_modify(|existing| {
                if (!existing.is_bold && candidate.is_bold)
                    || (existing.is_bold == candidate.is_bold
                        && candidate.ref_count > existing.ref_count)
                {
                    *existing = candidate.clone();
                } else if existing.condition_es.is_none() && candidate.condition_es.is_some() {
                    existing.condition_es = candidate.condition_es.clone();
                    existing.condition_en = candidate.condition_en.clone();
                    existing.condition_icon = candidate.condition_icon.clone();
                    existing.condition_kind = candidate.condition_kind.clone();
                }
            })
            .or_insert(candidate);
    }

    let mut list: Vec<EvoCandidate> = by_id.into_values().collect();
    let has_bold = list.iter().any(|c| c.is_bold);
    if has_bold {
        list.retain(|c| c.is_bold);
    }
    list.sort_by(|a, b| {
        b.ref_count
            .cmp(&a.ref_count)
            .then_with(|| a.target_name.cmp(&b.target_name))
    });
    let cap = if has_bold {
        MAX_BOLD_EVOS
    } else {
        MAX_FALLBACK_EVOS
    };
    list.truncate(cap);

    list.into_iter()
        .map(|c| EvoRef {
            id: c.target_id,
            name: c.target_name,
            image: Some(c.target_image),
            stage: None,
            condition_es: c.condition_es,
            condition_en: c.condition_en,
            condition_icon: c.condition_icon,
            condition_kind: c.condition_kind,
        })
        .collect()
}

pub async fn fetch_all(client: &Client, concurrency: usize) -> Result<Vec<Creature>> {
    // Phase 1: Enumerate all Digimon pages in Category:Digimon
    let mut titles: Vec<String> = Vec::new();
    let mut cmcontinue: Option<String> = None;

    loop {
        let mut params = vec![
            ("action", "query".to_string()),
            ("list", "categorymembers".to_string()),
            ("cmtitle", "Category:Digimon".to_string()),
            ("cmnamespace", "0".to_string()),
            ("cmlimit", "500".to_string()),
            ("format", "json".to_string()),
        ];
        if let Some(ref cont) = cmcontinue {
            params.push(("cmcontinue", cont.clone()));
        }

        let json = post_wikimon(client, &params)
            .await
            .context("listing Category:Digimon on Wikimon")?;

        if let Some(members) = json.pointer("/query/categorymembers").and_then(|v| v.as_array()) {
            for m in members {
                if let Some(t) = m.get("title").and_then(|v| v.as_str()) {
                    if !t.starts_with("List of ") {
                        titles.push(t.to_string());
                    }
                }
            }
        }

        match json.pointer("/continue/cmcontinue").and_then(|v| v.as_str()) {
            Some(next) if !next.is_empty() => cmcontinue = Some(next.to_string()),
            _ => break,
        }
    }

    titles.sort();
    titles.dedup();

    // Phase 2: Batch-fetch wikitext in chunks of 50
    let workers = concurrency.clamp(1, 4);
    let title_chunks: Vec<Vec<String>> = titles
        .chunks(BATCH_SIZE)
        .map(|c| c.to_vec())
        .collect();

    let mut parsed_list: Vec<ParsedDigimon> = Vec::new();
    let mut fetched_pages = stream::iter(title_chunks.into_iter().map(|chunk| {
        let c = client.clone();
        async move {
            let joined = chunk.join("|");
            let params = [
                ("action", "query".to_string()),
                ("prop", "revisions".to_string()),
                ("rvprop", "content".to_string()),
                ("rvslots", "main".to_string()),
                ("redirects", "1".to_string()),
                ("format", "json".to_string()),
                ("titles", joined),
            ];
            let res = post_wikimon(&c, &params).await;
            tokio::time::sleep(Duration::from_millis(80)).await;
            res
        }
    }))
    .buffer_unordered(workers);

    let mut seen_pageids: HashSet<u64> = HashSet::new();
    while let Some(res) = fetched_pages.next().await {
        if let Ok(json) = res {
            if let Some(pages) = json.pointer("/query/pages").and_then(|v| v.as_object()) {
                for page in pages.values() {
                    if let Some(pd) = parse_page_value(page) {
                        if seen_pageids.insert(pd.pageid) {
                            parsed_list.push(pd);
                        }
                    }
                }
            }
        }
    }

    // Phase 4: Batch-resolve File: image URLs in chunks of 50
    let mut unique_files: Vec<String> = parsed_list
        .iter()
        .map(|p| format!("File:{}", p.image_file))
        .collect();
    unique_files.sort();
    unique_files.dedup();

    let file_chunks: Vec<Vec<String>> = unique_files
        .chunks(BATCH_SIZE)
        .map(|c| c.to_vec())
        .collect();

    let mut image_url_map: HashMap<String, String> = HashMap::new();
    let mut fetched_imgs = stream::iter(file_chunks.into_iter().map(|chunk| {
        let c = client.clone();
        async move {
            let joined = chunk.join("|");
            let params = [
                ("action", "query".to_string()),
                ("prop", "imageinfo".to_string()),
                ("iiprop", "url".to_string()),
                ("format", "json".to_string()),
                ("titles", joined),
            ];
            let res = post_wikimon(&c, &params).await;
            tokio::time::sleep(Duration::from_millis(80)).await;
            res
        }
    }))
    .buffer_unordered(workers);

    while let Some(res) = fetched_imgs.next().await {
        if let Ok(json) = res {
            let mut norm_reverse: HashMap<String, Vec<String>> = HashMap::new();
            if let Some(norms) = json.pointer("/query/normalized").and_then(|v| v.as_array()) {
                for n in norms {
                    if let (Some(from), Some(to)) = (
                        n.get("from").and_then(|v| v.as_str()),
                        n.get("to").and_then(|v| v.as_str()),
                    ) {
                        norm_reverse
                            .entry(to.to_string())
                            .or_default()
                            .push(from.to_string());
                    }
                }
            }

            if let Some(pages) = json.pointer("/query/pages").and_then(|v| v.as_object()) {
                for page in pages.values() {
                    let Some(ftitle) = page.get("title").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let Some(url) = page
                        .pointer("/imageinfo/0/url")
                        .and_then(|v| v.as_str())
                        .filter(|u| !u.is_empty())
                    else {
                        continue;
                    };
                    image_url_map.insert(normalize_title_key(ftitle), url.to_string());
                    if let Some(origs) = norm_reverse.get(ftitle) {
                        for orig in origs {
                            image_url_map.insert(normalize_title_key(orig), url.to_string());
                        }
                    }
                }
            }
        }
    }

    // Keep only Digimon with a resolved valid Wikimon image URL
    let mut valid_entries: Vec<(ParsedDigimon, String)> = Vec::with_capacity(parsed_list.len());
    for pd in parsed_list {
        let key = normalize_title_key(&format!("File:{}", pd.image_file));
        if let Some(url) = image_url_map.get(&key) {
            valid_entries.push((pd, url.clone()));
        }
    }

    // Phase 5: Build lookup maps for accurate cross-linked evolutions
    let mut title_to_entry: HashMap<String, (String, String, String)> =
        HashMap::with_capacity(valid_entries.len());
    let mut id_to_digimental: HashMap<String, String> = HashMap::new();

    for (pd, img_url) in &valid_entries {
        let id = format!("digi:{}", pd.pageid);
        title_to_entry.insert(
            normalize_title_key(&pd.title),
            (id.clone(), pd.title.clone(), img_url.clone()),
        );
        if let Some(ref dm) = pd.profile_digimental {
            id_to_digimental.insert(id, dm.clone());
        }
    }

    let mut creatures_with_sort: Vec<(u32, String, Creature)> =
        Vec::with_capacity(valid_entries.len());
    for (pd, image) in valid_entries {
        let id = format!("digi:{}", pd.pageid);
        let armor_dm = pd.profile_digimental.as_deref();

        let prior_evolutions = parse_evolutions_section(
            &pd.evolves_from_raw,
            &id,
            &pd.title,
            armor_dm,
            true,
            &title_to_entry,
            &id_to_digimental,
        );
        let next_evolutions = parse_evolutions_section(
            &pd.evolves_to_raw,
            &id,
            &pd.title,
            armor_dm,
            false,
            &title_to_entry,
            &id_to_digimental,
        );

        let mut tags = Vec::new();
        if let Some(ref l) = pd.level {
            tags.push(l.clone());
        }
        if let Some(ref a) = pd.attribute {
            tags.push(a.clone());
        }
        if let Some(ref t) = pd.digi_type {
            tags.push(t.clone());
        }
        if pd.x_antibody {
            tags.push("X-Antibody".to_string());
        }

        let dex_number = pd.drb_num.map(|n| format!("#{n}"));
        let sort_drb = pd.drb_num.unwrap_or(u32::MAX);
        let sort_name = pd.title.clone();

        creatures_with_sort.push((
            sort_drb,
            sort_name,
            Creature {
                id,
                franchise: Franchise::Digimon,
                name: pd.title,
                alt_name: pd.alt_name,
                dex_number,
                image,
                secondary_image: None,
                tags,
                gallery: Vec::new(),
                details: FranchiseDetails::Digimon {
                    level: pd.level,
                    attribute: pd.attribute,
                    digi_type: pd.digi_type,
                    x_antibody: pd.x_antibody,
                    fields: pd.fields,
                    prior_evolutions,
                    next_evolutions,
                    profile: pd.profile,
                },
            },
        ));
    }

    creatures_with_sort.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Ok(creatures_with_sort.into_iter().map(|(_, _, c)| c).collect())
}

use anyhow::{Context, Result};
use randomdex_core::{Creature, Franchise, FranchiseDetails, GalleryImage};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

const MH_DB_URL: &str =
    "https://raw.githubusercontent.com/CrimsonNynja/monster-hunter-DB/master/monsters.json";
const MH_ICON_BASE: &str =
    "https://raw.githubusercontent.com/CrimsonNynja/monster-hunter-DB/master/icons/";
const MH_FANDOM_API: &str = "https://monsterhunter.fandom.com/api.php";

#[derive(Debug, Deserialize)]
struct MhRoot {
    monsters: Vec<MhEntry>,
}

#[derive(Debug, Deserialize)]
struct MhEntry {
    name: String,
    #[serde(rename = "type")]
    species: Option<String>,
    #[serde(rename = "isLarge", default)]
    is_large: bool,
    #[serde(default)]
    elements: Vec<String>,
    #[serde(default)]
    ailments: Vec<String>,
    #[serde(default)]
    weakness: Vec<String>,
    #[serde(default)]
    games: Vec<MhGame>,
}

#[derive(Debug, Deserialize)]
struct MhGame {
    game: String,
    image: Option<String>,
    danger: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FandomResp {
    query: Option<FandomQuery>,
}

#[derive(Debug, Deserialize)]
struct FandomQuery {
    #[serde(default)]
    redirects: Vec<FandomRedirect>,
    #[serde(default)]
    normalized: Vec<FandomRedirect>,
    pages: HashMap<String, FandomPage>,
}

#[derive(Debug, Deserialize)]
struct FandomRedirect {
    from: String,
    to: String,
}

#[derive(Debug, Deserialize)]
struct FandomPage {
    title: Option<String>,
    thumbnail: Option<FandomThumb>,
}

#[derive(Debug, Deserialize)]
struct FandomThumb {
    source: String,
}

async fn fetch_fandom_renders(client: &Client, names: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for chunk in names.chunks(40) {
        let joined = chunk.join("|");
        let url = format!(
            "{MH_FANDOM_API}?action=query&titles={}&prop=pageimages&pithumbsize=500&redirects=1&format=json",
            urlencoding::encode(&joined)
        );
        let resp: FandomResp = match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => r.json().await.unwrap_or(FandomResp { query: None }),
            _ => {
                tokio::time::sleep(Duration::from_millis(300)).await;
                continue;
            }
        };

        if let Some(q) = resp.query {
            let mut title_to_thumb: HashMap<String, String> = HashMap::new();
            for page in q.pages.into_values() {
                if let (Some(title), Some(thumb)) = (page.title, page.thumbnail) {
                    if !thumb.source.is_empty() {
                        title_to_thumb.insert(title, thumb.source);
                    }
                }
            }
            for (title, url) in &title_to_thumb {
                map.insert(title.to_lowercase(), url.clone());
            }
            for r in &q.redirects {
                if let Some(url) = title_to_thumb.get(&r.to) {
                    map.insert(r.from.to_lowercase(), url.clone());
                }
            }
            for n in &q.normalized {
                if let Some(url) = map.get(&n.to.to_lowercase()).cloned() {
                    map.insert(n.from.to_lowercase(), url);
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    map
}

pub async fn fetch_all(client: &Client) -> Result<Vec<Creature>> {
    let root: MhRoot = client
        .get(MH_DB_URL)
        .send()
        .await
        .context("requesting CrimsonNynja monster-hunter-DB")?
        .error_for_status()?
        .json()
        .await
        .context("parsing monster-hunter-DB JSON")?;

    let names: Vec<String> = root.monsters.iter().map(|m| m.name.clone()).collect();
    let renders = fetch_fandom_renders(client, &names).await;
    println!("   MH Fandom renders resolved: {}/{}", renders.len(), names.len());

    let mut creatures = Vec::with_capacity(root.monsters.len());
    for m in root.monsters {
        let icon_url = m
            .games
            .iter()
            .rev()
            .find_map(|g| g.image.as_deref())
            .filter(|img| !img.is_empty())
            .map(|img| format!("{MH_ICON_BASE}{}", img.replace(' ', "_")));

        let render_url = renders.get(&m.name.to_lowercase()).cloned();
        let (primary, secondary) = match (render_url, icon_url) {
            (Some(r), Some(i)) => (r, Some(i)),
            (Some(r), None) => (r, None),
            (None, Some(i)) => (i, None),
            (None, None) => continue,
        };

        // Collect all unique game icons for Gallery
        let mut gallery: Vec<GalleryImage> = Vec::new();
        for g in &m.games {
            if let Some(ref img) = g.image {
                if !img.is_empty() {
                    let url = format!("{MH_ICON_BASE}{}", img.replace(' ', "_"));
                    if !gallery.iter().any(|item| item.url == url) {
                        gallery.push(GalleryImage {
                            label: format!("Icono {}", g.game),
                            url,
                        });
                    }
                }
            }
        }

        let species = m.species.unwrap_or_else(|| "Unknown".to_string());
        let danger = m
            .games
            .iter()
            .rev()
            .find_map(|g| g.danger.clone())
            .filter(|d| !d.is_empty());
        let games: Vec<String> = m.games.into_iter().map(|g| g.game).collect();

        let mut tags = vec![species.clone()];
        tags.push(if m.is_large { "Large" } else { "Small" }.to_string());
        for e in &m.elements {
            if !e.is_empty() && !tags.contains(e) {
                tags.push(e.clone());
            }
        }

        let slug = m
            .name
            .to_lowercase()
            .replace(|c: char| !c.is_alphanumeric(), "-")
            .trim_matches('-')
            .to_string();

        creatures.push(Creature {
            id: format!("mh:{slug}"),
            franchise: Franchise::MonsterHunter,
            name: m.name,
            alt_name: Some(species.clone()),
            dex_number: None,
            image: primary,
            secondary_image: secondary,
            tags,
            gallery,
            details: FranchiseDetails::MonsterHunter {
                species,
                is_large: m.is_large,
                elements: m.elements,
                ailments: m.ailments,
                weaknesses: m.weakness,
                games,
                danger,
            },
        });
    }

    creatures.sort_by(|a, b| a.id.cmp(&b.id));
    creatures.dedup_by(|a, b| a.id == b.id);
    Ok(creatures)
}

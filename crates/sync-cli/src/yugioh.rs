use anyhow::{Context, Result};
use randomdex_core::{Creature, Franchise, FranchiseDetails};
use reqwest::Client;
use serde::Deserialize;

const YGO_URL: &str = "https://db.ygoprodeck.com/api/v7/cardinfo.php";

#[derive(Debug, Deserialize)]
struct YgoResponse {
    data: Vec<YgoCard>,
}

#[derive(Debug, Deserialize)]
struct YgoCardImage {
    id: u64,
}

#[derive(Debug, Deserialize)]
struct YgoCard {
    id: u64,
    name: String,
    #[serde(rename = "type")]
    card_type: String,
    #[serde(rename = "frameType")]
    frame_type: String,
    race: Option<String>,
    attribute: Option<String>,
    level: Option<u8>,
    linkval: Option<u8>,
    atk: Option<i32>,
    def: Option<i32>,
    archetype: Option<String>,
    desc: Option<String>,
    #[serde(default)]
    card_images: Vec<YgoCardImage>,
}

pub async fn fetch_all(client: &Client) -> Result<Vec<Creature>> {
    let resp: YgoResponse = client
        .get(YGO_URL)
        .send()
        .await
        .context("requesting YGOPRODeck API v7")?
        .error_for_status()?
        .json()
        .await
        .context("parsing YGOPRODeck JSON")?;

    let mut creatures = Vec::new();
    for card in resp.data {
        let t_low = card.card_type.to_lowercase();
        if t_low.contains("spell")
            || t_low.contains("trap")
            || t_low.contains("skill")
            || t_low.contains("token")
        {
            continue;
        }

        let race = card.race.unwrap_or_else(|| "Monster".to_string());
        let mut tags = vec![card.frame_type.clone(), race.clone()];
        if let Some(ref attr) = card.attribute {
            tags.push(attr.clone());
        }
        if let Some(ref arch) = card.archetype {
            tags.push(arch.clone());
        }

        let mut alt_card_ids = Vec::new();
        for ci in card.card_images {
            if ci.id != card.id && !alt_card_ids.contains(&ci.id) {
                alt_card_ids.push(ci.id);
            }
        }

        // Store RELATIVE keys so the frontend routes images through the Cloudflare R2 Worker
        let cropped_key = format!("cards_cropped/{}.jpg", card.id);
        let full_key = format!("cards/{}.jpg", card.id);
        let desc = card
            .desc
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty());

        creatures.push(Creature {
            id: format!("ygo:{}", card.id),
            franchise: Franchise::YuGiOh,
            name: card.name,
            alt_name: Some(card.card_type),
            dex_number: Some(card.id.to_string()),
            image: cropped_key,
            secondary_image: Some(full_key),
            tags,
            gallery: Vec::new(),
            details: FranchiseDetails::YuGiOh {
                card_id: card.id,
                frame_type: card.frame_type,
                race,
                attribute: card.attribute,
                level: card.level.or(card.linkval),
                atk: card.atk,
                def: card.def,
                archetype: card.archetype,
                alt_card_ids,
                desc,
            },
        });
    }

    Ok(creatures)
}

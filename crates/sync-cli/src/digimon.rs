use anyhow::{Context, Result};
use futures::{stream, StreamExt};
use randomdex_core::{Creature, EvoRef, FieldBadge, Franchise, FranchiseDetails};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

const BASE_URL: &str = "https://digi-api.com/api/v1/digimon";

#[derive(Debug, Deserialize)]
struct DigiPage {
    content: Vec<DigiListEntry>,
    pageable: DigiPageable,
}

#[derive(Debug, Deserialize)]
struct DigiPageable {
    #[serde(rename = "totalPages")]
    total_pages: usize,
}

#[derive(Debug, Deserialize)]
struct DigiListEntry {
    id: u32,
}

#[derive(Debug, Deserialize)]
struct DigiDetail {
    id: u32,
    name: String,
    #[serde(default, rename = "xAntibody")]
    x_antibody: bool,
    #[serde(default)]
    images: Vec<DigiImage>,
    #[serde(default)]
    levels: Vec<DigiLevel>,
    #[serde(default)]
    attributes: Vec<DigiAttribute>,
    #[serde(default)]
    types: Vec<DigiType>,
    #[serde(default)]
    fields: Vec<DigiField>,
    #[serde(default, rename = "priorEvolutions")]
    prior_evolutions: Vec<DigiEvo>,
    #[serde(default, rename = "nextEvolutions")]
    next_evolutions: Vec<DigiEvo>,
}

#[derive(Debug, Deserialize)]
struct DigiImage {
    href: String,
}

#[derive(Debug, Deserialize)]
struct DigiLevel {
    level: String,
}

#[derive(Debug, Deserialize)]
struct DigiAttribute {
    attribute: String,
}

#[derive(Debug, Deserialize)]
struct DigiType {
    #[serde(rename = "type")]
    digi_type: String,
}

#[derive(Debug, Deserialize)]
struct DigiField {
    field: String,
    image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DigiEvo {
    id: Option<u32>,
    digimon: Option<String>,
    image: Option<String>,
}

async fn fetch_detail_with_retry(client: &Client, id: u32) -> Option<DigiDetail> {
    let url = format!("{BASE_URL}/{id}");
    for attempt in 0..3 {
        let res = client.get(&url).send().await;
        if let Ok(resp) = res {
            if resp.status().is_success() {
                if let Ok(detail) = resp.json::<DigiDetail>().await {
                    return Some(detail);
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(250 * (attempt + 1))).await;
    }
    None
}

pub async fn fetch_all(client: &Client, concurrency: usize) -> Result<Vec<Creature>> {
    let mut all_ids = Vec::new();
    let first: DigiPage = client
        .get(format!("{BASE_URL}?pageSize=200&page=0"))
        .send()
        .await
        .context("requesting Digi-API page 0")?
        .error_for_status()?
        .json()
        .await?;

    let total_pages = first.pageable.total_pages;
    all_ids.extend(first.content.into_iter().map(|e| e.id));

    for page in 1..total_pages {
        let res: DigiPage = client
            .get(format!("{BASE_URL}?pageSize=200&page={page}"))
            .send()
            .await
            .with_context(|| format!("requesting Digi-API page {page}"))?
            .error_for_status()?
            .json()
            .await?;
        all_ids.extend(res.content.into_iter().map(|e| e.id));
    }

    all_ids.sort_unstable();
    all_ids.dedup();
    println!("   Digimon IDs discovered: {}", all_ids.len());

    let bounded = concurrency.clamp(4, 30);
    let results: Vec<Option<DigiDetail>> = stream::iter(all_ids)
        .map(|id| fetch_detail_with_retry(client, id))
        .buffer_unordered(bounded)
        .collect()
        .await;

    let mut creatures = Vec::with_capacity(results.len());
    for d in results.into_iter().flatten() {
        let image = d
            .images
            .first()
            .map(|i| i.href.clone())
            .unwrap_or_default();
        if image.is_empty() {
            continue;
        }

        let level = d.levels.first().map(|l| l.level.clone());
        let attribute = d.attributes.first().map(|a| a.attribute.clone());
        let digi_type = d.types.first().map(|t| t.digi_type.clone());

        let mut tags = Vec::new();
        if let Some(ref l) = level {
            tags.push(l.clone());
        }
        if let Some(ref a) = attribute {
            tags.push(a.clone());
        }
        if let Some(ref t) = digi_type {
            tags.push(t.clone());
        }
        if d.x_antibody {
            tags.push("X-Antibody".to_string());
        }

        let fields = d
            .fields
            .into_iter()
            .filter(|f| !f.field.eq_ignore_ascii_case("unknown"))
            .map(|f| FieldBadge {
                name: f.field,
                image: f.image,
            })
            .collect();

        let map_evos = |evos: Vec<DigiEvo>| -> Vec<EvoRef> {
            evos.into_iter()
                .filter_map(|e| {
                    let eid = e.id?;
                    let ename = e.digimon?;
                    Some(EvoRef {
                        id: format!("digi:{eid}"),
                        name: ename,
                        image: e.image,
                        stage: None,
                        condition_es: None,
                        condition_en: None,
                        condition_icon: None,
                        condition_kind: None,
                    })
                })
                .collect()
        };

        creatures.push(Creature {
            id: format!("digi:{}", d.id),
            franchise: Franchise::Digimon,
            name: d.name,
            alt_name: None,
            dex_number: Some(format!("#{}", d.id)),
            image,
            secondary_image: None,
            tags,
            gallery: Vec::new(),
            details: FranchiseDetails::Digimon {
                level,
                attribute,
                digi_type,
                x_antibody: d.x_antibody,
                fields,
                prior_evolutions: map_evos(d.prior_evolutions),
                next_evolutions: map_evos(d.next_evolutions),
            },
        });
    }

    Ok(creatures)
}

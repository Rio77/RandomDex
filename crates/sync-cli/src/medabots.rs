use anyhow::{Context, Result};
use randomdex_core::{Creature, Franchise, FranchiseDetails, GalleryImage};
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

const API_URL: &str = "https://medabots.fandom.com/api.php";

#[derive(Debug, Deserialize)]
struct MwCategoryResp {
    query: Option<MwCategoryQuery>,
    #[serde(rename = "continue")]
    cont: Option<MwContinue>,
}

#[derive(Debug, Deserialize)]
struct MwCategoryQuery {
    categorymembers: Vec<MwMember>,
}

#[derive(Debug, Deserialize)]
struct MwMember {
    title: String,
    ns: i32,
}

#[derive(Debug, Deserialize)]
struct MwContinue {
    cmcontinue: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MwPagesResp {
    query: Option<MwPagesQuery>,
}

#[derive(Debug, Deserialize)]
struct MwPagesQuery {
    pages: HashMap<String, MwPage>,
}

#[derive(Debug, Deserialize)]
struct MwPage {
    title: Option<String>,
    revisions: Option<Vec<MwRevision>>,
    thumbnail: Option<MwThumb>,
    #[serde(default)]
    images: Vec<MwImageTitle>,
}

#[derive(Debug, Deserialize)]
struct MwImageTitle {
    title: String,
}

#[derive(Debug, Deserialize)]
struct MwRevision {
    slots: Option<MwSlots>,
}

#[derive(Debug, Deserialize)]
struct MwSlots {
    main: Option<MwMainSlot>,
}

#[derive(Debug, Deserialize)]
struct MwMainSlot {
    #[serde(rename = "*")]
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MwThumb {
    source: String,
}

#[derive(Debug, Deserialize)]
struct MwImageInfoResp {
    query: Option<MwImageInfoQuery>,
}

#[derive(Debug, Deserialize)]
struct MwImageInfoQuery {
    pages: HashMap<String, MwImageInfoPage>,
}

#[derive(Debug, Deserialize)]
struct MwImageInfoPage {
    title: Option<String>,
    #[serde(default)]
    imageinfo: Vec<MwImageInfo>,
}

#[derive(Debug, Deserialize)]
struct MwImageInfo {
    thumburl: Option<String>,
    url: Option<String>,
}

fn clean_wiki_value(raw: &str, ref_re: &Regex, tag_re: &Regex, link_re: &Regex) -> Option<String> {
    let first = raw
        .split("<br")
        .next()
        .unwrap_or(raw)
        .split('\n')
        .next()
        .unwrap_or(raw);
    let no_refs = ref_re.replace_all(first, "");
    let no_tags = tag_re.replace_all(&no_refs, "");
    let no_links = link_re.replace_all(&no_tags, |caps: &regex::Captures| {
        caps.get(2)
            .or_else(|| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default()
    });
    let cleaned = no_links
        .replace("'''", "")
        .replace("''", "")
        .replace("{{", "")
        .replace("}}", "")
        .trim()
        .to_string();
    if cleaned.is_empty() || cleaned.eq_ignore_ascii_case("varies") || cleaned == "?" {
        None
    } else {
        Some(cleaned)
    }
}

fn extract_field(text: &str, key: &str, ref_re: &Regex, tag_re: &Regex, link_re: &Regex) -> Option<String> {
    let pattern = format!(r"(?im)^\s*\|\s*{}\s*=\s*(.+)$", regex::escape(key));
    let re = Regex::new(&pattern).ok()?;
    let cap = re.captures(text)?;
    clean_wiki_value(cap.get(1)?.as_str(), ref_re, tag_re, link_re)
}

fn is_useful_wiki_file(file_title: &str) -> bool {
    let low = file_title.to_lowercase();
    if low.ends_with(".svg") || low.ends_with(".ogg") || low.ends_with(".mp3") {
        return false;
    }
    !(low.contains("icon")
        || low.contains("flag")
        || low.contains("stub")
        || low.contains("logo")
        || low.contains("placeholder"))
}

async fn resolve_file_urls(client: &Client, file_titles: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for chunk in file_titles.chunks(40) {
        let joined = chunk.join("|");
        let url = format!(
            "{API_URL}?action=query&titles={}&prop=imageinfo&iiprop=url&iiurlwidth=500&format=json",
            urlencoding::encode(&joined)
        );
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<MwImageInfoResp>().await {
                    if let Some(q) = parsed.query {
                        for page in q.pages.into_values() {
                            if let (Some(title), Some(info)) = (page.title, page.imageinfo.first()) {
                                if let Some(u) = info.thumburl.clone().or_else(|| info.url.clone()) {
                                    map.insert(title, u);
                                }
                            }
                        }
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    map
}

pub async fn fetch_all(client: &Client) -> Result<Vec<Creature>> {
    let mut titles = Vec::new();
    let mut cmcontinue: Option<String> = None;

    loop {
        let mut url = format!(
            "{API_URL}?action=query&list=categorymembers&cmtitle=Category:Medabots&cmlimit=500&cmnamespace=0&format=json"
        );
        if let Some(ref c) = cmcontinue {
            url.push_str("&cmcontinue=");
            url.push_str(&urlencoding::encode(c));
        }
        let resp: MwCategoryResp = client
            .get(&url)
            .send()
            .await
            .context("requesting Medabots Fandom category")?
            .error_for_status()?
            .json()
            .await?;

        if let Some(q) = resp.query {
            for m in q.categorymembers {
                if m.ns == 0 && !m.title.starts_with("List of") {
                    titles.push(m.title);
                }
            }
        }

        match resp.cont.and_then(|c| c.cmcontinue) {
            Some(next) => cmcontinue = Some(next),
            None => break,
        }
    }

    titles.sort();
    titles.dedup();
    println!("   Medabot wiki pages discovered: {}", titles.len());

    let ref_re = Regex::new(r"(?is)<ref[^>]*>.*?</ref>|<ref[^/>]*/>").unwrap();
    let tag_re = Regex::new(r"(?is)<[^>]+>").unwrap();
    let link_re = Regex::new(r"\[\[([^\]|]+)(?:\|([^\]]+))?\]\]").unwrap();

    let mut raw_entries: Vec<(Creature, Vec<String>)> = Vec::new();
    let mut all_file_titles: Vec<String> = Vec::new();

    for chunk in titles.chunks(40) {
        let joined = chunk.join("|");
        let url = format!(
            "{API_URL}?action=query&titles={}&prop=revisions|pageimages|images&rvprop=content&rvslots=main&pithumbsize=450&imlimit=20&redirects=1&format=json",
            urlencoding::encode(&joined)
        );
        let resp: MwPagesResp = match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => r.json().await.unwrap_or(MwPagesResp { query: None }),
            _ => {
                tokio::time::sleep(Duration::from_millis(400)).await;
                continue;
            }
        };

        if let Some(q) = resp.query {
            for page in q.pages.into_values() {
                let title = match page.title {
                    Some(t) if !t.is_empty() => t,
                    _ => continue,
                };
                let image = match page.thumbnail {
                    Some(t) if !t.source.is_empty() => t.source,
                    _ => continue,
                };
                let content = page
                    .revisions
                    .and_then(|mut r| r.pop())
                    .and_then(|r| r.slots)
                    .and_then(|s| s.main)
                    .and_then(|m| m.content)
                    .unwrap_or_default();

                if !content.to_lowercase().contains("infobox medabot") {
                    continue;
                }

                let model_code = extract_field(&content, "modelno", &ref_re, &tag_re, &link_re)
                    .or_else(|| extract_field(&content, "code", &ref_re, &tag_re, &link_re))
                    .unwrap_or_else(|| "MEDA".to_string());
                let motif = extract_field(&content, "type", &ref_re, &tag_re, &link_re);
                let gender = extract_field(&content, "gender", &ref_re, &tag_re, &link_re);
                let head = extract_field(&content, "headpart", &ref_re, &tag_re, &link_re);
                let right_arm = extract_field(&content, "rightpart", &ref_re, &tag_re, &link_re);
                let left_arm = extract_field(&content, "leftpart", &ref_re, &tag_re, &link_re);
                let legs = extract_field(&content, "legpart", &ref_re, &tag_re, &link_re);
                let leg_type = extract_field(&content, "legtype", &ref_re, &tag_re, &link_re)
                    .or_else(|| extract_field(&content, "movement", &ref_re, &tag_re, &link_re));

                let mut tags = Vec::new();
                if let Some(ref m) = motif {
                    tags.push(m.clone());
                }
                if let Some(ref lt) = leg_type {
                    tags.push(lt.clone());
                }
                if model_code.len() >= 3 && model_code != "MEDA" {
                    let prefix: String = model_code.chars().take(3).collect();
                    tags.push(prefix.to_uppercase());
                }

                let slug = title
                    .to_lowercase()
                    .replace(|c: char| !c.is_alphanumeric(), "-")
                    .trim_matches('-')
                    .to_string();

                let extra_files: Vec<String> = page
                    .images
                    .into_iter()
                    .map(|i| i.title)
                    .filter(|t| is_useful_wiki_file(t))
                    .take(6)
                    .collect();

                for ft in &extra_files {
                    if !all_file_titles.contains(ft) {
                        all_file_titles.push(ft.clone());
                    }
                }

                raw_entries.push((
                    Creature {
                        id: format!("meda:{slug}"),
                        franchise: Franchise::Medabots,
                        name: title,
                        alt_name: motif,
                        dex_number: if model_code == "MEDA" {
                            None
                        } else {
                            Some(model_code.clone())
                        },
                        image,
                        secondary_image: None,
                        tags,
                        gallery: Vec::new(),
                        details: FranchiseDetails::Medabots {
                            model_code,
                            gender,
                            head,
                            right_arm,
                            left_arm,
                            legs,
                            leg_type,
                        },
                    },
                    extra_files,
                ));
            }
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }

    let url_map = resolve_file_urls(client, &all_file_titles).await;
    println!("   Medabot gallery files resolved: {}/{}", url_map.len(), all_file_titles.len());

    let mut creatures = Vec::with_capacity(raw_entries.len());
    for (mut c, files) in raw_entries {
        for ft in files {
            if let Some(u) = url_map.get(&ft) {
                if u != &c.image && !c.gallery.iter().any(|g| g.url == *u) {
                    let clean_lbl = ft
                        .trim_start_matches("File:")
                        .split('.')
                        .next()
                        .unwrap_or("Arte")
                        .replace('_', " ");
                    c.gallery.push(GalleryImage {
                        label: clean_lbl,
                        url: u.clone(),
                    });
                }
            }
        }
        creatures.push(c);
    }

    creatures.sort_by(|a, b| a.id.cmp(&b.id));
    creatures.dedup_by(|a, b| a.id == b.id);
    Ok(creatures)
}

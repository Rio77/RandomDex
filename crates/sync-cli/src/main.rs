mod digimon;
mod medabots;
mod monster_hunter;
mod pokemon;
mod yugioh;

use anyhow::{bail, Context, Result};
use chrono::Utc;
use clap::{Parser, ValueEnum};
use randomdex_core::{CatalogManifest, Creature, Franchise, FranchiseCatalogInfo};
use reqwest::Client;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum TargetFranchise {
    All,
    Pokemon,
    Digimon,
    Yugioh,
    Medabots,
    MonsterHunter,
}

#[derive(Debug, Parser)]
#[command(name = "randomdex-sync", about = "Synchronizes RandomDex V2 static JSON catalogs")]
struct Args {
    #[arg(long, default_value = "public/data")]
    out: PathBuf,

    #[arg(long, value_enum, default_value_t = TargetFranchise::All)]
    franchise: TargetFranchise,

    #[arg(long, default_value_t = 20)]
    concurrency: usize,
}

fn build_client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent("RandomDexSync/2.0 (https://github.com/Rio77/RandomDex)")
        .timeout(Duration::from_secs(45))
        .connect_timeout(Duration::from_secs(15))
        .build()?)
}

fn min_sanity_count(franchise: Franchise) -> usize {
    match franchise {
        Franchise::Pokemon => 1000,
        Franchise::Digimon => 1000,
        Franchise::YuGiOh => 5000,
        Franchise::Medabots => 100,
        Franchise::MonsterHunter => 100,
    }
}

async fn write_catalog_atomic(out_dir: &Path, franchise: Franchise, items: &[Creature]) -> Result<()> {
    let min_expected = min_sanity_count(franchise);
    if items.len() < min_expected {
        bail!(
            "{} returned only {} entries (minimum expected: {}). Refusing to overwrite existing catalog.",
            franchise.display_name(),
            items.len(),
            min_expected
        );
    }

    let file_name = format!("{}.json", franchise.slug());
    let target = out_dir.join(&file_name);
    let tmp = out_dir.join(format!("{file_name}.tmp"));
    let json = serde_json::to_vec(items)?;
    tokio::fs::write(&tmp, &json)
        .await
        .with_context(|| format!("writing {}", tmp.display()))?;
    tokio::fs::rename(&tmp, &target)
        .await
        .with_context(|| format!("renaming {} -> {}", tmp.display(), target.display()))?;

    println!(
        "[OK] {} -> {} ({} entries, {:.1} KB)",
        franchise.display_name(),
        target.display(),
        items.len(),
        json.len() as f64 / 1024.0
    );
    Ok(())
}

async fn update_manifest(out_dir: &Path, updated: &[(Franchise, usize)]) -> Result<()> {
    let manifest_path = out_dir.join("manifest.json");
    let now = Utc::now().to_rfc3339();

    let mut franchises: HashMap<Franchise, FranchiseCatalogInfo> = if manifest_path.exists() {
        let raw = tokio::fs::read_to_string(&manifest_path).await?;
        serde_json::from_str::<CatalogManifest>(&raw)
            .map(|m| m.franchises)
            .unwrap_or_default()
    } else {
        HashMap::new()
    };

    for &(f, count) in updated {
        franchises.insert(
            f,
            FranchiseCatalogInfo {
                count,
                file: f.data_file().to_string(),
                updated_at: now.clone(),
            },
        );
    }

    let total: usize = franchises.values().map(|v| v.count).sum();
    let manifest = CatalogManifest {
        version: 2,
        updated_at: now,
        total,
        franchises,
    };

    let tmp = out_dir.join("manifest.json.tmp");
    let target = out_dir.join("manifest.json");
    tokio::fs::write(&tmp, serde_json::to_vec_pretty(&manifest)?).await?;
    tokio::fs::rename(&tmp, &target).await?;
    println!("[OK] manifest.json updated (total: {} entries)", total);
    Ok(())
}

async fn run_one(client: &Client, f: Franchise, concurrency: usize) -> Result<Vec<Creature>> {
    println!("[..] Fetching {}...", f.display_name());
    let mut items = match f {
        Franchise::Pokemon => pokemon::fetch_all(client).await?,
        Franchise::Digimon => digimon::fetch_all(client, concurrency).await?,
        Franchise::YuGiOh => yugioh::fetch_all(client).await?,
        Franchise::Medabots => medabots::fetch_all(client).await?,
        Franchise::MonsterHunter => monster_hunter::fetch_all(client).await?,
    };
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(items)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    tokio::fs::create_dir_all(&args.out).await?;
    let client = build_client()?;

    let targets: Vec<Franchise> = match args.franchise {
        TargetFranchise::All => Franchise::ALL.to_vec(),
        TargetFranchise::Pokemon => vec![Franchise::Pokemon],
        TargetFranchise::Digimon => vec![Franchise::Digimon],
        TargetFranchise::Yugioh => vec![Franchise::YuGiOh],
        TargetFranchise::Medabots => vec![Franchise::Medabots],
        TargetFranchise::MonsterHunter => vec![Franchise::MonsterHunter],
    };

    let mut updated = Vec::new();
    let mut errors = Vec::new();

    for f in targets {
        match run_one(&client, f, args.concurrency).await {
            Ok(items) => {
                if let Err(e) = write_catalog_atomic(&args.out, f, &items).await {
                    eprintln!("[ERR] {}: {e:#}", f.display_name());
                    errors.push(format!("{}: {e:#}", f.display_name()));
                } else {
                    updated.push((f, items.len()));
                }
            }
            Err(e) => {
                eprintln!("[ERR] {}: {e:#}", f.display_name());
                errors.push(format!("{}: {e:#}", f.display_name()));
            }
        }
    }

    if !updated.is_empty() {
        update_manifest(&args.out, &updated).await?;
    }

    if !errors.is_empty() {
        bail!("One or more franchises failed:\n{}", errors.join("\n"));
    }

    Ok(())
}

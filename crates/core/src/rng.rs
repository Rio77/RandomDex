use crate::filters::RollFilter;
use crate::model::{Creature, Franchise};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;

pub fn generate_random_seed() -> u64 {
    let mut bytes = [0u8; 8];
    let _ = getrandom::getrandom(&mut bytes);
    let val = u64::from_le_bytes(bytes);
    if val == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        val
    }
}

#[derive(Debug, Clone)]
pub struct SeededRoller {
    seed: u64,
    rng: SmallRng,
}

impl SeededRoller {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            seed,
            rng: SmallRng::seed_from_u64(seed),
        }
    }

    pub fn from_entropy() -> Self {
        Self::from_seed(generate_random_seed())
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn roll_chance(&mut self, probability: f64) -> bool {
        if probability <= 0.0 {
            return false;
        }
        if probability >= 1.0 {
            return true;
        }
        self.rng.gen_bool(probability)
    }

    /// Picks a creature index fairly from `candidates`.
    /// When multiple franchises are present, selects a franchise proportionally to
    /// `filter.weight_for(franchise)` (equal weight = fair balance across active universes),
    /// then picks uniformly within that franchise's filtered candidates.
    pub fn pick_weighted_index(
        &mut self,
        creatures: &[Creature],
        candidates: &[usize],
        filter: &RollFilter,
    ) -> Option<usize> {
        if candidates.is_empty() {
            return None;
        }
        if candidates.len() == 1 {
            return Some(candidates[0]);
        }

        let mut buckets: HashMap<Franchise, Vec<usize>> = HashMap::new();
        for &idx in candidates {
            buckets.entry(creatures[idx].franchise).or_default().push(idx);
        }

        if buckets.len() == 1 {
            let pick = self.rng.gen_range(0..candidates.len());
            return Some(candidates[pick]);
        }

        let mut active: Vec<(Franchise, f64)> = Franchise::ALL
            .iter()
            .filter_map(|&f| {
                if buckets.contains_key(&f) {
                    Some((f, filter.weight_for(f)))
                } else {
                    None
                }
            })
            .collect();

        let total_weight: f64 = active.iter().map(|(_, w)| *w).sum();
        if total_weight <= 0.0 {
            for (_, w) in &mut active {
                *w = 1.0;
            }
        }
        let norm_total: f64 = active.iter().map(|(_, w)| *w).sum();
        let mut cursor = self.rng.gen_range(0.0..norm_total);
        let mut chosen_franchise = active[0].0;
        for (f, w) in active {
            if cursor <= w {
                chosen_franchise = f;
                break;
            }
            cursor -= w;
        }

        let pool = buckets.get(&chosen_franchise)?;
        let pick = self.rng.gen_range(0..pool.len());
        Some(pool[pick])
    }

    pub fn build_reel(&mut self, pool: &[usize], winner_idx: usize, count: usize, landing_pos: usize) -> Vec<usize> {
        build_reel_candidates(pool, winner_idx, count, landing_pos, &mut self.rng)
    }

    /// Builds a reel whose filler cards respect the active franchise weights so
    /// high-count franchises (like Yu-Gi-Oh!) don't dominate the visual spin.
    pub fn build_weighted_reel(
        &mut self,
        creatures: &[Creature],
        candidates: &[usize],
        filter: &RollFilter,
        winner_idx: usize,
        count: usize,
        landing_pos: usize,
    ) -> Vec<usize> {
        if count == 0 {
            return Vec::new();
        }
        let safe_landing = landing_pos.min(count - 1);
        let mut reel = Vec::with_capacity(count);
        for i in 0..count {
            if i == safe_landing {
                reel.push(winner_idx);
            } else {
                let mut pick = self
                    .pick_weighted_index(creatures, candidates, filter)
                    .unwrap_or(winner_idx);
                if candidates.len() > 1 {
                    if let Some(&prev) = reel.last() {
                        if pick == prev {
                            pick = self
                                .pick_weighted_index(creatures, candidates, filter)
                                .unwrap_or(pick);
                        }
                    }
                }
                reel.push(pick);
            }
        }
        reel
    }
}

pub fn build_reel_candidates<R: Rng + ?Sized>(
    pool: &[usize],
    winner_idx: usize,
    count: usize,
    landing_pos: usize,
    rng: &mut R,
) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    let safe_landing = landing_pos.min(count - 1);
    let mut reel = Vec::with_capacity(count);
    for i in 0..count {
        if i == safe_landing {
            reel.push(winner_idx);
        } else if pool.is_empty() {
            reel.push(winner_idx);
        } else {
            let mut pick = pool[rng.gen_range(0..pool.len())];
            // Avoid repeating the exact same adjacent item when pool allows it
            if pool.len() > 1 {
                if let Some(&prev) = reel.last() {
                    if pick == prev {
                        pick = pool[(rng.gen_range(0..pool.len() - 1) + 1) % pool.len()];
                    }
                }
            }
            reel.push(pick);
        }
    }
    reel
}

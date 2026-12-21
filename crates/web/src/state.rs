use crate::audio;
use crate::i18n::{t, Language};
use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use randomdex_core::{
    filter_creatures, generate_random_seed, Blueprint, BlueprintTemplate, CatalogManifest,
    Creature, Franchise, GalleryImage, RollFilter, SavedBlueprint, SeededRoller,
};
use serde::Deserialize;
use std::collections::HashMap;
use wasm_bindgen_futures::spawn_local;

const KEY_BLUEPRINT: &str = "randomdex_v2_blueprint";
const KEY_BLUEPRINT_TABS: &str = "randomdex_v2_blueprint_tabs";
const KEY_SAVED: &str = "randomdex_v2_saved";
const KEY_FILTER: &str = "randomdex_v2_filter";
const KEY_YGO_URL: &str = "randomdex_v2_ygo_base_url";
const KEY_YGO_DIRECT: &str = "randomdex_v2_ygo_direct";
const KEY_AUDIO: &str = "randomdex_v2_audio";
const KEY_TURBO: &str = "randomdex_v2_turbo";
const KEY_LANG: &str = "randomdex_v2_lang";
const KEY_AUTO_ASSIGN: &str = "randomdex_v2_auto_assign";
const KEY_OFFLINE_IMG_CACHE: &str = "randomdex_v2_offline_img_cache";
const DEFAULT_YGO_R2_URL: &str = "https://randomdex-ygo-proxy.r2-ygo-proxy.workers.dev";
const REMOTE_DATA_BASES: [&str; 2] = [
    "https://fuku3d.tech",
    "https://raw.githubusercontent.com/Rio77/RandomDex/main/public",
];

#[derive(Debug, Clone, Deserialize)]
struct AppConfig {
    #[serde(rename = "ygoImageBaseUrl", default)]
    ygo_image_base_url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReelPhase {
    Idle,
    Rolling,
    Revealing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightboxState {
    pub images: Vec<GalleryImage>,
    pub index: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct AppState {
    pub lang: RwSignal<Language>,
    pub creatures: RwSignal<Vec<Creature>>,
    pub id_to_idx: RwSignal<HashMap<String, usize>>,
    pub manifest: RwSignal<Option<CatalogManifest>>,
    pub loading_progress: RwSignal<u8>,
    pub load_error: RwSignal<Option<String>>,

    pub filter: RwSignal<RollFilter>,
    pub blueprint_open: RwSignal<bool>,
    pub auto_assign: RwSignal<bool>,
    pub blueprint: RwSignal<Blueprint>,
    pub blueprint_tabs: RwSignal<HashMap<BlueprintTemplate, Blueprint>>,
    pub saved_blueprints: RwSignal<Vec<SavedBlueprint>>,
    pub target_slot: RwSignal<Option<usize>>,

    pub current_id: RwSignal<Option<String>>,
    pub use_secondary_img: RwSignal<bool>,
    pub reveal_nonce: RwSignal<u64>,
    pub pending_assign_id: RwSignal<Option<String>>,
    pub pending_assign_shiny: RwSignal<bool>,

    pub reel_phase: RwSignal<ReelPhase>,
    pub reel_items: RwSignal<Vec<usize>>,
    pub reel_winner_pos: RwSignal<usize>,
    pub reel_winner_shiny: RwSignal<bool>,
    pub reel_shifted: RwSignal<bool>,
    pub reel_browse_offset: RwSignal<i32>,
    pub selected_reel_pos: RwSignal<Option<usize>>,
    pub last_rolled_slot: RwSignal<Option<usize>>,
    pub roll_token: RwSignal<u64>,
    pub is_batch_rolling: RwSignal<bool>,

    pub audio_enabled: RwSignal<bool>,
    pub turbo_mode: RwSignal<bool>,
    pub ygo_base_url: RwSignal<String>,
    pub ygo_allow_direct_preview: RwSignal<bool>,

    pub search_open: RwSignal<bool>,
    pub filter_open: RwSignal<bool>,
    pub saved_open: RwSignal<bool>,
    pub gallery_open: RwSignal<bool>,
    pub android_modal_open: RwSignal<bool>,
    pub offline_modal_open: RwSignal<bool>,
    pub offline_img_cache: RwSignal<bool>,
    pub cache_stats_count: RwSignal<u32>,
    pub cache_stats_bytes: RwSignal<u64>,
    pub pwa_installable: RwSignal<bool>,
    pub is_standalone_pwa: bool,
    pub is_android_app: bool,
    pub lightbox: RwSignal<Option<LightboxState>>,
    pub toast: RwSignal<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        let shared_bp = read_blueprint_from_hash();
        let open_bp_initially = shared_bp.is_some();

        let initial_bp = shared_bp
            .or_else(|| LocalStorage::get::<Blueprint>(KEY_BLUEPRINT).ok())
            .unwrap_or_else(|| {
                Blueprint::from_template(BlueprintTemplate::ClassicAnatomy, generate_random_seed())
            });

        let mut tabs_map = LocalStorage::get::<HashMap<BlueprintTemplate, Blueprint>>(KEY_BLUEPRINT_TABS)
            .unwrap_or_default();
        tabs_map
            .entry(initial_bp.template)
            .or_insert_with(|| initial_bp.clone());
        if open_bp_initially {
            tabs_map.insert(initial_bp.template, initial_bp.clone());
        }

        let saved_list = LocalStorage::get::<Vec<SavedBlueprint>>(KEY_SAVED).unwrap_or_default();
        let initial_filter = LocalStorage::get::<RollFilter>(KEY_FILTER).unwrap_or_default();
        let stored_ygo_url = LocalStorage::get::<String>(KEY_YGO_URL).unwrap_or_default();
        let ygo_url = if stored_ygo_url.trim().is_empty() {
            DEFAULT_YGO_R2_URL.to_string()
        } else {
            stored_ygo_url
        };
        let ygo_direct = LocalStorage::get::<bool>(KEY_YGO_DIRECT).unwrap_or(false);
        let audio = LocalStorage::get::<bool>(KEY_AUDIO).unwrap_or(true);
        let turbo = LocalStorage::get::<bool>(KEY_TURBO).unwrap_or(false);
        let lang = LocalStorage::get::<Language>(KEY_LANG).unwrap_or(Language::Es);
        let initial_auto = if open_bp_initially {
            true
        } else {
            LocalStorage::get::<bool>(KEY_AUTO_ASSIGN).unwrap_or(false)
        };
        let is_android_app = detect_android_app();
        let offline_img_cache = LocalStorage::get::<bool>(KEY_OFFLINE_IMG_CACHE).unwrap_or(false);
        let is_standalone_pwa = js_bool_call("rdxIsStandalone");
        let pwa_installable = js_bool_call("rdxCanInstallPwa");

        let state = Self {
            lang: RwSignal::new(lang),
            creatures: RwSignal::new(Vec::new()),
            id_to_idx: RwSignal::new(HashMap::new()),
            manifest: RwSignal::new(None),
            loading_progress: RwSignal::new(0),
            load_error: RwSignal::new(None),
            filter: RwSignal::new(initial_filter),
            blueprint_open: RwSignal::new(open_bp_initially),
            auto_assign: RwSignal::new(initial_auto),
            blueprint: RwSignal::new(initial_bp),
            blueprint_tabs: RwSignal::new(tabs_map),
            saved_blueprints: RwSignal::new(saved_list),
            target_slot: RwSignal::new(None),
            current_id: RwSignal::new(None),
            use_secondary_img: RwSignal::new(false),
            reveal_nonce: RwSignal::new(0),
            pending_assign_id: RwSignal::new(None),
            pending_assign_shiny: RwSignal::new(false),
            reel_phase: RwSignal::new(ReelPhase::Idle),
            reel_items: RwSignal::new(Vec::new()),
            reel_winner_pos: RwSignal::new(20),
            reel_winner_shiny: RwSignal::new(false),
            reel_shifted: RwSignal::new(false),
            reel_browse_offset: RwSignal::new(0),
            selected_reel_pos: RwSignal::new(None),
            last_rolled_slot: RwSignal::new(None),
            roll_token: RwSignal::new(0),
            is_batch_rolling: RwSignal::new(false),
            audio_enabled: RwSignal::new(audio),
            turbo_mode: RwSignal::new(turbo),
            ygo_base_url: RwSignal::new(ygo_url),
            ygo_allow_direct_preview: RwSignal::new(ygo_direct),
            search_open: RwSignal::new(false),
            filter_open: RwSignal::new(false),
            saved_open: RwSignal::new(false),
            gallery_open: RwSignal::new(false),
            android_modal_open: RwSignal::new(false),
            offline_modal_open: RwSignal::new(false),
            offline_img_cache: RwSignal::new(offline_img_cache),
            cache_stats_count: RwSignal::new(0),
            cache_stats_bytes: RwSignal::new(0),
            pwa_installable: RwSignal::new(pwa_installable),
            is_standalone_pwa,
            is_android_app,
            lightbox: RwSignal::new(None),
            toast: RwSignal::new(None),
        };

        Effect::new(move |_| {
            let l = state.lang.get();
            let _ = LocalStorage::set(KEY_LANG, l);
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(root) = doc.document_element() {
                    let _ = root.set_attribute("lang", if l.is_en() { "en" } else { "es" });
                }
            }
        });
        Effect::new(move |_| {
            let bp = state.blueprint.get();
            let _ = LocalStorage::set(KEY_BLUEPRINT, &bp);
            state.blueprint_tabs.update(|tabs| {
                tabs.insert(bp.template, bp);
            });
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_BLUEPRINT_TABS, state.blueprint_tabs.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_SAVED, state.saved_blueprints.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_FILTER, state.filter.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_YGO_URL, state.ygo_base_url.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_YGO_DIRECT, state.ygo_allow_direct_preview.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_AUDIO, state.audio_enabled.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_TURBO, state.turbo_mode.get());
        });
        Effect::new(move |_| {
            let _ = LocalStorage::set(KEY_AUTO_ASSIGN, state.auto_assign.get());
        });
        Effect::new(move |_| {
            let enabled = state.offline_img_cache.get();
            let _ = LocalStorage::set(KEY_OFFLINE_IMG_CACHE, enabled);
            js_set_image_cache(enabled);
        });

        state
    }

    pub fn refresh_cache_stats(&self) {
        let count_sig = self.cache_stats_count;
        let bytes_sig = self.cache_stats_bytes;
        spawn_local(async move {
            let Some(win) = web_sys::window() else { return };
            let Ok(func_val) = js_sys::Reflect::get(&win, &"rdxGetImageCacheStats".into()) else { return };
            let Ok(func) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(func_val) else { return };
            let Ok(prom_val) = func.call0(&win) else { return };
            let Ok(prom) = wasm_bindgen::JsCast::dyn_into::<js_sys::Promise>(prom_val) else { return };
            if let Ok(res_val) = wasm_bindgen_futures::JsFuture::from(prom).await {
                if let Some(json_str) = res_val.as_string() {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json_str) {
                        count_sig.set(v.get("count").and_then(|x| x.as_u64()).unwrap_or(0) as u32);
                        bytes_sig.set(v.get("bytes").and_then(|x| x.as_u64()).unwrap_or(0));
                    }
                }
            }
        });
    }

    pub fn clear_image_cache(&self) {
        let count_sig = self.cache_stats_count;
        let bytes_sig = self.cache_stats_bytes;
        let lang = self.lang.get_untracked();
        let state = *self;
        spawn_local(async move {
            let Some(win) = web_sys::window() else { return };
            if let Ok(func_val) = js_sys::Reflect::get(&win, &"rdxClearImageCache".into()) {
                if let Ok(func) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(func_val) {
                    if let Ok(prom_val) = func.call0(&win) {
                        if let Ok(prom) = wasm_bindgen::JsCast::dyn_into::<js_sys::Promise>(prom_val) {
                            let _ = wasm_bindgen_futures::JsFuture::from(prom).await;
                        }
                    }
                }
            }
            count_sig.set(0);
            bytes_sig.set(0);
            state.show_toast(
                t(lang, "Caché de imágenes vaciada", "Image cache cleared").to_string(),
            );
        });
    }

    pub fn init_on_mount(self) {
        spawn_local(async move {
            if let Ok(resp) = Request::get("config.json").send().await {
                if resp.ok() {
                    if let Ok(cfg) = resp.json::<AppConfig>().await {
                        if self.ygo_base_url.get_untracked().trim().is_empty()
                            && !cfg.ygo_image_base_url.trim().is_empty()
                        {
                            self.ygo_base_url.set(cfg.ygo_image_base_url);
                        }
                    }
                }
            }

            let lang = self.lang.get_untracked();
            let manifest_resp = match Request::get("data/manifest.json").send().await {
                Ok(r) if r.ok() => r,
                Ok(r) => {
                    self.load_error.set(Some(format!(
                        "{} (HTTP {})",
                        t(lang, "No se pudo cargar data/manifest.json", "Failed to load data/manifest.json"),
                        r.status()
                    )));
                    return;
                }
                Err(e) => {
                    self.load_error.set(Some(format!(
                        "{}: {e}",
                        t(lang, "Error de red al cargar manifest.json", "Network error loading manifest.json")
                    )));
                    return;
                }
            };

            let mut manifest = match manifest_resp.json::<CatalogManifest>().await {
                Ok(m) => m,
                Err(e) => {
                    self.load_error
                        .set(Some(format!("manifest.json inválido: {e}")));
                    return;
                }
            };

            // Inside Android APK, compare remote updated_at so weekly new creatures
            // load automatically without having to rebuild/reinstall the APK.
            let mut remote_source: Option<(String, CatalogManifest)> = None;
            if self.is_android_app {
                for base in REMOTE_DATA_BASES {
                    let url = format!("{base}/data/manifest.json");
                    if let Ok(resp) = Request::get(&url).send().await {
                        if resp.ok() {
                            if let Ok(rm) = resp.json::<CatalogManifest>().await {
                                remote_source = Some((base.to_string(), rm));
                                break;
                            }
                        }
                    }
                }
            }

            self.manifest.set(Some(manifest.clone()));

            let mut all_creatures: Vec<Creature> = Vec::new();
            let mut failed_any = Vec::new();
            let mut updated_remote_count = 0usize;
            let total_files = Franchise::ALL.len();

            for (i, franchise) in Franchise::ALL.iter().enumerate() {
                let path = franchise.data_file();
                let mut loaded_list: Option<Vec<Creature>> = None;

                if let Some((ref base, ref rm)) = remote_source {
                    if let Some(r_info) = rm.franchises.get(franchise) {
                        let l_info = manifest.franchises.get(franchise);
                        let is_newer = match l_info {
                            Some(li) => {
                                r_info.updated_at != li.updated_at || r_info.count != li.count
                            }
                            None => true,
                        };
                        if is_newer {
                            let remote_url = format!("{base}/{path}");
                            if let Ok(resp) = Request::get(&remote_url).send().await {
                                if resp.ok() {
                                    if let Ok(list) = resp.json::<Vec<Creature>>().await {
                                        loaded_list = Some(list);
                                        manifest.franchises.insert(*franchise, r_info.clone());
                                        updated_remote_count += 1;
                                    }
                                }
                            }
                        }
                    }
                }

                if loaded_list.is_none() {
                    match Request::get(path).send().await {
                        Ok(resp) if resp.ok() => match resp.json::<Vec<Creature>>().await {
                            Ok(list) => loaded_list = Some(list),
                            Err(e) => failed_any.push(format!("{} ({e})", franchise.display_name())),
                        },
                        _ => failed_any.push(franchise.display_name().to_string()),
                    }
                }

                if let Some(mut list) = loaded_list {
                    all_creatures.append(&mut list);
                }

                let pct = (((i + 1) * 100) / total_files) as u8;
                self.loading_progress.set(pct);
            }

            manifest.total = all_creatures.len();
            self.manifest.set(Some(manifest));

            let mut map = HashMap::with_capacity(all_creatures.len());
            for (idx, c) in all_creatures.iter().enumerate() {
                map.insert(c.id.clone(), idx);
            }
            self.id_to_idx.set(map);
            self.creatures.set(all_creatures);
            self.loading_progress.set(100);

            if updated_remote_count > 0 {
                let l = self.lang.get_untracked();
                self.show_toast(
                    t(
                        l,
                        "Catálogos actualizados automáticamente",
                        "Catalogs updated automatically",
                    )
                    .to_string(),
                );
            }

            if !failed_any.is_empty() {
                self.load_error.set(Some(format!(
                    "{}: {}",
                    t(self.lang.get_untracked(), "Algunos catálogos no se pudieron cargar", "Some catalogs failed to load"),
                    failed_any.join(", ")
                )));
            }
        });
    }

    pub fn switch_template(&self, target: BlueprintTemplate) {
        let current = self.blueprint.get_untracked();
        if current.template == target {
            return;
        }
        let mut next_bp = None;
        self.blueprint_tabs.update(|tabs| {
            tabs.insert(current.template, current.clone());
            next_bp = tabs.get(&target).cloned();
        });
        let loaded = next_bp.unwrap_or_else(|| Blueprint::from_template(target, generate_random_seed()));
        self.blueprint.set(loaded);
        self.target_slot.set(None);
        self.last_rolled_slot.set(None);
    }

    pub fn open_single_lightbox(&self, url: String, label: String) {
        self.lightbox.set(Some(LightboxState {
            images: vec![GalleryImage { label, url }],
            index: 0,
        }));
    }

    pub fn open_gallery_lightbox(&self, images: Vec<GalleryImage>, index: usize) {
        if images.is_empty() {
            return;
        }
        let safe_idx = index.min(images.len() - 1);
        self.lightbox.set(Some(LightboxState {
            images,
            index: safe_idx,
        }));
    }

    pub fn step_lightbox(&self, delta: isize) {
        self.lightbox.update(|opt| {
            if let Some(lb) = opt.as_mut() {
                if lb.images.len() > 1 {
                    let len = lb.images.len() as isize;
                    lb.index = ((lb.index as isize + delta).rem_euclid(len)) as usize;
                }
            }
        });
    }

    pub fn current_creature(&self) -> Option<Creature> {
        let id = self.current_id.get()?;
        let map = self.id_to_idx.get();
        let idx = *map.get(&id)?;
        let list = self.creatures.get();
        list.get(idx).cloned()
    }

    pub fn get_creature_by_id(&self, id: &str) -> Option<Creature> {
        let idx = *self.id_to_idx.get().get(id)?;
        self.creatures.get().get(idx).cloned()
    }

    pub fn inspect_creature(&self, id: String) {
        self.inspect_creature_variant(id, false);
    }

    pub fn inspect_creature_variant(&self, id: String, is_shiny: bool) {
        self.current_id.set(Some(id));
        self.use_secondary_img.set(is_shiny);
        self.reveal_nonce.update(|n| *n += 1);
        self.reel_phase.set(ReelPhase::Revealing);
    }

    pub fn pick_reel_option(&self, pos: usize, creature_id: String, creature_name: String) {
        if self.reel_phase.get_untracked() == ReelPhase::Rolling {
            return;
        }
        let lang = self.lang.get_untracked();
        self.selected_reel_pos.set(Some(pos));
        self.inspect_creature(creature_id.clone());

        if self.auto_assign.get_untracked() {
            if let Some(slot_idx) = self.last_rolled_slot.get_untracked() {
                let mut updated = false;
                self.blueprint.update(|bp| {
                    if let Some(slot) = bp.slots.get_mut(slot_idx) {
                        if !slot.locked {
                            slot.creature_id = Some(creature_id);
                            slot.shiny = false;
                            updated = true;
                        }
                    }
                });
                if updated {
                    self.show_toast(format!(
                        "{} «{creature_name}»",
                        t(lang, "Cambiado desde la ruleta a", "Swapped from reel to")
                    ));
                    return;
                }
            }
        }
        self.show_toast(format!("{} «{creature_name}»", t(lang, "Mostrando", "Showing")));
    }

    pub fn assign_creature_to_slot(&self, slot_idx: usize, creature_id: String, is_shiny: bool) {
        self.blueprint.update(|bp| {
            if let Some(slot) = bp.slots.get_mut(slot_idx) {
                slot.creature_id = Some(creature_id);
                slot.shiny = is_shiny;
            }
        });
        let lang = self.lang.get_untracked();
        if let Some(name) = self
            .blueprint
            .get_untracked()
            .slots
            .get(slot_idx)
            .map(|s| crate::i18n::translate_slot_label(lang, &s.label))
        {
            self.show_toast(format!("{} «{name}»", t(lang, "Asignado a", "Assigned to")));
        }
    }

    pub fn start_assign_creature(&self, creature_id: String, creature_name: String, is_shiny: bool) {
        self.pending_assign_id.set(Some(creature_id));
        self.pending_assign_shiny.set(is_shiny);
        self.blueprint_open.set(true);
        let lang = self.lang.get_untracked();
        self.show_toast(format!(
            "{} «{creature_name}»",
            t(lang, "Toca una parte para asignar", "Tap a slot to assign")
        ));
    }

    pub fn complete_pending_assign(&self, slot_idx: usize) {
        let Some(cid) = self.pending_assign_id.get_untracked() else {
            return;
        };
        let is_shiny = self.pending_assign_shiny.get_untracked();
        let is_locked = self
            .blueprint
            .get_untracked()
            .slots
            .get(slot_idx)
            .map(|s| s.locked)
            .unwrap_or(true);
        if is_locked {
            let lang = self.lang.get_untracked();
            self.show_toast(
                t(
                    lang,
                    "Ese slot está bloqueado. Elige uno desbloqueado.",
                    "That slot is locked. Pick an unlocked slot.",
                )
                .to_string(),
            );
            return;
        }
        self.pending_assign_id.set(None);
        self.pending_assign_shiny.set(false);
        self.assign_creature_to_slot(slot_idx, cid, is_shiny);
    }

    pub fn show_toast(&self, msg: String) {
        let toast_sig = self.toast;
        toast_sig.set(Some(msg.clone()));
        spawn_local(async move {
            TimeoutFuture::new(2600).await;
            if toast_sig.get_untracked().as_deref() == Some(msg.as_str()) {
                toast_sig.set(None);
            }
        });
    }

    pub fn skip_roll(&self) {
        if self.reel_phase.get_untracked() != ReelPhase::Rolling {
            return;
        }
        let token = self.roll_token.get_untracked() + 1;
        self.roll_token.set(token);
        let winner_pos = self.reel_winner_pos.get_untracked();
        if let Some(&winner_idx) = self.reel_items.get_untracked().get(winner_pos) {
            let list = self.creatures.get_untracked();
            if let Some(winner) = list.get(winner_idx) {
                let wid = winner.id.clone();
                let winner_shiny = self.reel_winner_shiny.get_untracked();
                let assign_slot = if self.auto_assign.get_untracked() {
                    self.target_slot
                        .get_untracked()
                        .or_else(|| self.blueprint.get_untracked().first_empty_unlocked_index())
                } else {
                    None
                };
                self.reel_shifted.set(true);
                self.reel_browse_offset.set(0);
                self.selected_reel_pos.set(Some(winner_pos));
                self.last_rolled_slot.set(assign_slot);
                self.current_id.set(Some(wid.clone()));
                self.use_secondary_img.set(winner_shiny);
                self.reveal_nonce.update(|n| *n += 1);
                self.reel_phase.set(ReelPhase::Revealing);
                if let Some(slot_idx) = assign_slot {
                    self.assign_slot_silent(slot_idx, wid, winner_shiny);
                    if !self.blueprint_open.get_untracked() {
                        let lang = self.lang.get_untracked();
                        if let Some(lbl) = self
                            .blueprint
                            .get_untracked()
                            .slots
                            .get(slot_idx)
                            .map(|s| crate::i18n::translate_slot_label(lang, &s.label))
                        {
                            self.show_toast(format!("Auto → «{lbl}»"));
                        }
                    }
                }
            }
        }
    }

    pub fn trigger_roll(self, explicit_slot: Option<usize>) {
        let creatures = self.creatures.get_untracked();
        if creatures.is_empty() {
            return;
        }

        let should_assign = explicit_slot.is_some() || self.auto_assign.get_untracked();
        let mut filter = self.filter.get_untracked();
        if should_assign && filter.avoid_duplicates {
            filter.exclude_ids = self.blueprint.get_untracked().assigned_ids();
        }
        let candidates = filter_creatures(&creatures, &filter);
        if candidates.is_empty() {
            let lang = self.lang.get_untracked();
            self.show_toast(
                t(
                    lang,
                    "Ninguna criatura coincide con los filtros actuales",
                    "No creatures match the current filters",
                )
                .to_string(),
            );
            return;
        }

        let mut roller = SeededRoller::from_entropy();
        let Some(winner_idx) = roller.pick_weighted_index(&creatures, &candidates, &filter) else {
            return;
        };
        let winner = creatures[winner_idx].clone();
        let winner_shiny = roll_is_shiny(&winner, &mut roller);
        let resolved_slot = if should_assign {
            explicit_slot.or_else(|| self.blueprint.get_untracked().first_empty_unlocked_index())
        } else {
            None
        };

        let instant = self.turbo_mode.get_untracked() || prefers_reduced_motion();
        let token = self.roll_token.get_untracked() + 1;
        self.roll_token.set(token);
        self.reel_browse_offset.set(0);
        self.reel_winner_shiny.set(winner_shiny);

        if instant {
            self.reel_items.set(vec![winner_idx]);
            self.reel_winner_pos.set(0);
            self.reel_shifted.set(true);
            self.selected_reel_pos.set(Some(0));
            self.last_rolled_slot.set(resolved_slot);
            self.current_id.set(Some(winner.id.clone()));
            self.use_secondary_img.set(winner_shiny);
            self.reveal_nonce.update(|n| *n += 1);
            self.reel_phase.set(ReelPhase::Revealing);
            audio::play_reveal_chime(self.audio_enabled.get_untracked(), winner.franchise);
            if let Some(slot_idx) = resolved_slot {
                self.assign_slot_silent(slot_idx, winner.id, winner_shiny);
                if !self.blueprint_open.get_untracked() {
                    let lang = self.lang.get_untracked();
                    if let Some(lbl) = self
                        .blueprint
                        .get_untracked()
                        .slots
                        .get(slot_idx)
                        .map(|s| crate::i18n::translate_slot_label(lang, &s.label))
                    {
                        self.show_toast(format!("Auto → «{lbl}»"));
                    }
                }
            }
            return;
        }

        let (reel_count, landing_pos) = if self.is_android_app {
            (21usize, 10usize)
        } else {
            (41usize, 20usize)
        };
        let reel =
            roller.build_weighted_reel(&creatures, &candidates, &filter, winner_idx, reel_count, landing_pos);
        self.reel_shifted.set(false);
        self.selected_reel_pos.set(None);
        self.reel_items.set(reel);
        self.reel_winner_pos.set(landing_pos);
        self.reel_phase.set(ReelPhase::Rolling);
        audio::play_reel_ticks(self.audio_enabled.get_untracked(), 2100.0);

        let wid = winner.id;
        let w_franchise = winner.franchise;

        spawn_local(async move {
            TimeoutFuture::new(35).await;
            if self.roll_token.get_untracked() != token {
                return;
            }
            self.reel_shifted.set(true);

            TimeoutFuture::new(2200).await;
            if self.roll_token.get_untracked() != token {
                return;
            }
            self.selected_reel_pos.set(Some(landing_pos));
            self.last_rolled_slot.set(resolved_slot);
            self.current_id.set(Some(wid.clone()));
            self.use_secondary_img.set(winner_shiny);
            self.reveal_nonce.update(|n| *n += 1);
            self.reel_phase.set(ReelPhase::Revealing);
            audio::play_reveal_chime(self.audio_enabled.get_untracked(), w_franchise);
            if let Some(slot_idx) = resolved_slot {
                self.assign_slot_silent(slot_idx, wid, winner_shiny);
                if !self.blueprint_open.get_untracked() {
                    let lang = self.lang.get_untracked();
                    if let Some(lbl) = self
                        .blueprint
                        .get_untracked()
                        .slots
                        .get(slot_idx)
                        .map(|s| crate::i18n::translate_slot_label(lang, &s.label))
                    {
                        self.show_toast(format!("Auto → «{lbl}»"));
                    }
                }
            }
        });
    }

    pub fn batch_roll_unlocked(self, only_empty: bool) {
        if self.is_batch_rolling.get_untracked() {
            return;
        }
        let creatures = self.creatures.get_untracked();
        if creatures.is_empty() {
            return;
        }

        let indices: Vec<usize> = self
            .blueprint
            .get_untracked()
            .slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                if !s.locked && (!only_empty || s.creature_id.is_none()) {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();

        if indices.is_empty() {
            let lang = self.lang.get_untracked();
            self.show_toast(
                t(
                    lang,
                    "No hay slots desbloqueados para completar",
                    "No unlocked slots to fill",
                )
                .to_string(),
            );
            return;
        }

        self.is_batch_rolling.set(true);
        let delay = if self.turbo_mode.get_untracked() || prefers_reduced_motion() {
            40
        } else {
            190
        };

        spawn_local(async move {
            let mut roller = SeededRoller::from_entropy();
            let mut last_f = None;
            for slot_idx in indices {
                let mut filter = self.filter.get_untracked();
                if filter.avoid_duplicates {
                    filter.exclude_ids = self.blueprint.get_untracked().assigned_ids();
                }
                let candidates = filter_creatures(&creatures, &filter);
                if let Some(w_idx) = roller.pick_weighted_index(&creatures, &candidates, &filter) {
                    let c = &creatures[w_idx];
                    let is_shiny = roll_is_shiny(c, &mut roller);
                    self.assign_slot_silent(slot_idx, c.id.clone(), is_shiny);
                    self.current_id.set(Some(c.id.clone()));
                    self.use_secondary_img.set(is_shiny);
                    self.reveal_nonce.update(|n| *n += 1);
                    self.reel_phase.set(ReelPhase::Revealing);
                    last_f = Some(c.franchise);
                }
                TimeoutFuture::new(delay).await;
            }
            if let Some(f) = last_f {
                audio::play_reveal_chime(self.audio_enabled.get_untracked(), f);
            }
            self.is_batch_rolling.set(false);
            let lang = self.lang.get_untracked();
            self.show_toast(t(lang, "¡Ensamble completado!", "Assembly complete!").to_string());
        });
    }

    fn assign_slot_silent(&self, slot_idx: usize, creature_id: String, is_shiny: bool) {
        self.blueprint.update(|bp| {
            if let Some(slot) = bp.slots.get_mut(slot_idx) {
                if !slot.locked {
                    slot.creature_id = Some(creature_id);
                    slot.shiny = is_shiny;
                }
            }
        });
    }

    pub fn save_current_blueprint(&self) {
        let bp = self.blueprint.get_untracked();
        let lang = self.lang.get_untracked();
        let locale = if lang.is_en() { "en-US" } else { "es-AR" };
        let entry = SavedBlueprint {
            id: format!("bp-{}", generate_random_seed()),
            saved_at: js_sys::Date::new_0()
                .to_locale_date_string(locale, &js_sys::Object::new())
                .into(),
            blueprint: bp,
        };
        self.saved_blueprints.update(|list| list.insert(0, entry));
        self.show_toast(
            t(lang, "Proyecto guardado en localStorage", "Project saved to localStorage").to_string(),
        );
    }

    pub fn share_blueprint_url(&self) {
        let lang = self.lang.get_untracked();
        let bp = self.blueprint.get_untracked();
        let Ok(encoded) = bp.encode_url_safe() else {
            self.show_toast(t(lang, "No se pudo codificar el Blueprint", "Failed to encode blueprint").to_string());
            return;
        };
        let Some(win) = web_sys::window() else { return };
        let origin = win.location().origin().unwrap_or_default();
        let path = win.location().pathname().unwrap_or_else(|_| "/".into());
        let url = format!("{origin}{path}#/forge?b={encoded}");
        let _ = win.location().set_hash(&format!("#/forge?b={encoded}"));

        let clipboard = win.navigator().clipboard();
        let _ = clipboard.write_text(&url);
        self.show_toast(
            t(
                lang,
                "Enlace compartible copiado al portapapeles",
                "Shareable link copied to clipboard",
            )
            .to_string(),
        );
    }
}

fn read_blueprint_from_hash() -> Option<Blueprint> {
    let hash = web_sys::window()?.location().hash().ok()?;
    let encoded = hash.split("?b=").nth(1)?;
    let encoded = encoded.split('&').next().unwrap_or(encoded);
    Blueprint::decode_url_safe(encoded).ok()
}

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

fn roll_is_shiny(creature: &Creature, roller: &mut SeededRoller) -> bool {
    creature.franchise == Franchise::Pokemon
        && creature.secondary_image.is_some()
        && roller.roll_chance(0.35)
}

fn js_bool_call(name: &str) -> bool {
    let Some(win) = web_sys::window() else { return false };
    let Ok(fv) = js_sys::Reflect::get(&win, &name.into()) else { return false };
    let Ok(f) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(fv) else { return false };
    f.call0(&win).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

fn js_set_image_cache(enabled: bool) {
    let Some(win) = web_sys::window() else { return };
    if let Ok(fv) = js_sys::Reflect::get(&win, &"rdxSetImageCache".into()) {
        if let Ok(f) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(fv) {
            let _ = f.call1(&win, &enabled.into());
        }
    }
}

fn detect_android_app() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    if let Ok(bridge) = js_sys::Reflect::get(&win, &"AndroidBridge".into()) {
        if !bridge.is_undefined() && !bridge.is_null() {
            return true;
        }
    }
    win.location()
        .hostname()
        .map(|h| h == "app.fuku3d.tech" || h == "appassets.androidplatform.net")
        .unwrap_or(false)
}

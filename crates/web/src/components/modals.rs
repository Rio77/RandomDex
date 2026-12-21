use crate::components::icons::{FranchiseIcon, IconDesktop};
use crate::i18n::t;
use crate::state::AppState;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use randomdex_core::{filter_creatures, search_creatures, Franchise, RollFilter};
use std::collections::HashSet;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const APK_DOWNLOAD_URL: &str =
    "https://github.com/Rio77/RandomDex/releases/latest/download/RandomDex-V2.apk";
const RELEASES_PAGE_URL: &str = "https://github.com/Rio77/RandomDex/releases";

fn toggle_vec_string(list: &mut Vec<String>, val: &str) {
    if let Some(pos) = list.iter().position(|x| x == val) {
        list.remove(pos);
    } else {
        list.push(val.to_string());
    }
}

#[component]
pub fn SearchModal() -> impl IntoView {
    let state = expect_context::<AppState>();
    let query = RwSignal::new(String::new());
    let active_f = RwSignal::new(Option::<Franchise>::None);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        if state.search_open.get() {
            if let Some(el) = input_ref.get() {
                let _ = el.focus();
            }
            spawn_local(async move {
                TimeoutFuture::new(30).await;
                if state.search_open.get_untracked() {
                    if let Some(el) = input_ref.get_untracked() {
                        let _ = el.focus();
                    }
                }
            });
        }
    });

    let hits = Memo::new(move |_| {
        let q = query.get();
        let all = state.creatures.get();
        let f_opt = active_f.get();
        let allowed = f_opt.map(|f| {
            let mut set = HashSet::new();
            set.insert(f);
            set
        });
        search_creatures(&all, &q, allowed.as_ref(), 30)
    });

    view! {
        <Show when=move || state.search_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.search_open.set(false)>
                <div class="modal-card" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>{move || t(state.lang.get(), "Buscador Global (5 Universos)", "Global Search (5 Universes)")}</h3>
                        <button class="mini-btn" on:click=move |_| state.search_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>
                    <div class="modal-body">
                        <input
                            node_ref=input_ref
                            class="search-input-lg"
                            type="text"
                            autofocus=true
                            placeholder=move || t(
                                state.lang.get(),
                                "Escribe nombre, código, tipo o #número (ej. Charizard, Agumon, Rathalos, KBT)...",
                                "Type name, code, type, or #number (e.g. Charizard, Agumon, Rathalos, KBT)...",
                            )
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                        <div class="tag-row">
                            <button
                                class="mini-btn"
                                class:active=move || active_f.get().is_none()
                                on:click=move |_| active_f.set(None)
                            >
                                {move || t(state.lang.get(), "Todos", "All")}
                            </button>
                            {Franchise::ALL
                                .into_iter()
                                .map(|f| view! {
                                    <button
                                        class="mini-btn"
                                        class:active=move || active_f.get() == Some(f)
                                        on:click=move |_| active_f.set(Some(f))
                                    >
                                        <FranchiseIcon franchise=f />
                                        <span>{f.display_name()}</span>
                                    </button>
                                })
                                .collect_view()}
                        </div>

                        <div class="search-list">
                            {move || {
                                let lang = state.lang.get();
                                let q = query.get();
                                if q.trim().is_empty() {
                                    return view! {
                                        <p style="color:var(--text-muted);font-size:0.84rem;text-align:center;">
                                            {t(lang, "Búsqueda instantánea local en memoria (sin llamadas de red).", "Instant local in-memory search (zero network calls).")}
                                        </p>
                                    }.into_any();
                                }
                                let found = hits.get();
                                if found.is_empty() {
                                    return view! {
                                        <p style="color:var(--text-muted);font-size:0.84rem;text-align:center;">
                                            {t(lang, "Sin resultados.", "No results.")}
                                        </p>
                                    }.into_any();
                                }
                                let all = state.creatures.get();
                                let ygo_base = state.ygo_base_url.get();
                                let ygo_direct = state.ygo_allow_direct_preview.get();

                                found
                                    .into_iter()
                                    .filter_map(|hit| {
                                        let c = all.get(hit.index)?.clone();
                                        let cid = c.id.clone();
                                        let img = c.resolve_image_url(&ygo_base, false, ygo_direct);
                                        let accent = c.franchise.accent_color();
                                        Some(view! {
                                            <button
                                                class="search-hit"
                                                on:click=move |_| {
                                                    state.inspect_creature(cid.clone());
                                                    state.search_open.set(false);
                                                    query.set(String::new());
                                                }
                                            >
                                                <div class="search-hit-left">
                                                    {match img {
                                                        Some(src) => view! { <img src=src alt=c.name.clone() loading="lazy" /> }.into_any(),
                                                        None => view! { <div class="slot-thumb">{c.franchise.short_badge()}</div> }.into_any(),
                                                    }}
                                                    <div>
                                                        <div style="font-weight:600;font-size:0.9rem;">{c.name.clone()}</div>
                                                        <div style="font-size:0.74rem;color:var(--text-muted);">
                                                            {
                                                                let mut sub_parts = Vec::new();
                                                                if let Some(ref alt) = c.alt_name {
                                                                    if !alt.trim().is_empty() && alt.to_lowercase() != c.name.to_lowercase() {
                                                                        sub_parts.push(alt.clone());
                                                                    }
                                                                }
                                                                if !c.tags.is_empty() {
                                                                    sub_parts.push(c.tags.join(" · "));
                                                                }
                                                                sub_parts.join(" · ")
                                                            }
                                                        </div>
                                                    </div>
                                                </div>
                                                <span class="franchise-chip" style=format!("background:{accent}")>
                                                    <FranchiseIcon franchise=c.franchise />
                                                    <span>{c.franchise.short_badge()}</span>
                                                </span>
                                            </button>
                                        })
                                    })
                                    .collect_view()
                                    .into_any()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterTab {
    General,
    Pokemon,
    Digimon,
    YuGiOh,
    Medabots,
    MonsterHunter,
}

#[component]
pub fn FilterModal() -> impl IntoView {
    let state = expect_context::<AppState>();
    let active_tab = RwSignal::new(FilterTab::General);

    let eligible_count = Memo::new(move |_| {
        let all = state.creatures.get();
        let f = state.filter.get();
        (filter_creatures(&all, &f).len(), all.len())
    });

    let pkmn_types = [
        "Acero", "Agua", "Bicho", "Dragón", "Eléctrico", "Fantasma", "Fuego", "Hada", "Hielo",
        "Lucha", "Normal", "Planta", "Psíquico", "Roca", "Siniestro", "Tierra", "Veneno", "Volador",
    ];
    let digi_levels = ["In Training", "Rookie", "Champion", "Ultimate", "Mega", "Armor", "Hybrid"];
    let digi_attrs = ["Vaccine", "Virus", "Data", "Free"];
    let ygo_frames = ["normal", "effect", "fusion", "synchro", "xyz", "link", "ritual", "pendulum"];
    let ygo_attrs = ["DARK", "LIGHT", "FIRE", "WATER", "EARTH", "WIND", "DIVINE"];
    let meda_series = ["KBT", "KWG", "BMT", "CAT", "DOG", "KNI", "SLU", "TOT"];
    let mh_species = [
        "Elder Dragon", "Flying Wyvern", "Brute Wyvern", "Fanged Wyvern", "Fanged Beast",
        "Leviathan", "Bird Wyvern", "Piscine Wyvern", "Carapaceon", "Neopteron",
    ];
    let mh_elements = ["Fire", "Water", "Thunder", "Ice", "Dragon"];

    view! {
        <Show when=move || state.filter_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.filter_open.set(false)>
                <div class="modal-card modal-card-wide" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <div style="display:flex;align-items:center;gap:12px;">
                            <h3>{move || t(state.lang.get(), "Filtros Avanzados", "Advanced Filters")}</h3>
                            <span class="version-pill">
                                {move || {
                                    let (ok, total) = eligible_count.get();
                                    format!("{}: {ok} / {total}", t(state.lang.get(), "Elegibles", "Eligible"))
                                }}
                            </span>
                        </div>
                        <button class="mini-btn" on:click=move |_| state.filter_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>

                    <div class="filter-tabs">
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::General on:click=move |_| active_tab.set(FilterTab::General)>"General"</button>
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::Pokemon on:click=move |_| active_tab.set(FilterTab::Pokemon)>
                            <FranchiseIcon franchise=Franchise::Pokemon /><span>"Pokémon"</span>
                        </button>
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::Digimon on:click=move |_| active_tab.set(FilterTab::Digimon)>
                            <FranchiseIcon franchise=Franchise::Digimon /><span>"Digimon"</span>
                        </button>
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::YuGiOh on:click=move |_| active_tab.set(FilterTab::YuGiOh)>
                            <FranchiseIcon franchise=Franchise::YuGiOh /><span>"Yu-Gi-Oh!"</span>
                        </button>
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::Medabots on:click=move |_| active_tab.set(FilterTab::Medabots)>
                            <FranchiseIcon franchise=Franchise::Medabots /><span>"Medabots"</span>
                        </button>
                        <button class="template-tab" class:active=move || active_tab.get() == FilterTab::MonsterHunter on:click=move |_| active_tab.set(FilterTab::MonsterHunter)>
                            <FranchiseIcon franchise=Franchise::MonsterHunter /><span>"Monster Hunter"</span>
                        </button>
                    </div>

                    <div class="modal-body">
                        {move || {
                            let lang = state.lang.get();
                            match active_tab.get() {
                                FilterTab::General => view! {
                                    <>
                                        <label class="checkbox-row">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.filter.get().avoid_duplicates
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    state.filter.update(|f| f.avoid_duplicates = checked);
                                                }
                                            />
                                            <span>{t(lang, "Evitar criaturas repetidas dentro del mismo Ensamble", "Avoid duplicate creatures within the same Assembly")}</span>
                                        </label>

                                        <div class="field-group">
                                            <label>{t(lang, "Buscar por etiqueta/tipo global (ej. Fuego, Dragon, Machine, Biped)", "Filter by global tag/type (e.g. Fire, Dragon, Machine, Biped)")}</label>
                                            <input
                                                class="search-input-lg"
                                                type="text"
                                                placeholder=t(lang, "Opcional...", "Optional...")
                                                prop:value=move || state.filter.get().tag_query.unwrap_or_default()
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    state.filter.update(|f| {
                                                        f.tag_query = if v.trim().is_empty() { None } else { Some(v) };
                                                    });
                                                }
                                            />
                                        </div>

                                        <div class="field-group">
                                            <label>{t(lang, "Pesos relativos por universo (0 = silenciado, 1 = igual probabilidad)", "Relative weights per universe (0 = muted, 1 = equal chance)")}</label>
                                            {Franchise::ALL
                                                .into_iter()
                                                .map(|fr| {
                                                    view! {
                                                        <div class="weight-row">
                                                            <span style=format!("color:{};font-weight:600;display:flex;align-items:center;gap:6px;", fr.accent_color())>
                                                                <FranchiseIcon franchise=fr />
                                                                <span>{fr.display_name()}</span>
                                                            </span>
                                                            <input
                                                                type="range"
                                                                min="0"
                                                                max="5"
                                                                step="0.5"
                                                                prop:value=move || state.filter.get().weight_for(fr).to_string()
                                                                on:input=move |ev| {
                                                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                                        state.filter.update(|f| {
                                                                            f.franchise_weights.insert(fr, v);
                                                                        });
                                                                    }
                                                                }
                                                            />
                                                            <span style="font-family:var(--font-mono);text-align:right;">
                                                                {move || format!("{:.1}x", state.filter.get().weight_for(fr))}
                                                            </span>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </>
                                }.into_any(),

                                FilterTab::Pokemon => view! {
                                    <>
                                        <label class="checkbox-row">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.filter.get().pokemon_include_alt_forms
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    state.filter.update(|f| f.pokemon_include_alt_forms = checked);
                                                }
                                            />
                                            <span>{t(lang, "Incluir formas alternativas (Mega, Gmax, regionales)", "Include alternate forms (Mega, Gmax, regional)")}</span>
                                        </label>

                                        <div class="field-group">
                                            <label>{t(lang, "Generaciones (vacío = todas)", "Generations (empty = all)")}</label>
                                            <div class="chip-grid">
                                                {(1u8..=9u8)
                                                    .map(|gen| {
                                                        view! {
                                                            <button
                                                                class="filter-chip"
                                                                class:active=move || state.filter.get().pokemon_generations.contains(&gen)
                                                                on:click=move |_| {
                                                                    state.filter.update(|f| {
                                                                        if let Some(p) = f.pokemon_generations.iter().position(|x| *x == gen) {
                                                                            f.pokemon_generations.remove(p);
                                                                        } else {
                                                                            f.pokemon_generations.push(gen);
                                                                        }
                                                                    });
                                                                }
                                                            >
                                                                {format!("Gen {gen}")}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>

                                        <div class="field-group">
                                            <label>{t(lang, "Tipos (vacío = todos)", "Types (empty = all)")}</label>
                                            <div class="chip-grid">
                                                {pkmn_types
                                                    .into_iter()
                                                    .map(|tp| {
                                                        let lbl = if lang.is_en() {
                                                            randomdex_core::model::translate_pokemon_type_en(tp)
                                                        } else {
                                                            tp
                                                        };
                                                        view! {
                                                            <button
                                                                class="filter-chip"
                                                                class:active=move || state.filter.get().pokemon_types.iter().any(|x| x == tp)
                                                                on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.pokemon_types, tp))
                                                            >
                                                                {lbl}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>

                                        <div class="field-group">
                                            <label>{t(lang, "BST Mínimo (Total Stats)", "Minimum BST (Total Stats)")}</label>
                                            <div class="chip-grid">
                                                {[None, Some(400u16), Some(500u16), Some(580u16)]
                                                    .into_iter()
                                                    .map(|val| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().pokemon_min_bst == val
                                                            on:click=move |_| state.filter.update(|f| f.pokemon_min_bst = val)
                                                        >
                                                            {val.map(|v| format!("{v}+")).unwrap_or_else(|| t(lang, "Todos", "All").into())}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </>
                                }.into_any(),

                                FilterTab::Digimon => view! {
                                    <>
                                        <label class="checkbox-row">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.filter.get().digimon_x_antibody_only
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    state.filter.update(|f| f.digimon_x_antibody_only = checked);
                                                }
                                            />
                                            <span>{t(lang, "Solo Digimon con Anticuerpo X (X-Antibody)", "X-Antibody Digimon only")}</span>
                                        </label>
                                        <div class="field-group">
                                            <label>{t(lang, "Niveles evolutivos", "Evolution levels")}</label>
                                            <div class="chip-grid">
                                                {digi_levels
                                                    .into_iter()
                                                    .map(|lvl| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().digimon_levels.iter().any(|x| x == lvl)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.digimon_levels, lvl))
                                                        >
                                                            {lvl}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                        <div class="field-group">
                                            <label>{t(lang, "Atributos", "Attributes")}</label>
                                            <div class="chip-grid">
                                                {digi_attrs
                                                    .into_iter()
                                                    .map(|at| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().digimon_attributes.iter().any(|x| x == at)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.digimon_attributes, at))
                                                        >
                                                            {at}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </>
                                }.into_any(),

                                FilterTab::YuGiOh => view! {
                                    <>
                                        <div class="field-group">
                                            <label>{t(lang, "Tipo de Marco (Frame)", "Frame Type")}</label>
                                            <div class="chip-grid">
                                                {ygo_frames
                                                    .into_iter()
                                                    .map(|fr| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().ygo_frame_types.iter().any(|x| x == fr)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.ygo_frame_types, fr))
                                                        >
                                                            {fr.to_uppercase()}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                        <div class="field-group">
                                            <label>{t(lang, "Atributos", "Attributes")}</label>
                                            <div class="chip-grid">
                                                {ygo_attrs
                                                    .into_iter()
                                                    .map(|at| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().ygo_attributes.iter().any(|x| x == at)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.ygo_attributes, at))
                                                        >
                                                            {at}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                        <div class="field-group">
                                            <label>{t(lang, "ATK Mínimo", "Minimum ATK")}</label>
                                            <div class="chip-grid">
                                                {[None, Some(2000i32), Some(2500i32), Some(3000i32)]
                                                    .into_iter()
                                                    .map(|val| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().ygo_min_atk == val
                                                            on:click=move |_| state.filter.update(|f| f.ygo_min_atk = val)
                                                        >
                                                            {val.map(|v| format!("{v}+")).unwrap_or_else(|| t(lang, "Todos", "All").into())}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </>
                                }.into_any(),

                                FilterTab::Medabots => view! {
                                    <>
                                        <label class="checkbox-row">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.filter.get().medabot_complete_parts_only
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    state.filter.update(|f| f.medabot_complete_parts_only = checked);
                                                }
                                            />
                                            <span>{t(lang, "Solo Medabots con las 4 piezas completas registradas", "Only Medabots with all 4 parts recorded")}</span>
                                        </label>
                                        <div class="field-group">
                                            <label>{t(lang, "Serie / Prefijo de modelo", "Series / Model prefix")}</label>
                                            <div class="chip-grid">
                                                {meda_series
                                                    .into_iter()
                                                    .map(|sr| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().medabot_series.iter().any(|x| x == sr)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.medabot_series, sr))
                                                        >
                                                            {sr}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </>
                                }.into_any(),

                                FilterTab::MonsterHunter => view! {
                                    <>
                                        <label class="checkbox-row">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.filter.get().mh_large_only
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    state.filter.update(|f| f.mh_large_only = checked);
                                                }
                                            />
                                            <span>{t(lang, "Solo monstruos grandes", "Large monsters only")}</span>
                                        </label>
                                        <div class="field-group">
                                            <label>{t(lang, "Especie / Clase", "Species / Class")}</label>
                                            <div class="chip-grid">
                                                {mh_species
                                                    .into_iter()
                                                    .map(|sp| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().mh_species.iter().any(|x| x == sp)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.mh_species, sp))
                                                        >
                                                            {sp}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                        <div class="field-group">
                                            <label>{t(lang, "Elementos", "Elements")}</label>
                                            <div class="chip-grid">
                                                {mh_elements
                                                    .into_iter()
                                                    .map(|el| view! {
                                                        <button
                                                            class="filter-chip"
                                                            class:active=move || state.filter.get().mh_elements.iter().any(|x| x == el)
                                                            on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.mh_elements, el))
                                                        >
                                                            {el}
                                                        </button>
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </>
                                }.into_any(),
                            }
                        }}

                        <button
                            class="btn-secondary"
                            on:click=move |_| {
                                state.filter.set(RollFilter::default());
                                let lang = state.lang.get_untracked();
                                state.show_toast(t(lang, "Filtros restablecidos", "Filters reset").to_string());
                            }
                        >
                            {move || t(state.lang.get(), "Restablecer todos los filtros", "Reset all filters")}
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn GalleryModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <Show when=move || state.gallery_open.get() && state.current_creature().is_some()>
            <div class="modal-backdrop" on:click=move |_| state.gallery_open.set(false)>
                <div class="modal-card modal-card-wide" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>
                            {move || {
                                let name = state.current_creature().map(|c| c.name).unwrap_or_default();
                                format!("{} — {name}", t(state.lang.get(), "Galería", "Gallery"))
                            }}
                        </h3>
                        <button class="mini-btn" on:click=move |_| state.gallery_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>
                    <div class="modal-body">
                        <div class="gallery-grid">
                            {move || {
                                let Some(c) = state.current_creature() else {
                                    return Vec::new();
                                };
                                let ygo_base = state.ygo_base_url.get();
                                let ygo_direct = state.ygo_allow_direct_preview.get();
                                let imgs = c.all_gallery_images(&ygo_base, ygo_direct);
                                let imgs_stored = StoredValue::new(imgs.clone());
                                imgs.into_iter()
                                    .enumerate()
                                    .map(|(idx, g)| {
                                        view! {
                                            <button
                                                type="button"
                                                class="gallery-tile"
                                                on:click=move |_| {
                                                    imgs_stored.with_value(|list| {
                                                        state.open_gallery_lightbox(list.clone(), idx);
                                                    });
                                                }
                                            >
                                                <img
                                                    src=g.url
                                                    alt=g.label.clone()
                                                    loading="lazy"
                                                    on:error=move |ev| {
                                                        if let Some(el) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                                                            if let Some(parent) = el.parent_element().and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok()) {
                                                                let _ = parent.style().set_property("display", "none");
                                                            }
                                                        }
                                                    }
                                                />
                                                <span>{g.label}</span>
                                            </button>
                                        }
                                    })
                                    .collect::<Vec<_>>()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn AndroidModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    let trigger_pwa_install = move |_| {
        spawn_local(async move {
            let Some(win) = web_sys::window() else { return };
            if let Ok(fv) = js_sys::Reflect::get(&win, &"rdxPromptInstallPwa".into()) {
                if let Ok(f) = fv.dyn_into::<js_sys::Function>() {
                    if let Ok(pv) = f.call0(&win) {
                        if let Ok(p) = pv.dyn_into::<js_sys::Promise>() {
                            if let Ok(res) = wasm_bindgen_futures::JsFuture::from(p).await {
                                if res.as_bool() == Some(true) {
                                    state.pwa_installable.set(false);
                                    state.android_modal_open.set(false);
                                }
                            }
                        }
                    }
                }
            }
        });
    };

    view! {
        <Show when=move || state.android_modal_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.android_modal_open.set(false)>
                <div class="modal-card" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>{move || t(state.lang.get(), "Apps de RandomDex V2", "RandomDex V2 Apps")}</h3>
                        <button class="mini-btn" on:click=move |_| state.android_modal_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>
                    <div class="modal-body">
                        <div class="meta-box" style="display:flex;flex-direction:column;gap:8px;">
                            <div class="meta-label">
                                {move || t(state.lang.get(), "Escritorio (PWA Offline)", "Desktop (Offline PWA)")}
                            </div>
                            <p style="margin:0;color:var(--text-muted);font-size:0.84rem;line-height:1.45;">
                                {move || t(
                                    state.lang.get(),
                                    "Instala RandomDex como aplicación independiente de escritorio. Funciona offline y permite acumular imágenes en caché si activas la opción.",
                                    "Install RandomDex as a standalone desktop app. Works offline and can cache viewed images when enabled.",
                                )}
                            </p>
                            <Show
                                when=move || state.pwa_installable.get()
                                fallback=move || view! {
                                    <p style="margin:0;font-size:0.78rem;color:var(--text-dim);">
                                        {move || t(
                                            state.lang.get(),
                                            "En Chrome/Edge/Brave pulsa el ícono «Instalar» en la barra de direcciones.",
                                            "In Chrome/Edge/Brave click the «Install» icon in the address bar.",
                                        )}
                                    </p>
                                }
                            >
                                <button
                                    type="button"
                                    class="btn-primary"
                                    style="width:fit-content;"
                                    on:click=trigger_pwa_install
                                >
                                    <IconDesktop />
                                    <span>{move || t(state.lang.get(), "Instalar en Escritorio", "Install Desktop App")}</span>
                                </button>
                            </Show>
                        </div>

                        <div class="meta-box" style="display:flex;flex-direction:column;gap:10px;">
                            <div class="meta-label">{move || t(state.lang.get(), "Android (.apk nativo)", "Android (native .apk)")}</div>
                            <div class="android-download-box">
                                <a
                                    class="btn-primary android-cta"
                                    href=APK_DOWNLOAD_URL
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    {move || t(state.lang.get(), "⬇ Descargar RandomDex-V2.apk", "⬇ Download RandomDex-V2.apk")}
                                </a>
                                <a
                                    class="btn-secondary"
                                    href=RELEASES_PAGE_URL
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    {move || t(state.lang.get(), "Ver Releases en GitHub", "View GitHub Releases")}
                                </a>
                            </div>
                            <ol class="android-steps">
                                <li>{move || t(state.lang.get(), "Descarga RandomDex-V2.apk en tu dispositivo (Android 7.0+).", "Download RandomDex-V2.apk on your device (Android 7.0+).")}</li>
                                <li>{move || t(state.lang.get(), "Ábrelo y acepta «Instalar apps desconocidas» si Android lo solicita.", "Open it and allow 'Install unknown apps' if prompted by Android.")}</li>
                                <li>{move || t(state.lang.get(), "Los catálogos nuevos se actualizan solos por fecha y el APK avisa de nuevas versiones.", "New catalogs auto-sync by date and the APK notifies about new versions.")}</li>
                            </ol>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn OfflineModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    let trigger_update_check = move |_| {
        if let Some(win) = web_sys::window() {
            if let Ok(fv) = js_sys::Reflect::get(&win, &"rdxCheckAppUpdate".into()) {
                if let Ok(f) = fv.dyn_into::<js_sys::Function>() {
                    let _ = f.call0(&win);
                }
            }
        }
    };

    let trigger_pwa_install = move |_| {
        spawn_local(async move {
            let Some(win) = web_sys::window() else { return };
            if let Ok(fv) = js_sys::Reflect::get(&win, &"rdxPromptInstallPwa".into()) {
                if let Ok(f) = fv.dyn_into::<js_sys::Function>() {
                    if let Ok(pv) = f.call0(&win) {
                        if let Ok(p) = pv.dyn_into::<js_sys::Promise>() {
                            if let Ok(res) = wasm_bindgen_futures::JsFuture::from(p).await {
                                if res.as_bool() == Some(true) {
                                    state.pwa_installable.set(false);
                                }
                            }
                        }
                    }
                }
            }
        });
    };

    view! {
        <Show when=move || state.offline_modal_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.offline_modal_open.set(false)>
                <div class="modal-card" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>{move || t(state.lang.get(), "Modo Offline y Caché", "Offline Mode & Cache")}</h3>
                        <button class="mini-btn" on:click=move |_| state.offline_modal_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>
                    <div class="modal-body">
                        <label class="checkbox-row">
                            <input
                                type="checkbox"
                                prop:checked=move || state.offline_img_cache.get()
                                on:change=move |ev| {
                                    let checked = event_target_checked(&ev);
                                    state.offline_img_cache.set(checked);
                                    let lang = state.lang.get_untracked();
                                    state.show_toast(
                                        if checked {
                                            t(lang, "Caché offline de imágenes activada", "Offline image cache enabled")
                                        } else {
                                            t(lang, "Caché offline de imágenes desactivada", "Offline image cache disabled")
                                        }
                                        .to_string(),
                                    );
                                }
                            />
                            <span style="font-weight:600;">
                                {move || t(
                                    state.lang.get(),
                                    "Guardar imágenes localmente para uso offline",
                                    "Save images locally for offline use",
                                )}
                            </span>
                        </label>
                        <p style="margin:0;color:var(--text-muted);font-size:0.83rem;line-height:1.5;">
                            {move || t(
                                state.lang.get(),
                                "Desactivado por defecto para no ocupar espacio. Al activarlo, cada imagen que veas se guarda de forma optimizada (WebP en Android, Service Worker en Escritorio/PWA) para cargarse sin conexión.",
                                "Off by default to keep storage tiny. When enabled, each image you view is saved in an optimized format (WebP on Android, Service Worker on Desktop/PWA) for offline browsing.",
                            )}
                        </p>

                        <div class="meta-box offline-cache-stats">
                            <div>
                                <div class="meta-label">{move || t(state.lang.get(), "Espacio usado", "Storage used")}</div>
                                <div class="meta-value">
                                    {move || {
                                        let count = state.cache_stats_count.get();
                                        let mb = state.cache_stats_bytes.get() as f64 / (1024.0 * 1024.0);
                                        format!(
                                            "{count} {} · {mb:.2} MB",
                                            t(state.lang.get(), "imágenes", "images")
                                        )
                                    }}
                                </div>
                            </div>
                            <div class="offline-cache-actions">
                                <button
                                    type="button"
                                    class="mini-btn"
                                    title=move || t(state.lang.get(), "Actualizar estadísticas", "Refresh stats")
                                    on:click=move |_| state.refresh_cache_stats()
                                >
                                    "↻"
                                </button>
                                <button
                                    type="button"
                                    class="mini-btn btn-danger"
                                    on:click=move |_| state.clear_image_cache()
                                >
                                    {move || t(state.lang.get(), "🗑 Vaciar caché", "🗑 Clear cache")}
                                </button>
                            </div>
                        </div>

                        <Show when=move || state.is_android_app>
                            <div class="meta-box offline-cache-stats">
                                <div>
                                    <div class="meta-label">{move || t(state.lang.get(), "Versión instalada", "Installed version")}</div>
                                    <div class="meta-value">"RandomDex v2.4.0"</div>
                                </div>
                                <button
                                    type="button"
                                    class="btn-secondary"
                                    on:click=trigger_update_check
                                >
                                    {move || t(state.lang.get(), "🔄 Buscar actualizaciones", "🔄 Check for updates")}
                                </button>
                            </div>
                        </Show>

                        <Show when=move || !state.is_android_app && !state.is_standalone_pwa && state.pwa_installable.get()>
                            <button
                                type="button"
                                class="btn-primary"
                                on:click=trigger_pwa_install
                            >
                                <IconDesktop />
                                <span>{move || t(state.lang.get(), "Instalar App de Escritorio (PWA)", "Install Desktop App (PWA)")}</span>
                            </button>
                        </Show>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn SavedModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <Show when=move || state.saved_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.saved_open.set(false)>
                <div class="modal-card" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>{move || t(state.lang.get(), "Proyectos Guardados (localStorage)", "Saved Projects (localStorage)")}</h3>
                        <button class="mini-btn" on:click=move |_| state.saved_open.set(false)>
                            {move || t(state.lang.get(), "Cerrar", "Close")}
                        </button>
                    </div>
                    <div class="modal-body">
                        <Show
                            when=move || !state.saved_blueprints.get().is_empty()
                            fallback=move || view! {
                                <p style="color:var(--text-muted);text-align:center;font-size:0.86rem;">
                                    {move || t(
                                        state.lang.get(),
                                        "Aún no has guardado ningún Ensamble. Pulsa «💾 Guardar» en el panel lateral.",
                                        "You haven't saved any Assemblies yet. Press «💾 Save» in the side panel.",
                                    )}
                                </p>
                            }
                        >
                            {move || {
                                let lang = state.lang.get();
                                state
                                    .saved_blueprints
                                    .get()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, item)| {
                                        let bp_load = item.blueprint.clone();
                                        let filled = item
                                            .blueprint
                                            .slots
                                            .iter()
                                            .filter(|s| s.creature_id.is_some())
                                            .count();
                                        let total = item.blueprint.slots.len();
                                        view! {
                                            <div class="saved-item">
                                                <div>
                                                    <div style="font-weight:700;">{item.blueprint.name}</div>
                                                    <div style="font-size:0.74rem;color:var(--text-muted);font-family:var(--font-mono);">
                                                        {format!("{} · {filled}/{total} {}", item.saved_at, t(lang, "partes", "parts"))}
                                                    </div>
                                                </div>
                                                <div class="roller-buttons">
                                                    <button
                                                        class="mini-btn"
                                                        on:click=move |_| {
                                                            state.blueprint.set(bp_load.clone());
                                                            state.blueprint_open.set(true);
                                                            state.saved_open.set(false);
                                                            state.show_toast(t(lang, "Ensamble cargado", "Assembly loaded").to_string());
                                                        }
                                                    >
                                                        {t(lang, "Cargar", "Load")}
                                                    </button>
                                                    <button
                                                        class="mini-btn btn-danger"
                                                        on:click=move |_| {
                                                            state.saved_blueprints.update(|list| {
                                                                if i < list.len() {
                                                                    list.remove(i);
                                                                }
                                                            });
                                                        }
                                                    >
                                                        {t(lang, "Borrar", "Delete")}
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </Show>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn LightboxModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <Show when=move || state.lightbox.get().is_some()>
            {move || {
                let lb = state.lightbox.get().unwrap();
                let current = lb.images.get(lb.index).cloned();
                let has_multi = lb.images.len() > 1;
                let counter = format!("{} / {}", lb.index + 1, lb.images.len());
                let (url, label) = current
                    .map(|g| (g.url, g.label))
                    .unwrap_or_default();
                view! {
                    <div
                        class="modal-backdrop lightbox-backdrop"
                        on:click=move |_| state.lightbox.set(None)
                    >
                        <button
                            class="lightbox-close"
                            title="Cerrar (Esc)"
                            on:click=move |ev| {
                                ev.stop_propagation();
                                state.lightbox.set(None);
                            }
                        >
                            "✕"
                        </button>
                        <Show when=move || has_multi>
                            <button
                                class="lightbox-nav lightbox-prev"
                                title="Anterior (←)"
                                on:click=move |ev| {
                                    ev.stop_propagation();
                                    state.step_lightbox(-1);
                                }
                            >
                                "‹"
                            </button>
                        </Show>
                        <div class="lightbox-inner" on:click=move |ev| ev.stop_propagation()>
                            <img class="lightbox-img" src=url alt=label.clone() />
                            <div class="lightbox-caption">
                                <span>{label}</span>
                                <Show when=move || has_multi>
                                    <span class="version-pill">{counter.clone()}</span>
                                </Show>
                            </div>
                        </div>
                        <Show when=move || has_multi>
                            <button
                                class="lightbox-nav lightbox-next"
                                title="Siguiente (→)"
                                on:click=move |ev| {
                                    ev.stop_propagation();
                                    state.step_lightbox(1);
                                }
                            >
                                "›"
                            </button>
                        </Show>
                    </div>
                }
            }}
        </Show>
    }
}

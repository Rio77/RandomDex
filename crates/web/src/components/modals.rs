use crate::components::icons::FranchiseIcon;
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::{filter_creatures, search_creatures, Franchise, RollFilter};
use std::collections::HashSet;
use wasm_bindgen::JsCast;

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
                        <h3>"Buscador Global (5 Universos)"</h3>
                        <button class="mini-btn" on:click=move |_| state.search_open.set(false)>"Esc"</button>
                    </div>
                    <div class="modal-body">
                        <input
                            class="search-input-lg"
                            type="text"
                            autofocus=true
                            placeholder="Escribe nombre, código, tipo o #número (ej. Charizard, Agumon, Rathalos, KBT)..."
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                        <div class="tag-row">
                            <button
                                class="mini-btn"
                                class:active=move || active_f.get().is_none()
                                on:click=move |_| active_f.set(None)
                            >
                                "Todos"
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
                                let q = query.get();
                                if q.trim().is_empty() {
                                    return view! {
                                        <p style="color:var(--text-muted);font-size:0.84rem;text-align:center;">
                                            "Búsqueda instantánea local en memoria (sin llamadas de red)."
                                        </p>
                                    }.into_any();
                                }
                                let found = hits.get();
                                if found.is_empty() {
                                    return view! {
                                        <p style="color:var(--text-muted);font-size:0.84rem;text-align:center;">
                                            "Sin resultados."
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
                                                        <div style="font-weight:600;font-size:0.9rem;">{c.name}</div>
                                                        <div style="font-size:0.74rem;color:var(--text-muted);">
                                                            {c.tags.join(" · ")}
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
                            <h3>"Filtros Avanzados"</h3>
                            <span class="version-pill">
                                {move || {
                                    let (ok, total) = eligible_count.get();
                                    format!("Elegibles: {ok} / {total}")
                                }}
                            </span>
                        </div>
                        <button class="mini-btn" on:click=move |_| state.filter_open.set(false)>"Cerrar"</button>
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
                        {move || match active_tab.get() {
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
                                        <span>"Evitar criaturas repetidas dentro del mismo Ensamble"</span>
                                    </label>

                                    <div class="field-group">
                                        <label>"Buscar por etiqueta/tipo global (ej. Fuego, Dragon, Machine, Biped)"</label>
                                        <input
                                            class="search-input-lg"
                                            type="text"
                                            placeholder="Opcional..."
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
                                        <label>"Pesos relativos por universo (0 = silenciado, 1 = igual probabilidad)"</label>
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
                                        <span>"Incluir formas alternativas (Mega, Gmax, regionales)"</span>
                                    </label>

                                    <div class="field-group">
                                        <label>"Generaciones (vacío = todas)"</label>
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
                                        <label>"Tipos (vacío = todos)"</label>
                                        <div class="chip-grid">
                                            {pkmn_types
                                                .into_iter()
                                                .map(|tp| view! {
                                                    <button
                                                        class="filter-chip"
                                                        class:active=move || state.filter.get().pokemon_types.iter().any(|x| x == tp)
                                                        on:click=move |_| state.filter.update(|f| toggle_vec_string(&mut f.pokemon_types, tp))
                                                    >
                                                        {tp}
                                                    </button>
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>

                                    <div class="field-group">
                                        <label>"BST Mínimo (Total Stats)"</label>
                                        <div class="chip-grid">
                                            {[None, Some(400u16), Some(500u16), Some(580u16)]
                                                .into_iter()
                                                .map(|val| view! {
                                                    <button
                                                        class="filter-chip"
                                                        class:active=move || state.filter.get().pokemon_min_bst == val
                                                        on:click=move |_| state.filter.update(|f| f.pokemon_min_bst = val)
                                                    >
                                                        {val.map(|v| format!("{v}+")).unwrap_or_else(|| "Todos".into())}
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
                                        <span>"Solo Digimon con Anticuerpo X (X-Antibody)"</span>
                                    </label>
                                    <div class="field-group">
                                        <label>"Niveles evolutivos"</label>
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
                                        <label>"Atributos"</label>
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
                                        <label>"Tipo de Marco (Frame)"</label>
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
                                        <label>"Atributos"</label>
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
                                        <label>"ATK Mínimo"</label>
                                        <div class="chip-grid">
                                            {[None, Some(2000i32), Some(2500i32), Some(3000i32)]
                                                .into_iter()
                                                .map(|val| view! {
                                                    <button
                                                        class="filter-chip"
                                                        class:active=move || state.filter.get().ygo_min_atk == val
                                                        on:click=move |_| state.filter.update(|f| f.ygo_min_atk = val)
                                                    >
                                                        {val.map(|v| format!("{v}+")).unwrap_or_else(|| "Todos".into())}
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
                                        <span>"Solo Medabots con las 4 piezas completas registradas"</span>
                                    </label>
                                    <div class="field-group">
                                        <label>"Serie / Prefijo de modelo"</label>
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
                                        <span>"Solo monstruos grandes"</span>
                                    </label>
                                    <div class="field-group">
                                        <label>"Especie / Clase"</label>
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
                                        <label>"Elementos"</label>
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
                        }}

                        <button
                            class="btn-secondary"
                            on:click=move |_| {
                                state.filter.set(RollFilter::default());
                                state.show_toast("Filtros restablecidos".into());
                            }
                        >
                            "Restablecer todos los filtros"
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
                                format!("Galería — {name}")
                            }}
                        </h3>
                        <button class="mini-btn" on:click=move |_| state.gallery_open.set(false)>"Cerrar"</button>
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
pub fn SettingsModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <Show when=move || state.settings_open.get()>
            <div class="modal-backdrop" on:click=move |_| state.settings_open.set(false)>
                <div class="modal-card" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-head">
                        <h3>"Configuración de Imágenes Yu-Gi-Oh! (Cloudflare R2)"</h3>
                        <button class="mini-btn" on:click=move |_| state.settings_open.set(false)>"Cerrar"</button>
                    </div>
                    <div class="modal-body">
                        <p style="margin:0;color:var(--text-muted);font-size:0.84rem;line-height:1.5;">
                            "YGOPRODeck prohíbe hacer hotlinking directo. Este repositorio incluye el Worker "
                            <code>"worker/r2-ygo-proxy"</code>
                            " que cachea cada carta bajo demanda en tu bucket gratuito de Cloudflare R2."
                        </p>

                        <div class="field-group">
                            <label>"URL base de tu Cloudflare R2 Worker"</label>
                            <input
                                class="search-input-lg"
                                type="url"
                                placeholder="https://randomdex-ygo-proxy.tu-subdominio.workers.dev"
                                prop:value=move || state.ygo_base_url.get()
                                on:input=move |ev| state.ygo_base_url.set(event_target_value(&ev))
                            />
                        </div>

                        <label class="checkbox-row">
                            <input
                                type="checkbox"
                                prop:checked=move || state.ygo_allow_direct_preview.get()
                                on:change=move |ev| {
                                    state.ygo_allow_direct_preview.set(event_target_checked(&ev));
                                }
                            />
                            <span>"Vista previa local temporal directa (NO usar en producción pública)"</span>
                        </label>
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
                        <h3>"Proyectos Guardados (localStorage)"</h3>
                        <button class="mini-btn" on:click=move |_| state.saved_open.set(false)>"Cerrar"</button>
                    </div>
                    <div class="modal-body">
                        <Show
                            when=move || !state.saved_blueprints.get().is_empty()
                            fallback=move || view! {
                                <p style="color:var(--text-muted);text-align:center;font-size:0.86rem;">
                                    "Aún no has guardado ningún Ensamble. Pulsa «💾 Guardar» en el panel lateral."
                                </p>
                            }
                        >
                            {move || {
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
                                                        {format!("{} · {}/{} partes", item.saved_at, filled, total)}
                                                    </div>
                                                </div>
                                                <div class="roller-buttons">
                                                    <button
                                                        class="mini-btn"
                                                        on:click=move |_| {
                                                            state.blueprint.set(bp_load.clone());
                                                            state.blueprint_open.set(true);
                                                            state.saved_open.set(false);
                                                            state.show_toast("Ensamble cargado".into());
                                                        }
                                                    >
                                                        "Cargar"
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
                                                        "Borrar"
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

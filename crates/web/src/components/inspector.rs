use crate::components::icons::{EvoConditionIcon, FranchiseIcon, IconAssemblies};
use crate::i18n::{pokemon_stat_labels, t, translate_slot_label, Language};
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::model::translate_pokemon_type_en;
use randomdex_core::{Creature, EvoRef, Franchise, FranchiseDetails};

#[component]
pub fn CreatureInspector() -> impl IntoView {
    let state = expect_context::<AppState>();
    let profile_expanded = RwSignal::new(false);

    Effect::new(move |_| {
        let _ = state.current_id.get();
        profile_expanded.set(false);
    });

    view! {
        <Show
            when=move || state.current_creature().is_some()
            fallback=move || view! {
                <section class="panel empty-stage">
                    <h2>"Creature Forge Studio"</h2>
                    <p class="empty-stage-desc">
                        {move || {
                            let lang = state.lang.get();
                            view! {
                                <>
                                    {t(
                                        lang,
                                        "Explora Pokémon, Digimon, Yu-Gi-Oh!, Medabots y Monster Hunter con ruleta animada y búsqueda instantánea. Abre «",
                                        "Explore Pokémon, Digimon, Yu-Gi-Oh!, Medabots, and Monster Hunter with an animated roulette and instant search. Open «",
                                    )}
                                    <span class="inline-icon-wrap"><IconAssemblies /></span>
                                    {t(
                                        lang,
                                        " Ensambles» arriba cuando quieras armar fusiones o láminas de referencia.",
                                        " Assemblies» above whenever you want to build fusions or reference sheets.",
                                    )}
                                </>
                            }
                        }}
                    </p>
                    <div class="tag-row" style="justify-content:center; margin-top:6px;">
                        {Franchise::ALL
                            .into_iter()
                            .map(|f| view! {
                                <span
                                    class="tag-badge franchise-tag-badge"
                                    style=format!("border-color:{}; color:{};", f.accent_color(), f.accent_color())
                                >
                                    <FranchiseIcon franchise=f />
                                    <span>{f.display_name()}</span>
                                </span>
                            })
                            .collect_view()}
                    </div>
                </section>
            }
        >
            {move || {
                let lang = state.lang.get();
                let creature = state.current_creature().unwrap();
                let nonce = state.reveal_nonce.get();
                let ygo_base = state.ygo_base_url.get();
                let ygo_direct = state.ygo_allow_direct_preview.get();
                let use_sec = state.use_secondary_img.get();
                let img_url = creature.resolve_image_url(&ygo_base, use_sec, ygo_direct);
                let gallery_images = creature.all_gallery_images(&ygo_base, ygo_direct);
                let gallery_count = gallery_images.len();
                let has_gallery = gallery_count > 1;
                let gallery_for_zoom = StoredValue::new(gallery_images);
                let reveal_class = format!("artwork-stage reveal-{}", creature.franchise.slug());
                let is_digi = creature.franchise == Franchise::Digimon;
                let accent = creature.franchise.accent_color();
                let c_for_drag = creature.id.clone();
                let c_for_assign = StoredValue::new(creature.id.clone());
                let c_for_assign_hdr = StoredValue::new((creature.id.clone(), creature.name.clone()));
                let has_secondary = creature.secondary_image.is_some();
                let is_shiny_active = creature.franchise == Franchise::Pokemon && use_sec;
                let active_name = creature.name.clone();

                let secondary_label = match creature.franchise {
                    Franchise::Pokemon => if use_sec { "Normal" } else { "✨ Shiny" },
                    Franchise::YuGiOh => if use_sec {
                        t(lang, "Arte Recortado", "Cropped Art")
                    } else {
                        t(lang, "🃏 Carta Completa", "🃏 Full Card")
                    },
                    Franchise::MonsterHunter => if use_sec {
                        "Render"
                    } else {
                        t(lang, "🛡 Icono Gremio", "🛡 Guild Icon")
                    },
                    _ => t(lang, "Alternar", "Toggle"),
                };

                view! {
                    <section class="panel inspector-card" data-nonce=nonce>
                        <div class="inspector-header">
                            <div class="inspector-title-wrap">
                                <div class="chip-row">
                                    <span class="franchise-chip" style=format!("background:{accent}")>
                                        <FranchiseIcon franchise=creature.franchise />
                                        <span>{creature.franchise.display_name()}</span>
                                    </span>
                                    <Show when=move || is_shiny_active>
                                        <span class="shiny-badge">"✨ Shiny"</span>
                                    </Show>
                                </div>
                                <h2 class="creature-title">{creature.name.clone()}</h2>
                                <div class="creature-subtitle">
                                    {format!(
                                        "{}{}",
                                        creature.dex_number.clone().unwrap_or_default(),
                                        creature
                                            .alt_name
                                            .as_ref()
                                            .map(|a| if creature.dex_number.is_some() {
                                                format!(" · {a}")
                                            } else {
                                                a.clone()
                                            })
                                            .unwrap_or_default()
                                    )}
                                </div>
                            </div>

                            <div class="roller-buttons inspector-actions">
                                <button
                                    class="btn-secondary assign-trigger-btn"
                                    title=t(
                                        lang,
                                        "Abrir Ensambles y elegir una parte para asignar esta criatura",
                                        "Open Assemblies and tap a slot to assign this creature",
                                    )
                                    on:click=move |_| {
                                        c_for_assign_hdr.with_value(|(cid, cname)| {
                                            state.start_assign_creature(
                                                cid.clone(),
                                                cname.clone(),
                                                state.use_secondary_img.get_untracked(),
                                            );
                                        });
                                    }
                                >
                                    <IconAssemblies />
                                    <span>{t(lang, "Asignar", "Assign")}</span>
                                </button>
                            </div>
                        </div>

                        <div class="inspector-body">
                            <div
                                class=reveal_class
                                draggable="true"
                                title=t(
                                    lang,
                                    "Clic en la imagen para hacer zoom · Arrastra al panel Ensambles",
                                    "Click image to zoom · Drag to Assemblies panel",
                                )
                                on:dragstart=move |ev: web_sys::DragEvent| {
                                    if let Some(dt) = ev.data_transfer() {
                                        let payload = if state.use_secondary_img.get_untracked() {
                                            format!("creature:{c_for_drag}|shiny")
                                        } else {
                                            format!("creature:{c_for_drag}")
                                        };
                                        let _ = dt.set_data("text/plain", &payload);
                                    }
                                }
                            >
                                {match img_url.clone() {
                                    Some(src) => {
                                        let click_src = src.clone();
                                        let click_name = active_name.clone();
                                        view! {
                                            <>
                                                <img
                                                    src=src
                                                    alt=creature.name.clone()
                                                    class="artwork-img zoomable"
                                                    draggable="false"
                                                    title=t(lang, "Clic para ampliar", "Click to zoom")
                                                    on:click=move |ev| {
                                                        ev.stop_propagation();
                                                        let matched_idx = gallery_for_zoom
                                                            .with_value(|list| list.iter().position(|g| g.url == click_src));
                                                        if let Some(idx) = matched_idx {
                                                            gallery_for_zoom.with_value(|list| {
                                                                state.open_gallery_lightbox(list.clone(), idx);
                                                            });
                                                        } else {
                                                            state.open_single_lightbox(click_src.clone(), click_name.clone());
                                                        }
                                                    }
                                                />
                                                <Show when=move || is_digi>
                                                    <div class="digimon-scan-overlay"></div>
                                                </Show>
                                            </>
                                        }.into_any()
                                    },
                                    None => view! {
                                        <div class="ygo-unconfigured">
                                            <div class="reel-card-monogram" style="width:76px;height:76px;font-size:1.3rem;">
                                                "YGO"
                                            </div>
                                            <p>
                                                {t(
                                                    lang,
                                                    "Imagen temporalmente no disponible.",
                                                    "Artwork temporarily unavailable.",
                                                )}
                                            </p>
                                        </div>
                                    }.into_any(),
                                }}

                                <div class="artwork-toolbar">
                                    <Show when=move || has_secondary>
                                        <button
                                            class="mini-btn"
                                            class:active=move || state.use_secondary_img.get()
                                            on:click=move |_| state.use_secondary_img.update(|v| *v = !*v)
                                        >
                                            {secondary_label}
                                        </button>
                                    </Show>
                                    <Show when=move || has_gallery>
                                        <button
                                            class="mini-btn"
                                            on:click=move |_| state.gallery_open.set(true)
                                        >
                                            {format!("🖼 Gallery ({gallery_count})")}
                                        </button>
                                    </Show>
                                </div>
                            </div>

                            <div class="details-pane">
                                <div class="tag-row">
                                    {creature
                                        .tags
                                        .iter()
                                        .map(|tag| {
                                            let display_tag = if lang.is_en() && creature.franchise == Franchise::Pokemon {
                                                translate_pokemon_type_en(tag).to_string()
                                            } else {
                                                tag.clone()
                                            };
                                            view! { <span class="tag-badge">{display_tag}</span> }
                                        })
                                        .collect_view()}
                                </div>

                                {render_franchise_details(&creature, state, lang, profile_expanded)}

                                <Show when=move || state.blueprint_open.get()>
                                    <div class="assign-box">
                                        <div class="meta-label">
                                            {t(
                                                lang,
                                                "Asignar manualmente a un slot (sin duplicar al navegar):",
                                                "Assign manually to a slot (browsing never duplicates):",
                                            )}
                                        </div>
                                        <div class="assign-pills">
                                            {move || {
                                                let bp = state.blueprint.get();
                                                let cid = c_for_assign.get_value();
                                                bp.slots
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(idx, s)| {
                                                        let cid_inner = cid.clone();
                                                        view! {
                                                            <button
                                                                class="mini-btn"
                                                                on:click=move |_| {
                                                                    state.assign_creature_to_slot(
                                                                        idx,
                                                                        cid_inner.clone(),
                                                                        state.use_secondary_img.get_untracked(),
                                                                    );
                                                                }
                                                            >
                                                                {translate_slot_label(lang, &s.label)}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()
                                            }}
                                        </div>
                                    </div>
                                </Show>
                            </div>
                        </div>
                    </section>
                }
            }}
        </Show>
    }
}

fn render_franchise_details(
    creature: &Creature,
    state: AppState,
    lang: Language,
    profile_expanded: RwSignal<bool>,
) -> AnyView {
    match &creature.details {
        FranchiseDetails::Pokemon {
            national_id,
            generation,
            is_alt_form,
            abilities,
            stats,
            evolutions,
        } => {
            let bst: u16 = stats.iter().sum();
            let labels = pokemon_stat_labels(lang);
            let stat_rows = labels
                .iter()
                .zip(stats.iter())
                .map(|(lbl, val)| {
                    let pct = ((*val as f32 / 255.0) * 100.0).min(100.0);
                    view! {
                        <div class="stat-row">
                            <span class="stat-name">{*lbl}</span>
                            <span class="stat-val">{*val}</span>
                            <div class="stat-track">
                                <div class="stat-fill" style=format!("width:{pct:.1}%")></div>
                            </div>
                        </div>
                    }
                })
                .collect_view();
            let evos = evolutions.clone();
            view! {
                <>
                    <div class="meta-grid">
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Pokédex Nacional", "National Pokédex")}</div>
                            <div class="meta-value">{format!("#{national_id:04}")}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Generación", "Generation")}</div>
                            <div class="meta-value">{format!("Gen {generation}")}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Total Stats (BST)", "Total Stats (BST)")}</div>
                            <div class="meta-value">{bst}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Forma", "Form")}</div>
                            <div class="meta-value">
                                {if *is_alt_form {
                                    t(lang, "Alternativa", "Alternate")
                                } else {
                                    t(lang, "Base", "Base")
                                }}
                            </div>
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Habilidades", "Abilities")}</div>
                        <div class="meta-value">{abilities.join(", ")}</div>
                    </div>
                    <div class="stats-list">{stat_rows}</div>
                    {render_evo_strip(t(lang, "Cadena evolutiva", "Evolution Chain"), evos, &creature.id, state, lang)}
                </>
            }
            .into_any()
        }
        FranchiseDetails::Digimon {
            level,
            attribute,
            digi_type,
            x_antibody,
            fields,
            prior_evolutions,
            next_evolutions,
            profile,
        } => {
            let priors = prior_evolutions.clone();
            let nexts = next_evolutions.clone();
            let profile_text = profile.clone();
            view! {
                <>
                    <div class="meta-grid">
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Nivel", "Level")}</div>
                            <div class="meta-value">{level.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Atributo", "Attribute")}</div>
                            <div class="meta-value">{attribute.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Tipo", "Type")}</div>
                            <div class="meta-value">{digi_type.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"X-Antibody"</div>
                            <div class="meta-value">
                                {if *x_antibody {
                                    t(lang, "Sí", "Yes")
                                } else {
                                    "No"
                                }}
                            </div>
                        </div>
                    </div>
                    {profile_text.map(|text| {
                        let is_long = text.chars().count() > 210;
                        view! {
                            <div class="digi-profile-box">
                                <div class="meta-label">
                                    {t(lang, "Perfil (Reference Book)", "Profile (Reference Book)")}
                                </div>
                                <div
                                    class="digi-profile-content"
                                    class:collapsed=move || is_long && !profile_expanded.get()
                                >
                                    <p class="digi-profile-text">{text}</p>
                                </div>
                                <Show when=move || is_long>
                                    <button
                                        type="button"
                                        class="profile-toggle-btn"
                                        on:click=move |_| profile_expanded.update(|v| *v = !*v)
                                    >
                                        {move || {
                                            if profile_expanded.get() {
                                                t(lang, "Ver menos ▲", "See less ▲")
                                            } else {
                                                t(lang, "Ver más ▼", "See more ▼")
                                            }
                                        }}
                                    </button>
                                </Show>
                            </div>
                        }
                    })}
                    {if !fields.is_empty() {
                        view! {
                            <div class="tag-row">
                                {fields
                                    .iter()
                                    .map(|f| view! {
                                        <span class="field-badge-chip">
                                            {f.image.clone().map(|src| view! { <img src=src alt=f.name.clone() /> })}
                                            <span>{f.name.clone()}</span>
                                        </span>
                                    })
                                    .collect_view()}
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }}
                    {render_evo_strip(t(lang, "Evoluciones previas", "Prior Evolutions"), priors, &creature.id, state, lang)}
                    {render_evo_strip(t(lang, "Evoluciones siguientes", "Next Evolutions"), nexts, &creature.id, state, lang)}
                </>
            }
            .into_any()
        }
        FranchiseDetails::YuGiOh {
            card_id,
            frame_type,
            race,
            attribute,
            level,
            atk,
            def,
            archetype,
            alt_card_ids,
            desc,
        } => {
            let is_normal = frame_type.eq_ignore_ascii_case("normal");
            let effect_heading = if is_normal {
                t(lang, "Descripción (EN)", "Lore")
            } else {
                t(lang, "Efecto (EN)", "Effect")
            };
            view! {
                <>
                    <div class="meta-grid">
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Marco / Frame", "Frame")}</div>
                            <div class="meta-value">{frame_type.to_uppercase()}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Raza", "Type / Race")}</div>
                            <div class="meta-value">{race.clone()}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Atributo", "Attribute")}</div>
                            <div class="meta-value">{attribute.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Nivel / Rango / Link", "Level / Rank / Link")}</div>
                            <div class="meta-value">{level.map(|v| v.to_string()).unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"ATK / DEF"</div>
                            <div class="meta-value">
                                {format!(
                                    "{} / {}",
                                    atk.map(|v| if v < 0 { "?".into() } else { v.to_string() }).unwrap_or_else(|| "—".into()),
                                    def.map(|v| if v < 0 { "?".into() } else { v.to_string() }).unwrap_or_else(|| "—".into())
                                )}
                            </div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Arquetipo", "Archetype")}</div>
                            <div class="meta-value">{archetype.clone().unwrap_or_else(|| t(lang, "Genérico", "Generic").into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Passcode"</div>
                            <div class="meta-value">{card_id.to_string()}</div>
                        </div>
                        {if !alt_card_ids.is_empty() {
                            view! {
                                <div class="meta-box">
                                    <div class="meta-label">{t(lang, "Artes Alternativos", "Alt Artworks")}</div>
                                    <div class="meta-value">{format!("+{}", alt_card_ids.len())}</div>
                                </div>
                            }.into_any()
                        } else {
                            view! { <div></div> }.into_any()
                        }}
                    </div>
                    {desc.clone().map(|text| view! {
                        <div class="card-effect-box">
                            <div class="meta-label">{effect_heading}</div>
                            <p class="card-effect-text">{text}</p>
                        </div>
                    })}
                </>
            }
            .into_any()
        }
        FranchiseDetails::Medabots {
            model_code,
            gender,
            head,
            right_arm,
            left_arm,
            legs,
            leg_type,
        } => {
            view! {
                <>
                    <div class="meta-grid">
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Código de Serie", "Model Code")}</div>
                            <div class="meta-value">{model_code.clone()}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Tinpet / Tipo", "Tinpet / Type")}</div>
                            <div class="meta-value">
                                {gender.clone().or_else(|| leg_type.clone()).unwrap_or_else(|| "Standard".into())}
                            </div>
                        </div>
                    </div>
                    <div class="meda-parts-grid">
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Cabeza", "Head")}</div>
                            <div class="meta-value">{head.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Piernas", "Legs")}</div>
                            <div class="meta-value">{legs.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Brazo Derecho", "Right Arm")}</div>
                            <div class="meta-value">{right_arm.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">{t(lang, "Brazo Izquierdo", "Left Arm")}</div>
                            <div class="meta-value">{left_arm.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                    </div>
                </>
            }
            .into_any()
        }
        FranchiseDetails::MonsterHunter {
            species,
            is_large,
            elements,
            ailments,
            weaknesses,
            games,
            danger,
        } => {
            view! {
                <div class="meta-grid">
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Especie", "Species")}</div>
                        <div class="meta-value">{species.clone()}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Tamaño", "Size")}</div>
                        <div class="meta-value">
                            {if *is_large {
                                t(lang, "Monstruo Grande", "Large Monster")
                            } else {
                                t(lang, "Pequeño", "Small")
                            }}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Peligro", "Danger")}</div>
                        <div class="meta-value">
                            {danger.as_ref().map(|d| format!("★ {d}")).unwrap_or_else(|| "—".into())}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Elementos", "Elements")}</div>
                        <div class="meta-value">
                            {if elements.is_empty() {
                                t(lang, "Físico", "Physical").into()
                            } else {
                                elements.join(", ")
                            }}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Estados alterados", "Ailments")}</div>
                        <div class="meta-value">
                            {if ailments.is_empty() {
                                t(lang, "Ninguno", "None").into()
                            } else {
                                ailments.join(", ")
                            }}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">{t(lang, "Debilidades", "Weaknesses")}</div>
                        <div class="meta-value">
                            {if weaknesses.is_empty() { "—".into() } else { weaknesses.join(", ") }}
                        </div>
                    </div>
                    <div class="meta-box" style="grid-column: 1 / -1;">
                        <div class="meta-label">{t(lang, "Apariciones", "Appearances")}</div>
                        <div class="meta-value" style="font-size:0.8rem;font-weight:500;">
                            {games.join(" · ")}
                        </div>
                    </div>
                </div>
            }
            .into_any()
        }
    }
}

fn render_evo_strip(
    title: &'static str,
    evos: Vec<EvoRef>,
    current_id: &str,
    state: AppState,
    lang: Language,
) -> AnyView {
    if evos.is_empty() {
        return view! { <div></div> }.into_any();
    }
    view! {
        <div class="evo-section">
            <h4>{title}</h4>
            <div class="evo-strip">
                {evos
                    .into_iter()
                    .map(|evo| {
                        let is_current = evo.id == current_id;
                        let eid = evo.id.clone();
                        let cond_text = if lang.is_en() {
                            evo.condition_en.clone().or_else(|| evo.condition_es.clone())
                        } else {
                            evo.condition_es.clone().or_else(|| evo.condition_en.clone())
                        };
                        let cond_icon = evo.condition_icon.clone();
                        let cond_kind = evo.condition_kind.clone();
                        let show_trade_icon = cond_kind.as_deref() == Some("trade");
                        view! {
                            <button
                                class="evo-chip"
                                class:current=is_current
                                on:click=move |_| {
                                    if state.get_creature_by_id(&eid).is_some() {
                                        state.inspect_creature(eid.clone());
                                    } else {
                                        state.show_toast(
                                            t(
                                                lang,
                                                "Esta evolución no está en el catálogo activo",
                                                "This evolution is not in the active catalog",
                                            )
                                            .to_string(),
                                        );
                                    }
                                }
                            >
                                {evo.image.map(|src| view! { <img src=src alt=evo.name.clone() loading="lazy" /> })}
                                <span>{evo.name}</span>
                                {cond_text.map(|txt| view! {
                                    <div class="evo-req">
                                        {if let Some(icon_url) = cond_icon {
                                            view! {
                                                <>
                                                    {if show_trade_icon {
                                                        view! { <EvoConditionIcon kind="trade".to_string() /> }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                    <img
                                                        src=icon_url
                                                        class="evo-req-item-icon"
                                                        alt=""
                                                        loading="lazy"
                                                        decoding="async"
                                                    />
                                                </>
                                            }.into_any()
                                        } else if let Some(k) = cond_kind {
                                            view! { <EvoConditionIcon kind=k /> }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                        <span class="evo-req-text">{txt}</span>
                                    </div>
                                })}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
    .into_any()
}

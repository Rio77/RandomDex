use crate::components::icons::FranchiseIcon;
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::{Creature, EvoRef, Franchise, FranchiseDetails};

#[component]
pub fn CreatureInspector() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <Show
            when=move || state.current_creature().is_some()
            fallback=move || view! {
                <section class="panel empty-stage">
                    <h2>"Creature Forge Studio"</h2>
                    <p>
                        "Explora Pokémon, Digimon, Yu-Gi-Oh!, Medabots y Monster Hunter con ruleta animada y búsqueda instantánea. "
                        "Abre «🧩 Ensambles» arriba cuando quieras armar fusiones o láminas de referencia."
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
                let c_for_meda = StoredValue::new(creature.clone());
                let has_secondary = creature.secondary_image.is_some();
                let active_name = creature.name.clone();

                let secondary_label = match creature.franchise {
                    Franchise::Pokemon => if use_sec { "Normal" } else { "✨ Shiny" },
                    Franchise::YuGiOh => if use_sec { "Arte Recortado" } else { "🃏 Carta Completa" },
                    Franchise::MonsterHunter => if use_sec { "Render" } else { "🛡 Icono Gremio" },
                    _ => "Alternar",
                };

                view! {
                    <section class="panel inspector-card" data-nonce=nonce>
                        <div class="inspector-header">
                            <div class="inspector-title-wrap">
                                <span class="franchise-chip" style=format!("background:{accent}")>
                                    <FranchiseIcon franchise=creature.franchise />
                                    <span>{creature.franchise.display_name()}</span>
                                </span>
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

                            <div class="roller-buttons">
                                <Show when=move || creature.franchise == Franchise::Medabots>
                                    <button
                                        class="btn-secondary"
                                        on:click=move |_| {
                                            c_for_meda.with_value(|c| state.send_medabot_parts_to_mecha(c));
                                        }
                                    >
                                        "🤖 Enviar 4 piezas a Mecha"
                                    </button>
                                </Show>
                                {if let Some(ref url) = img_url {
                                    let lb_url = url.clone();
                                    let lb_name = active_name.clone();
                                    view! {
                                        <button
                                            class="btn-secondary"
                                            on:click=move |_| {
                                                let matched_idx = gallery_for_zoom
                                                    .with_value(|list| list.iter().position(|g| g.url == lb_url));
                                                if let Some(idx) = matched_idx {
                                                    gallery_for_zoom.with_value(|list| {
                                                        state.open_gallery_lightbox(list.clone(), idx);
                                                    });
                                                } else {
                                                    state.open_single_lightbox(lb_url.clone(), lb_name.clone());
                                                }
                                            }
                                        >
                                            "🔎 Zoom"
                                        </button>
                                    }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                            </div>
                        </div>

                        <div class="inspector-body">
                            <div
                                class=reveal_class
                                draggable="true"
                                title="Clic en la imagen para hacer zoom · Arrastra al panel Ensambles"
                                on:dragstart=move |ev: web_sys::DragEvent| {
                                    if let Some(dt) = ev.data_transfer() {
                                        let _ = dt.set_data("text/plain", &format!("creature:{c_for_drag}"));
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
                                                    title="Clic para ampliar"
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
                                                "Configura tu URL de Cloudflare R2 para cargar las cartas sin hacer hotlinking a YGOPRODeck."
                                            </p>
                                            <button class="btn-secondary" on:click=move |_| state.settings_open.set(true)>
                                                "☁ Configurar R2"
                                            </button>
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
                                        .map(|t| view! { <span class="tag-badge">{t.clone()}</span> })
                                        .collect_view()}
                                </div>

                                {render_franchise_details(&creature, state)}

                                <Show
                                    when=move || state.blueprint_open.get()
                                    fallback=move || view! {
                                        <button
                                            class="mini-btn"
                                            style="width:fit-content;"
                                            on:click=move |_| state.blueprint_open.set(true)
                                        >
                                            "🧩 Abrir Ensambles para asignar partes"
                                        </button>
                                    }
                                >
                                    <div class="assign-box">
                                        <div class="meta-label">"Asignar manualmente a un slot (sin duplicar al navegar):"</div>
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
                                                                    state.assign_creature_to_slot(idx, cid_inner.clone());
                                                                }
                                                            >
                                                                {s.label}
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

fn render_franchise_details(creature: &Creature, state: AppState) -> AnyView {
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
            let labels = ["PS", "Ataque", "Defensa", "At. Esp.", "Def. Esp.", "Velocidad"];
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
                            <div class="meta-label">"Pokédex Nacional"</div>
                            <div class="meta-value">{format!("#{national_id:04}")}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Generación"</div>
                            <div class="meta-value">{format!("Gen {generation}")}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Total Stats (BST)"</div>
                            <div class="meta-value">{bst}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Forma"</div>
                            <div class="meta-value">{if *is_alt_form { "Alternativa" } else { "Base" }}</div>
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Habilidades"</div>
                        <div class="meta-value">{abilities.join(", ")}</div>
                    </div>
                    <div class="stats-list">{stat_rows}</div>
                    {render_evo_strip("Cadena evolutiva", evos, state)}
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
        } => {
            let priors = prior_evolutions.clone();
            let nexts = next_evolutions.clone();
            view! {
                <>
                    <div class="meta-grid">
                        <div class="meta-box">
                            <div class="meta-label">"Nivel"</div>
                            <div class="meta-value">{level.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Atributo"</div>
                            <div class="meta-value">{attribute.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Tipo"</div>
                            <div class="meta-value">{digi_type.clone().unwrap_or_else(|| "Unknown".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"X-Antibody"</div>
                            <div class="meta-value">{if *x_antibody { "Sí" } else { "No" }}</div>
                        </div>
                    </div>
                    {if !fields.is_empty() {
                        view! {
                            <div class="tag-row">
                                {fields
                                    .iter()
                                    .map(|f| view! {
                                        <span class="evo-chip" style="cursor:default;">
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
                    {render_evo_strip("Evoluciones previas", priors, state)}
                    {render_evo_strip("Evoluciones siguientes", nexts, state)}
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
        } => {
            view! {
                <div class="meta-grid">
                    <div class="meta-box">
                        <div class="meta-label">"Marco / Frame"</div>
                        <div class="meta-value">{frame_type.to_uppercase()}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Raza"</div>
                        <div class="meta-value">{race.clone()}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Atributo"</div>
                        <div class="meta-value">{attribute.clone().unwrap_or_else(|| "—".into())}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Nivel / Rango / Link"</div>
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
                        <div class="meta-label">"Arquetipo"</div>
                        <div class="meta-value">{archetype.clone().unwrap_or_else(|| "Genérico".into())}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Passcode"</div>
                        <div class="meta-value">{card_id.to_string()}</div>
                    </div>
                    {if !alt_card_ids.is_empty() {
                        view! {
                            <div class="meta-box">
                                <div class="meta-label">"Artes Alternativos"</div>
                                <div class="meta-value">{format!("+{}", alt_card_ids.len())}</div>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }}
                </div>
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
                            <div class="meta-label">"Código de Serie"</div>
                            <div class="meta-value">{model_code.clone()}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Tinpet / Tipo"</div>
                            <div class="meta-value">
                                {gender.clone().or_else(|| leg_type.clone()).unwrap_or_else(|| "Standard".into())}
                            </div>
                        </div>
                    </div>
                    <div class="meda-parts-grid">
                        <div class="meta-box">
                            <div class="meta-label">"Cabeza"</div>
                            <div class="meta-value">{head.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Piernas"</div>
                            <div class="meta-value">{legs.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Brazo Derecho"</div>
                            <div class="meta-value">{right_arm.clone().unwrap_or_else(|| "—".into())}</div>
                        </div>
                        <div class="meta-box">
                            <div class="meta-label">"Brazo Izquierdo"</div>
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
                        <div class="meta-label">"Especie"</div>
                        <div class="meta-value">{species.clone()}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Tamaño"</div>
                        <div class="meta-value">{if *is_large { "Monstruo Grande" } else { "Pequeño" }}</div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Peligro"</div>
                        <div class="meta-value">
                            {danger.as_ref().map(|d| format!("★ {d}")).unwrap_or_else(|| "—".into())}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Elementos"</div>
                        <div class="meta-value">
                            {if elements.is_empty() { "Físico".into() } else { elements.join(", ") }}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Estados alterados"</div>
                        <div class="meta-value">
                            {if ailments.is_empty() { "Ninguno".into() } else { ailments.join(", ") }}
                        </div>
                    </div>
                    <div class="meta-box">
                        <div class="meta-label">"Debilidades"</div>
                        <div class="meta-value">
                            {if weaknesses.is_empty() { "—".into() } else { weaknesses.join(", ") }}
                        </div>
                    </div>
                    <div class="meta-box" style="grid-column: 1 / -1;">
                        <div class="meta-label">"Apariciones"</div>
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

fn render_evo_strip(title: &'static str, evos: Vec<EvoRef>, state: AppState) -> AnyView {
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
                        let eid = evo.id.clone();
                        view! {
                            <button
                                class="evo-chip"
                                on:click=move |_| {
                                    if state.get_creature_by_id(&eid).is_some() {
                                        state.inspect_creature(eid.clone());
                                    } else {
                                        state.show_toast("Esta evolución no está en el catálogo activo".into());
                                    }
                                }
                            >
                                {evo.image.map(|src| view! { <img src=src alt=evo.name.clone() loading="lazy" /> })}
                                <span>{evo.name}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
    .into_any()
}

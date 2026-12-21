use crate::components::icons::IconTargetMode;
use crate::exporter::export_reference_sheet_png;
use crate::i18n::{t, template_label, translate_slot_label};
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::BlueprintTemplate;

#[component]
pub fn BlueprintPanel() -> impl IntoView {
    let state = expect_context::<AppState>();
    let new_slot_label = RwSignal::new(String::new());
    let drag_over_idx = RwSignal::new(Option::<usize>::None);

    let templates = [
        BlueprintTemplate::ClassicAnatomy,
        BlueprintTemplate::QuickChallenge,
        BlueprintTemplate::MedabotMecha,
        BlueprintTemplate::Custom,
    ];

    view! {
        <section class="panel blueprint-panel">
            <div class="blueprint-header">
                <div class="blueprint-title-row">
                    <input
                        class="blueprint-title-input"
                        type="text"
                        prop:value=move || state.blueprint.get().name
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            state.blueprint.update(|bp| bp.name = val);
                        }
                        aria-label=move || t(state.lang.get(), "Nombre del Ensamble", "Assembly name")
                    />
                    <button
                        class="mini-btn"
                        title=move || t(state.lang.get(), "Ver proyectos guardados", "View saved projects")
                        on:click=move |_| state.saved_open.set(true)
                    >
                        {move || format!("📁 {}", state.saved_blueprints.get().len())}
                    </button>
                    <button
                        class="mini-btn mobile-only-inline"
                        title=move || t(state.lang.get(), "Ocultar panel de Ensambles", "Hide Assemblies panel")
                        on:click=move |_| state.blueprint_open.set(false)
                    >
                        "✕"
                    </button>
                </div>

                <div class="template-tabs">
                    {templates
                        .into_iter()
                        .map(|tpl| {
                            let tab_count = move || {
                                if state.blueprint.get().template == tpl {
                                    state
                                        .blueprint
                                        .get()
                                        .slots
                                        .iter()
                                        .filter(|s| s.creature_id.is_some())
                                        .count()
                                } else {
                                    state
                                        .blueprint_tabs
                                        .get()
                                        .get(&tpl)
                                        .map(|b| b.slots.iter().filter(|s| s.creature_id.is_some()).count())
                                        .unwrap_or(0)
                                }
                            };
                            view! {
                                <button
                                    class="template-tab"
                                    class:active=move || state.blueprint.get().template == tpl
                                    on:click=move |_| state.switch_template(tpl)
                                >
                                    {move || {
                                        let lbl = template_label(state.lang.get(), tpl);
                                        let n = tab_count();
                                        if n > 0 { format!("{lbl} · {n}") } else { lbl.to_string() }
                                    }}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <Show when=move || state.pending_assign_id.get().is_some()>
                <div class="pending-assign-banner">
                    <span>
                        {move || {
                            let lang = state.lang.get();
                            let name = state
                                .pending_assign_id
                                .get()
                                .and_then(|id| state.get_creature_by_id(&id))
                                .map(|c| c.name)
                                .unwrap_or_default();
                            format!(
                                "{} «{name}»",
                                t(lang, "Toca una parte para asignar", "Tap a slot to assign")
                            )
                        }}
                    </span>
                    <button
                        type="button"
                        class="mini-btn"
                        on:click=move |_| {
                            state.pending_assign_id.set(None);
                            state.pending_assign_shiny.set(false);
                        }
                    >
                        {move || t(state.lang.get(), "Cancelar", "Cancel")}
                    </button>
                </div>
            </Show>

            <div class="slot-list">
                {move || {
                    let lang = state.lang.get();
                    let bp = state.blueprint.get();
                    let target = state.target_slot.get();
                    let ygo_base = state.ygo_base_url.get();
                    let ygo_direct = state.ygo_allow_direct_preview.get();
                    let pending_assign = state.pending_assign_id.get().is_some();
                    let is_custom = bp.template == BlueprintTemplate::Custom;
                    let can_remove = bp.slots.len() > 1;

                    bp.slots
                        .into_iter()
                        .enumerate()
                        .map(|(idx, slot)| {
                            let creature = slot
                                .creature_id
                                .as_deref()
                                .and_then(|id| state.get_creature_by_id(id));
                            let is_shiny = slot.shiny;
                            let thumb_url = creature
                                .as_ref()
                                .and_then(|c| c.resolve_image_url(&ygo_base, is_shiny, ygo_direct));
                            let is_targeted = target == Some(idx);
                            let locked = slot.locked;
                            let note_val = slot.note.clone();
                            let inspect_id = slot.creature_id.clone();
                            let has_creature = inspect_id.is_some();
                            let disp_label = translate_slot_label(lang, &slot.label);

                            view! {
                                <div
                                    class="slot-card"
                                    class:targeted=is_targeted
                                    class:locked=locked
                                    class:inspectable=has_creature && !pending_assign
                                    class:awaiting-assign=pending_assign && !locked
                                    class:drag-over=move || drag_over_idx.get() == Some(idx)
                                    draggable="true"
                                    on:click=move |_| {
                                        if state.pending_assign_id.get_untracked().is_some() {
                                            state.complete_pending_assign(idx);
                                        } else if let Some(ref cid) = inspect_id {
                                            state.inspect_creature_variant(cid.clone(), is_shiny);
                                            let is_mobile = web_sys::window()
                                                .and_then(|w| w.inner_width().ok())
                                                .and_then(|v| v.as_f64())
                                                .map(|w| w <= 768.0)
                                                .unwrap_or(false);
                                            if is_mobile {
                                                state.blueprint_open.set(false);
                                            }
                                        }
                                    }
                                    on:dragstart=move |ev: web_sys::DragEvent| {
                                        if let Some(dt) = ev.data_transfer() {
                                            let _ = dt.set_data("text/plain", &format!("slot:{idx}"));
                                        }
                                    }
                                    on:dragover=move |ev: web_sys::DragEvent| {
                                        ev.prevent_default();
                                        drag_over_idx.set(Some(idx));
                                    }
                                    on:dragleave=move |_| {
                                        if drag_over_idx.get_untracked() == Some(idx) {
                                            drag_over_idx.set(None);
                                        }
                                    }
                                    on:drop=move |ev: web_sys::DragEvent| {
                                        ev.prevent_default();
                                        drag_over_idx.set(None);
                                        if let Some(dt) = ev.data_transfer() {
                                            if let Ok(payload) = dt.get_data("text/plain") {
                                                if let Some(raw_cid) = payload.strip_prefix("creature:") {
                                                    let (cid, dropped_shiny) = match raw_cid.strip_suffix("|shiny") {
                                                        Some(clean) => (clean, true),
                                                        None => (raw_cid, false),
                                                    };
                                                    state.assign_creature_to_slot(idx, cid.to_string(), dropped_shiny);
                                                } else if let Some(src_s) = payload.strip_prefix("slot:") {
                                                    if let Ok(src_idx) = src_s.parse::<usize>() {
                                                        state.blueprint.update(|b| b.swap_slots(src_idx, idx));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                >
                                    <div class="slot-top">
                                        <button
                                            class="slot-label-btn"
                                            title=t(lang, "Apuntar próximo sorteo a este slot", "Target next roll to this slot")
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                if state.pending_assign_id.get_untracked().is_some() {
                                                    state.complete_pending_assign(idx);
                                                    return;
                                                }
                                                if state.target_slot.get_untracked() == Some(idx) {
                                                    state.target_slot.set(None);
                                                } else {
                                                    state.target_slot.set(Some(idx));
                                                    state.auto_assign.set(true);
                                                }
                                            }
                                        >
                                            <span>
                                                {if is_targeted {
                                                    view! { <IconTargetMode /> }.into_any()
                                                } else {
                                                    view! { "·" }.into_any()
                                                }}
                                            </span>
                                            <span>{disp_label}</span>
                                        </button>

                                        <div class="slot-actions" on:click=move |ev| ev.stop_propagation()>
                                            <button
                                                class="slot-icon-btn"
                                                title=t(lang, "Sortear solo este slot", "Roll only this slot")
                                                disabled=locked
                                                on:click=move |_| state.trigger_roll(Some(idx))
                                            >
                                                "🎲"
                                            </button>
                                            <button
                                                class="slot-icon-btn"
                                                class:active=locked
                                                title=t(lang, "Bloquear / desbloquear", "Lock / unlock")
                                                on:click=move |_| {
                                                    state.blueprint.update(|b| {
                                                        if let Some(s) = b.slots.get_mut(idx) {
                                                            s.locked = !s.locked;
                                                        }
                                                    });
                                                }
                                            >
                                                {if locked { "🔒" } else { "🔓" }}
                                            </button>
                                            <button
                                                class="slot-icon-btn"
                                                title=t(lang, "Limpiar slot", "Clear slot")
                                                on:click=move |_| {
                                                    state.blueprint.update(|b| {
                                                        if let Some(s) = b.slots.get_mut(idx) {
                                                            s.creature_id = None;
                                                            s.shiny = false;
                                                            s.note.clear();
                                                        }
                                                    });
                                                }
                                            >
                                                "✕"
                                            </button>
                                            <Show when=move || is_custom && can_remove>
                                                <button
                                                    class="slot-icon-btn"
                                                    title=t(lang, "Eliminar slot custom", "Remove custom slot")
                                                    on:click=move |_| {
                                                        state.blueprint.update(|b| b.remove_slot(idx));
                                                        if state.target_slot.get_untracked() == Some(idx) {
                                                            state.target_slot.set(None);
                                                        }
                                                    }
                                                >
                                                    "🗑"
                                                </button>
                                            </Show>
                                        </div>
                                    </div>

                                    <div class="slot-body">
                                        <div class="slot-thumb">
                                            {match (thumb_url, creature.as_ref()) {
                                                (Some(src), Some(c)) => {
                                                    let zoom_src = src.clone();
                                                    let zoom_lbl = c.name.clone();
                                                    view! {
                                                        <img
                                                            src=src
                                                            alt=c.name.clone()
                                                            loading="lazy"
                                                            class="zoomable"
                                                            title=t(lang, "Clic para ampliar", "Click to zoom")
                                                            on:click=move |ev| {
                                                                if state.pending_assign_id.get_untracked().is_none() {
                                                                    ev.stop_propagation();
                                                                    state.open_single_lightbox(zoom_src.clone(), zoom_lbl.clone());
                                                                }
                                                            }
                                                        />
                                                    }.into_any()
                                                },
                                                (None, Some(c)) => view! {
                                                    <span style=format!("color:{}", c.franchise.accent_color())>
                                                        {c.franchise.short_badge()}
                                                    </span>
                                                }.into_any(),
                                                _ => view! { <span>"—"</span> }.into_any(),
                                            }}
                                        </div>
                                        <div class="slot-info">
                                            {match creature {
                                                Some(c) => view! {
                                                    <>
                                                        <div class="slot-creature-name">
                                                            {if is_shiny { format!("✨ {}", c.name) } else { c.name }}
                                                        </div>
                                                        <div class="slot-creature-meta" style=format!("color:{}", c.franchise.accent_color())>
                                                            {format!(
                                                                "{} {}",
                                                                c.franchise.display_name(),
                                                                c.dex_number.unwrap_or_default()
                                                            )}
                                                        </div>
                                                    </>
                                                }.into_any(),
                                                None => view! {
                                                    <div class="slot-creature-meta">
                                                        {t(lang, "Vacío — arrastra o sortea", "Empty — drag or roll")}
                                                    </div>
                                                }.into_any(),
                                            }}
                                        </div>
                                    </div>

                                    <input
                                        class="slot-note"
                                        type="text"
                                        placeholder=t(lang, "Nota (ej. solo los cuernos, metálico...)", "Note (e.g. horns only, metallic...)")
                                        prop:value=note_val
                                        on:click=move |ev| ev.stop_propagation()
                                        on:input=move |ev| {
                                            let v = event_target_value(&ev);
                                            state.blueprint.update(|b| {
                                                if let Some(s) = b.slots.get_mut(idx) {
                                                    s.note = v;
                                                }
                                            });
                                        }
                                    />
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>

            <div class="add-slot-row">
                <input
                    type="text"
                    placeholder=move || t(state.lang.get(), "Nueva parte custom (ej. Alas, Arma)...", "New custom part (e.g. Wings, Weapon)...")
                    prop:value=move || new_slot_label.get()
                    on:input=move |ev| new_slot_label.set(event_target_value(&ev))
                    on:keydown=move |ev: web_sys::KeyboardEvent| {
                        if ev.key() == "Enter" {
                            let lbl = new_slot_label.get_untracked();
                            if !lbl.trim().is_empty() {
                                state.blueprint.update(|b| b.add_custom_slot(lbl));
                                new_slot_label.set(String::new());
                            }
                        }
                    }
                />
                <button
                    class="mini-btn"
                    on:click=move |_| {
                        let lbl = new_slot_label.get_untracked();
                        if !lbl.trim().is_empty() {
                            state.blueprint.update(|b| b.add_custom_slot(lbl));
                            new_slot_label.set(String::new());
                        }
                    }
                >
                    {move || t(state.lang.get(), "+ Añadir", "+ Add")}
                </button>
            </div>

            <div class="blueprint-footer">
                <button
                    class="btn-secondary"
                    disabled=move || state.is_batch_rolling.get()
                    on:click=move |_| state.batch_roll_unlocked(false)
                >
                    {move || t(state.lang.get(), "🔄 Re-sortear libres", "🔄 Re-roll unlocked")}
                </button>
                <button
                    class="btn-secondary btn-danger"
                    on:click=move |_| {
                        state.blueprint.update(|b| b.clear_unlocked());
                        let lang = state.lang.get_untracked();
                        state.show_toast(t(lang, "Slots desbloqueados limpiados", "Unlocked slots cleared").to_string());
                    }
                >
                    {move || t(state.lang.get(), "Limpiar libres", "Clear unlocked")}
                </button>
                <button
                    class="btn-secondary"
                    on:click=move |_| state.save_current_blueprint()
                >
                    {move || t(state.lang.get(), "💾 Guardar", "💾 Save")}
                </button>
                <button
                    class="btn-secondary"
                    on:click=move |_| state.share_blueprint_url()
                >
                    {move || t(state.lang.get(), "🔗 Compartir URL", "🔗 Share URL")}
                </button>
                <button
                    class="btn-primary span-2"
                    on:click=move |_| export_reference_sheet_png(state)
                >
                    {move || t(state.lang.get(), "🖼 Exportar Lámina PNG", "🖼 Export PNG Sheet")}
                </button>
            </div>
        </section>
    }
}

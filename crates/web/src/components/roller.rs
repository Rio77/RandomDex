use crate::components::icons::{IconComplete, IconFreeMode, IconTargetMode};
use crate::i18n::{t, translate_slot_label};
use crate::state::{AppState, ReelPhase};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

const CARD_STRIDE: i32 = 118;
const HALF_CARD: i32 = 54;
const LOOP_PAD: usize = 5;

#[component]
pub fn RollerStage() -> impl IntoView {
    let state = expect_context::<AppState>();

    let touch_start_x = RwSignal::new(Option::<f64>::None);
    let touch_start_y = RwSignal::new(Option::<f64>::None);
    let mouse_start_x = RwSignal::new(Option::<f64>::None);
    let touch_drag_px = RwSignal::new(0.0_f64);
    let touch_dragging = RwSignal::new(false);
    let suppress_click = RwSignal::new(false);

    let target_label = move || {
        let lang = state.lang.get();
        let bp = state.blueprint.get();
        if let Some(idx) = state.target_slot.get() {
            bp.slots
                .get(idx)
                .map(|s| {
                    format!(
                        "{}: {}",
                        t(lang, "Objetivo", "Target"),
                        translate_slot_label(lang, &s.label)
                    )
                })
                .unwrap_or_else(|| t(lang, "Siguiente slot libre", "Next empty slot").to_string())
        } else if let Some(idx) = bp.first_empty_unlocked_index() {
            bp.slots
                .get(idx)
                .map(|s| format!("Auto: {}", translate_slot_label(lang, &s.label)))
                .unwrap_or_else(|| t(lang, "Sin slot libre", "No empty slot").to_string())
        } else {
            t(lang, "Todos los slots ocupados", "All slots filled").to_string()
        }
    };

    let track_style = move || {
        let len = state.reel_items.get().len() as i32;
        let pad = if len > LOOP_PAD as i32 {
            LOOP_PAD as i32
        } else {
            0
        };
        let shifted = state.reel_shifted.get();
        let winner_pos = state.reel_winner_pos.get() as i32;
        let browse = state.reel_browse_offset.get();
        let real_center = if shifted && len > 0 {
            (winner_pos + browse).rem_euclid(len)
        } else {
            0
        };
        let visual_center = real_center + pad;
        let drag_px = touch_drag_px.get();
        let px = (visual_center * CARD_STRIDE + HALF_CARD) as f64 - drag_px;
        format!("transform: translateX(-{px:.1}px);")
    };

    let ready = move || !state.creatures.get().is_empty();
    let is_rolling = move || state.reel_phase.get() == ReelPhase::Rolling;
    let can_browse = move || !is_rolling() && state.reel_items.get().len() > 1;

    let scroll_reel = move |delta: i32| {
        let len = state.reel_items.get_untracked().len() as i32;
        let winner = state.reel_winner_pos.get_untracked() as i32;
        if len <= 1 {
            return;
        }
        state.reel_browse_offset.update(|off| {
            let cur = (winner + *off).rem_euclid(len);
            let next = (cur + delta).rem_euclid(len);
            *off = next - winner;
        });
    };

    let finish_mouse_drag = move || {
        if mouse_start_x.get_untracked().is_none() {
            return;
        }
        if touch_dragging.get_untracked() {
            let rem = touch_drag_px.get_untracked();
            if rem.abs() > 28.0 {
                scroll_reel(if rem > 0.0 { -1 } else { 1 });
            }
        }
        touch_drag_px.set(0.0);
        touch_dragging.set(false);
        mouse_start_x.set(None);
        if suppress_click.get_untracked() {
            spawn_local(async move {
                TimeoutFuture::new(120).await;
                suppress_click.set(false);
            });
        }
    };

    view! {
        <section class="panel roller-card">
            <div class="roller-top">
                <Show
                    when=move || state.auto_assign.get()
                    fallback=move || view! {
                        <button
                            type="button"
                            class="target-badge target-badge-btn"
                            title=move || t(
                                state.lang.get(),
                                "Activar modo Auto (añadir sorteos automáticamente al Ensamble)",
                                "Enable Auto mode (auto-add rolls to Assembly)",
                            )
                            on:click=move |_| {
                                state.auto_assign.set(true);
                                state.target_slot.set(None);
                            }
                        >
                            <IconFreeMode />
                            <strong>{move || t(state.lang.get(), "Modo Libre", "Free Mode")}</strong>
                        </button>
                    }
                >
                    <div class="target-badge-group">
                        <button
                            type="button"
                            class="target-badge target-badge-btn active"
                            title=move || t(
                                state.lang.get(),
                                "Volver a Modo Libre",
                                "Switch back to Free Mode",
                            )
                            on:click=move |_| {
                                state.auto_assign.set(false);
                                state.target_slot.set(None);
                            }
                        >
                            <IconTargetMode />
                            <strong>{target_label}</strong>
                        </button>
                        <Show when=move || state.target_slot.get().is_some()>
                            <button
                                type="button"
                                class="slot-icon-btn target-clear-btn"
                                title=move || t(state.lang.get(), "Volver a selección automática", "Back to auto target")
                                on:click=move |_| state.target_slot.set(None)
                            >
                                "✕"
                            </button>
                        </Show>
                    </div>
                </Show>

                <div class="roller-buttons">
                    <Show when=is_rolling>
                        <button class="btn-secondary" on:click=move |_| state.skip_roll()>
                            {move || t(state.lang.get(), "⏭ Saltar", "⏭ Skip")}
                        </button>
                    </Show>
                    <Show when=move || state.blueprint_open.get() || state.auto_assign.get()>
                        <button
                            class="btn-secondary"
                            disabled=move || !ready() || is_rolling() || state.is_batch_rolling.get()
                            on:click=move |_| state.batch_roll_unlocked(true)
                            title=move || t(
                                state.lang.get(),
                                "Rellena automáticamente los slots vacíos del ensamble actual",
                                "Automatically fills empty slots in the current assembly",
                            )
                        >
                            <IconComplete />
                            <span>{move || t(state.lang.get(), "Completar", "Complete")}</span>
                        </button>
                    </Show>
                    <button
                        class="btn-primary"
                        disabled=move || !ready() || is_rolling() || state.is_batch_rolling.get()
                        on:click=move |_| state.trigger_roll(state.target_slot.get_untracked())
                    >
                        <span class="dice-emoji" aria-hidden="true">"🎲"</span>
                        <span>
                            {move || {
                                let lang = state.lang.get();
                                if is_rolling() {
                                    t(lang, "SORTEANDO...", "ROLLING...")
                                } else {
                                    t(lang, "SORTEAR", "ROLL")
                                }
                            }}
                        </span>
                    </button>
                </div>
            </div>

            <div
                class="reel-viewport"
                class:can-drag=can_browse
                class:dragging=move || touch_dragging.get()
                on:mousedown=move |ev: web_sys::MouseEvent| {
                    if !can_browse() || ev.button() != 0 {
                        return;
                    }
                    ev.prevent_default();
                    mouse_start_x.set(Some(ev.client_x() as f64));
                    touch_drag_px.set(0.0);
                    touch_dragging.set(false);
                    suppress_click.set(false);
                }
                on:mousemove=move |ev: web_sys::MouseEvent| {
                    if !can_browse() {
                        return;
                    }
                    let Some(sx) = mouse_start_x.get_untracked() else {
                        return;
                    };
                    let cx = ev.client_x() as f64;
                    let mut dx = cx - sx;
                    if !touch_dragging.get_untracked() {
                        if dx.abs() > 5.0 {
                            touch_dragging.set(true);
                            suppress_click.set(true);
                        } else {
                            return;
                        }
                    }
                    let stride = CARD_STRIDE as f64;
                    let mut new_sx = sx;
                    while dx.abs() >= stride {
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        scroll_reel(if dx > 0.0 { -1 } else { 1 });
                        new_sx += dir * stride;
                        dx = cx - new_sx;
                    }
                    if (new_sx - sx).abs() > 0.0 {
                        mouse_start_x.set(Some(new_sx));
                    }
                    touch_drag_px.set(dx);
                }
                on:mouseup=move |_| finish_mouse_drag()
                on:mouseleave=move |_| finish_mouse_drag()
                on:touchstart=move |ev: web_sys::TouchEvent| {
                    if !can_browse() || ev.touches().length() != 1 {
                        return;
                    }
                    if let Some(t) = ev.touches().get(0) {
                        touch_start_x.set(Some(t.client_x() as f64));
                        touch_start_y.set(Some(t.client_y() as f64));
                        touch_drag_px.set(0.0);
                        touch_dragging.set(false);
                        suppress_click.set(false);
                    }
                }
                on:touchmove=move |ev: web_sys::TouchEvent| {
                    if !can_browse() {
                        return;
                    }
                    let (Some(sx), Some(sy)) = (touch_start_x.get_untracked(), touch_start_y.get_untracked()) else {
                        return;
                    };
                    let Some(t) = ev.touches().get(0) else {
                        return;
                    };
                    let cx = t.client_x() as f64;
                    let cy = t.client_y() as f64;
                    let mut dx = cx - sx;
                    let dy = cy - sy;

                    if !touch_dragging.get_untracked() {
                        if dx.abs() > 8.0 && dx.abs() > dy.abs() {
                            touch_dragging.set(true);
                            suppress_click.set(true);
                        } else {
                            return;
                        }
                    }

                    ev.prevent_default();
                    let stride = CARD_STRIDE as f64;
                    let mut new_sx = sx;
                    while dx.abs() >= stride {
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        scroll_reel(if dx > 0.0 { -1 } else { 1 });
                        new_sx += dir * stride;
                        dx = cx - new_sx;
                    }
                    if (new_sx - sx).abs() > 0.0 {
                        touch_start_x.set(Some(new_sx));
                    }
                    touch_drag_px.set(dx);
                }
                on:touchend=move |_| {
                    if touch_dragging.get_untracked() {
                        let rem = touch_drag_px.get_untracked();
                        if rem.abs() > 28.0 {
                            scroll_reel(if rem > 0.0 { -1 } else { 1 });
                        }
                    }
                    touch_drag_px.set(0.0);
                    touch_dragging.set(false);
                    touch_start_x.set(None);
                    touch_start_y.set(None);
                    if suppress_click.get_untracked() {
                        spawn_local(async move {
                            TimeoutFuture::new(120).await;
                            suppress_click.set(false);
                        });
                    }
                }
                on:touchcancel=move |_| {
                    touch_drag_px.set(0.0);
                    touch_dragging.set(false);
                    touch_start_x.set(None);
                    touch_start_y.set(None);
                    suppress_click.set(false);
                }
            >
                <div class="reel-pointer"></div>

                <Show when=can_browse>
                    <button
                        class="reel-nav reel-nav-left"
                        title=move || t(state.lang.get(), "Ver opciones anteriores de la ruleta (bucle)", "Previous reel options (loop)")
                        on:mousedown=move |ev| ev.stop_propagation()
                        on:touchstart=move |ev| ev.stop_propagation()
                        on:click=move |_| scroll_reel(-2)
                    >
                        "‹"
                    </button>
                    <button
                        class="reel-nav reel-nav-right"
                        title=move || t(state.lang.get(), "Ver siguientes opciones de la ruleta (bucle)", "Next reel options (loop)")
                        on:mousedown=move |ev| ev.stop_propagation()
                        on:touchstart=move |ev| ev.stop_propagation()
                        on:click=move |_| scroll_reel(2)
                    >
                        "›"
                    </button>
                </Show>

                <Show
                    when=move || !state.reel_items.get().is_empty()
                    fallback=move || view! {
                        <div class="reel-placeholder">
                            {move || t(
                                state.lang.get(),
                                "Pulsa «SORTEAR» o usa Ctrl+K para explorar los 5 universos",
                                "Press ROLL or use Ctrl+K to explore all 5 universes",
                            )}
                        </div>
                    }
                >
                    <div
                        class="reel-track"
                        class:animating=move || state.reel_shifted.get() && is_rolling()
                        class:browsing=move || !is_rolling() && state.reel_shifted.get() && !touch_dragging.get()
                        style=track_style
                    >
                        {move || {
                            let items = state.reel_items.get();
                            let len = items.len();
                            let selected_pos = state.selected_reel_pos.get();
                            let winner_pos = state.reel_winner_pos.get();
                            let all = state.creatures.get();
                            let ygo_base = state.ygo_base_url.get();
                            let ygo_direct = state.ygo_allow_direct_preview.get();
                            let phase = state.reel_phase.get();
                            let clickable = phase != ReelPhase::Rolling;
                            let lang = state.lang.get();

                            let mut visual_order: Vec<(usize, usize)> = Vec::with_capacity(len + LOOP_PAD * 2);
                            if len > LOOP_PAD {
                                for p in (len - LOOP_PAD)..len {
                                    visual_order.push((p, items[p]));
                                }
                            }
                            for (p, &c_idx) in items.iter().enumerate() {
                                visual_order.push((p, c_idx));
                            }
                            if len > LOOP_PAD {
                                for p in 0..LOOP_PAD {
                                    visual_order.push((p, items[p]));
                                }
                            }

                            visual_order
                                .into_iter()
                                .filter_map(|(pos, c_idx)| {
                                    let c = all.get(c_idx)?.clone();
                                    let is_selected = phase == ReelPhase::Revealing
                                        && selected_pos.unwrap_or(winner_pos) == pos;
                                    let is_original_winner =
                                        phase == ReelPhase::Revealing && pos == winner_pos;
                                    let img_url = c.reel_thumb_url(&ygo_base, ygo_direct);
                                    let accent = c.franchise.accent_color();
                                    let badge = c.franchise.short_badge();
                                    let cname = c.name.clone();
                                    let cid = c.id.clone();
                                    let cname_pick = c.name.clone();
                                    let img_loading = if (pos as i32 - winner_pos as i32).abs() <= 5 {
                                        "eager"
                                    } else {
                                        "lazy"
                                    };

                                    Some(view! {
                                        <button
                                            type="button"
                                            class="reel-card"
                                            class:winner=is_selected
                                            class:original-winner=is_original_winner && !is_selected
                                            class:clickable=clickable
                                            style=format!("--card-accent:{accent}")
                                            title=if clickable {
                                                format!("{}: {cname}", t(lang, "Clic para elegir", "Click to pick"))
                                            } else {
                                                cname.clone()
                                            }
                                            on:click=move |_| {
                                                if suppress_click.get_untracked() {
                                                    return;
                                                }
                                                if clickable {
                                                    state.pick_reel_option(
                                                        pos,
                                                        cid.clone(),
                                                        cname_pick.clone(),
                                                    );
                                                }
                                            }
                                        >
                                            {match img_url {
                                                Some(src) => view! {
                                                    <img src=src alt=cname.clone() loading=img_loading decoding="async" draggable="false" />
                                                }.into_any(),
                                                None => view! {
                                                    <div class="reel-card-monogram">{badge}</div>
                                                }.into_any(),
                                            }}
                                            <div class="reel-card-name">{cname.clone()}</div>
                                        </button>
                                    })
                                })
                                .collect_view()
                        }}
                    </div>
                </Show>
            </div>

            <Show when=can_browse>
                <div class="reel-hint">
                    {move || t(
                        state.lang.get(),
                        "💡 Haz clic en cualquier otra carta de la ruleta o recórrela en bucle con ‹ ›.",
                        "💡 Click any other card on the reel or loop through all options with ‹ ›.",
                    )}
                </div>
            </Show>
        </section>
    }
}

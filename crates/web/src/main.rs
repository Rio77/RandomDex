mod audio;
mod components;
mod exporter;
mod i18n;
mod state;

use components::{
    blueprint::BlueprintPanel,
    header::StudioHeader,
    icons::{
        IconAssemblies, IconFilter, IconFreeMode, IconSearch,
    },
    inspector::CreatureInspector,
    modals::{AndroidModal, FilterModal, GalleryModal, LightboxModal, OfflineModal, SavedModal, SearchModal},
    roller::RollerStage,
};
use i18n::t;
use leptos::prelude::*;
use state::AppState;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[component]
fn App() -> impl IntoView {
    let state = AppState::new();
    provide_context(state);
    state.init_on_mount();

    let filled_count = move || {
        state
            .blueprint
            .get()
            .slots
            .iter()
            .filter(|s| s.creature_id.is_some())
            .count()
    };
    let has_filled = move || filled_count() > 0;
    let filter_count = move || state.filter.get().active_filter_count();
    let has_filters = move || filter_count() > 0;

    // Global keyboard shortcuts
    Effect::new(move |_| {
        let Some(win) = web_sys::window() else { return };
        let cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
            let key = ev.key();
            let target_tag = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .map(|el| el.tag_name().to_lowercase())
                .unwrap_or_default();
            let is_typing = matches!(target_tag.as_str(), "input" | "textarea" | "select");

            if (ev.ctrl_key() || ev.meta_key()) && key.eq_ignore_ascii_case("k") {
                ev.prevent_default();
                state.search_open.set(true);
                return;
            }
            if key == "Escape" {
                if state.lightbox.get_untracked().is_some() {
                    state.lightbox.set(None);
                } else if state.gallery_open.get_untracked() {
                    state.gallery_open.set(false);
                } else if state.search_open.get_untracked()
                    || state.filter_open.get_untracked()
                    || state.saved_open.get_untracked()
                    || state.android_modal_open.get_untracked()
                    || state.offline_modal_open.get_untracked()
                {
                    state.search_open.set(false);
                    state.filter_open.set(false);
                    state.saved_open.set(false);
                    state.android_modal_open.set(false);
                    state.offline_modal_open.set(false);
                } else if state.pending_assign_id.get_untracked().is_some() {
                    state.pending_assign_id.set(None);
                    state.pending_assign_shiny.set(false);
                } else if state.blueprint_open.get_untracked() {
                    state.blueprint_open.set(false);
                }
                return;
            }
            if state.lightbox.get_untracked().is_some() {
                if key == "ArrowRight" {
                    ev.prevent_default();
                    state.step_lightbox(1);
                    return;
                }
                if key == "ArrowLeft" {
                    ev.prevent_default();
                    state.step_lightbox(-1);
                    return;
                }
            }
            if !is_typing && key == "/" && !state.search_open.get_untracked() {
                ev.prevent_default();
                state.search_open.set(true);
                return;
            }
            if !is_typing
                && key == " "
                && !state.search_open.get_untracked()
                && !state.filter_open.get_untracked()
                && !state.saved_open.get_untracked()
                && !state.gallery_open.get_untracked()
                && !state.android_modal_open.get_untracked()
                && !state.offline_modal_open.get_untracked()
                && state.lightbox.get_untracked().is_none()
            {
                ev.prevent_default();
                state.trigger_roll(state.target_slot.get_untracked());
            }
        });
        let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();

        let pwa_cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
            state.pwa_installable.set(true);
        });
        let _ = win.add_event_listener_with_callback("rdx-pwa-installable", pwa_cb.as_ref().unchecked_ref());
        pwa_cb.forget();
    });

    // Dynamic franchise accent color on :root
    Effect::new(move |_| {
        let accent = state
            .current_creature()
            .map(|c| c.franchise.accent_color().to_string())
            .unwrap_or_else(|| "#38bdf8".to_string());
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(root) = doc.document_element() {
                if let Ok(html_el) = root.dyn_into::<web_sys::HtmlElement>() {
                    let _ = html_el.style().set_property("--accent", &accent);
                }
            }
        }
    });

    view! {
        <div class="app-shell">
            <StudioHeader />

            <Show when=move || state.loading_progress.get() < 100 && state.load_error.get().is_none()>
                <div class="status-banner">
                    <div style="flex:1; display:flex; flex-direction:column; gap:6px;">
                        <span>{move || format!(
                            "{} ({}%)...",
                            t(state.lang.get(), "Cargando catálogos", "Loading catalogs"),
                            state.loading_progress.get()
                        )}</span>
                        <div class="progress-track">
                            <div class="progress-fill" style=move || format!("width:{}%", state.loading_progress.get())></div>
                        </div>
                    </div>
                </div>
            </Show>

            <Show when=move || state.load_error.get().is_some()>
                <div class="status-banner error">
                    <span>{move || state.load_error.get().unwrap_or_default()}</span>
                    <button class="mini-btn" on:click=move |_| state.load_error.set(None)>
                        {move || t(state.lang.get(), "Cerrar", "Close")}
                    </button>
                </div>
            </Show>

            <main
                class="studio-grid collapsed"
                class:drawer-open=move || state.blueprint_open.get()
            >
                <section class="stage-column">
                    <RollerStage />
                    <CreatureInspector />
                </section>
            </main>

            // Desktop docked right-edge toggle handle (when drawer closed)
            <Show when=move || !state.blueprint_open.get()>
                <button
                    class="assemblies-edge-tab desktop-only-flex"
                    aria-label=move || t(state.lang.get(), "Abrir Ensambles", "Open Assemblies")
                    on:click=move |_| state.blueprint_open.set(true)
                >
                    <span class="edge-chevron">"‹"</span>
                    <span class="edge-icon"><IconAssemblies /></span>
                    <span class="edge-label">
                        {move || t(state.lang.get(), "Ensambles", "Assemblies")}
                    </span>
                    <Show when=has_filled>
                        <span class="edge-count">{filled_count}</span>
                    </Show>
                </button>
            </Show>

            // Non-blocking slide-out right drawer with collapse handle on its LEFT edge
            <aside
                class="assemblies-drawer"
                class:open=move || state.blueprint_open.get()
                aria-hidden=move || (!state.blueprint_open.get()).to_string()
            >
                <button
                    class="assemblies-edge-tab drawer-collapse-tab desktop-only-flex"
                    aria-label=move || t(state.lang.get(), "Ocultar Ensambles", "Hide Assemblies")
                    title=move || t(state.lang.get(), "Ocultar Ensambles", "Hide Assemblies")
                    on:click=move |_| state.blueprint_open.set(false)
                >
                    <span class="edge-chevron">"›"</span>
                </button>
                <BlueprintPanel />
            </aside>

            // Native-style bottom navigation bar for Mobile & Android APK
            <nav class="mobile-bottom-nav" aria-label="Navegación móvil">
                <button
                    class="mobile-nav-btn"
                    class:active=move || !state.blueprint_open.get() && !state.search_open.get() && !state.filter_open.get()
                    on:click=move |_| {
                        state.blueprint_open.set(false);
                        state.search_open.set(false);
                        state.filter_open.set(false);
                    }
                >
                    <IconFreeMode />
                    <span>"Dex"</span>
                </button>
                <button
                    class="mobile-nav-btn"
                    class:active=move || state.blueprint_open.get()
                    on:click=move |_| state.blueprint_open.update(|v| *v = !*v)
                >
                    <span class="mobile-nav-icon-wrap">
                        <IconAssemblies />
                        <Show when=has_filled>
                            <span class="mobile-nav-badge">{filled_count}</span>
                        </Show>
                    </span>
                    <span>{move || t(state.lang.get(), "Ensambles", "Assemblies")}</span>
                </button>
                <button
                    class="mobile-nav-btn"
                    class:active=move || state.search_open.get()
                    on:click=move |_| state.search_open.set(true)
                >
                    <IconSearch />
                    <span>{move || t(state.lang.get(), "Buscar", "Search")}</span>
                </button>
                <button
                    class="mobile-nav-btn"
                    class:active=move || state.filter_open.get()
                    on:click=move |_| state.filter_open.set(true)
                >
                    <span class="mobile-nav-icon-wrap">
                        <IconFilter />
                        <Show when=has_filters>
                            <span class="mobile-nav-badge">{filter_count}</span>
                        </Show>
                    </span>
                    <span>{move || t(state.lang.get(), "Filtros", "Filters")}</span>
                </button>
            </nav>

            <SearchModal />
            <FilterModal />
            <SavedModal />
            <GalleryModal />
            <AndroidModal />
            <OfflineModal />
            <LightboxModal />

            <Show when=move || state.toast.get().is_some()>
                <div class="toast">{move || state.toast.get().unwrap_or_default()}</div>
            </Show>
        </div>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}

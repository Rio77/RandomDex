use crate::components::icons::FranchiseIcon;
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::Franchise;

#[component]
pub fn StudioHeader() -> impl IntoView {
    let state = expect_context::<AppState>();

    let filled_count = move || {
        state
            .blueprint
            .get()
            .slots
            .iter()
            .filter(|s| s.creature_id.is_some())
            .count()
    };

    let filter_count = move || state.filter.get().active_filter_count();
    let has_filters = move || filter_count() > 0;

    view! {
        <header class="studio-header">
            <div class="brand">
                <img src="Img/Logo.png" alt="RandomDex Logo" class="brand-logo" />
                <div class="brand-title">
                    <span>"RandomDex"</span>
                    <span class="version-pill">"V2 · RUST"</span>
                </div>
            </div>

            <nav class="franchise-bar" aria-label="Universos activos">
                {Franchise::ALL
                    .into_iter()
                    .map(|f| {
                        let color = f.accent_color();
                        let label = f.display_name();
                        let is_active = move || state.filter.get().enabled_franchises.contains(&f);
                        let count_label = move || {
                            state
                                .manifest
                                .get()
                                .and_then(|m| m.franchises.get(&f).map(|info| info.count.to_string()))
                                .unwrap_or_else(|| "…".to_string())
                        };
                        view! {
                            <button
                                class="franchise-pill"
                                class:active=is_active
                                style=format!("--pill-color:{color}")
                                title="Clic: activar/desactivar · Doble clic: solo este universo"
                                on:click=move |_| {
                                    state.filter.update(|flt| {
                                        if flt.enabled_franchises.contains(&f) {
                                            if flt.enabled_franchises.len() > 1 {
                                                flt.enabled_franchises.remove(&f);
                                            }
                                        } else {
                                            flt.enabled_franchises.insert(f);
                                        }
                                    });
                                }
                                on:dblclick=move |_| {
                                    state.filter.update(|flt| {
                                        flt.enabled_franchises.clear();
                                        flt.enabled_franchises.insert(f);
                                    });
                                }
                            >
                                <FranchiseIcon franchise=f />
                                <span>{label}</span>
                                <span class="pill-count">{count_label}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>

            <div class="header-actions">
                <button
                    class="icon-btn"
                    title="Buscador global"
                    on:click=move |_| state.search_open.set(true)
                >
                    <span>"🔍 Buscar"</span>
                    <span class="kbd">"Ctrl+K"</span>
                </button>
                <button
                    class="icon-btn"
                    class:toggled=has_filters
                    title="Filtros y pesos"
                    on:click=move |_| state.filter_open.set(true)
                >
                    {move || {
                        let n = filter_count();
                        if n > 0 { format!("⚙ Filtros ({n})") } else { "⚙ Filtros".to_string() }
                    }}
                </button>
                <button
                    class="icon-btn"
                    class:toggled=move || state.blueprint_open.get()
                    title="Mostrar u ocultar el panel de Ensambles"
                    on:click=move |_| state.blueprint_open.update(|v| *v = !*v)
                >
                    {move || {
                        let n = filled_count();
                        if n > 0 {
                            format!("🧩 Ensambles ({n})")
                        } else {
                            "🧩 Ensambles".to_string()
                        }
                    }}
                </button>
                <button
                    class="icon-btn"
                    class:toggled=move || state.audio_enabled.get()
                    title="Audio SFX"
                    on:click=move |_| state.audio_enabled.update(|v| *v = !*v)
                >
                    {move || if state.audio_enabled.get() { "🔊" } else { "🔇" }}
                </button>
                <button
                    class="icon-btn"
                    class:toggled=move || state.turbo_mode.get()
                    title="Modo Turbo (sin animación)"
                    on:click=move |_| state.turbo_mode.update(|v| *v = !*v)
                >
                    "⚡"
                </button>
                <button
                    class="icon-btn"
                    title="Configuración Cloudflare R2 (Yu-Gi-Oh!)"
                    on:click=move |_| state.settings_open.set(true)
                >
                    "☁ R2"
                </button>
            </div>
        </header>
    }
}

use crate::components::icons::{
    FlagAr, FlagUs, FranchiseIcon, IconFilter, IconSearch, IconSoundOff, IconSoundOn, IconTurbo,
};
use crate::i18n::{t, Language};
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::Franchise;

#[component]
pub fn StudioHeader() -> impl IntoView {
    let state = expect_context::<AppState>();

    let filter_count = move || state.filter.get().active_filter_count();
    let has_filters = move || filter_count() > 0;

    view! {
        <header class="studio-header">
            <a
                href="./"
                class="brand brand-link"
                title=move || t(state.lang.get(), "Ir a la página principal", "Go to home page")
            >
                <img src="Img/Logo.png" alt="RandomDex Logo" class="brand-logo" />
                <div class="brand-title">
                    <span>"RandomDex"</span>
                    <span class="version-pill">"V2 · RUST"</span>
                </div>
            </a>

            <nav class="franchise-bar" aria-label=move || t(state.lang.get(), "Universos activos", "Active universes")>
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
                                title=move || t(
                                    state.lang.get(),
                                    "Clic: activar/desactivar · Doble clic: solo este universo",
                                    "Click: toggle · Double-click: only this universe",
                                )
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
                    title=move || t(state.lang.get(), "Buscador global", "Global search")
                    on:click=move |_| state.search_open.set(true)
                >
                    <IconSearch />
                    <span>{move || t(state.lang.get(), "Buscar", "Search")}</span>
                    <span class="kbd">"Ctrl+K"</span>
                </button>
                <button
                    class="icon-btn"
                    class:toggled=has_filters
                    title=move || t(state.lang.get(), "Filtros y pesos", "Filters & weights")
                    on:click=move |_| state.filter_open.set(true)
                >
                    <IconFilter />
                    <span>
                        {move || {
                            let n = filter_count();
                            let base = t(state.lang.get(), "Filtros", "Filters");
                            if n > 0 { format!("{base} ({n})") } else { base.to_string() }
                        }}
                    </span>
                </button>
                <button
                    class="icon-btn lang-toggle-btn"
                    aria-label=move || t(state.lang.get(), "Idioma: Español. Cambiar a Inglés", "Language: English. Switch to Spanish")
                    title=move || t(state.lang.get(), "Switch to English (US)", "Cambiar a Español (AR)")
                    on:click=move |_| state.lang.update(|l| *l = l.toggle())
                >
                    <Show
                        when=move || state.lang.get() == Language::Es
                        fallback=move || view! { <FlagUs /> }
                    >
                        <FlagAr />
                    </Show>
                </button>
                <button
                    class="icon-btn"
                    class:toggled=move || state.audio_enabled.get()
                    title="Audio SFX"
                    on:click=move |_| state.audio_enabled.update(|v| *v = !*v)
                >
                    <Show
                        when=move || state.audio_enabled.get()
                        fallback=move || view! { <IconSoundOff /> }
                    >
                        <IconSoundOn />
                    </Show>
                </button>
                <button
                    class="icon-btn"
                    class:toggled=move || state.turbo_mode.get()
                    title=move || t(state.lang.get(), "Modo Turbo (sin animación)", "Turbo Mode (no animation)")
                    on:click=move |_| state.turbo_mode.update(|v| *v = !*v)
                >
                    <IconTurbo />
                </button>
            </div>
        </header>
    }
}

use crate::components::icons::{
    FlagAr, FlagUs, FranchiseIcon, IconAndroidHead, IconFilter, IconMenu, IconOfflineCache,
    IconSearch, IconSoundOff, IconSoundOn, IconTurbo,
};
use crate::i18n::{t, Language};
use crate::state::AppState;
use leptos::prelude::*;
use randomdex_core::Franchise;

#[component]
pub fn StudioHeader() -> impl IntoView {
    let state = expect_context::<AppState>();
    let mobile_menu_open = RwSignal::new(false);

    let filter_count = move || state.filter.get().active_filter_count();
    let has_filters = move || filter_count() > 0;

    view! {
        <header class="studio-header">
            <div class="brand-group">
                <Show
                    when=move || !state.is_android_app
                    fallback=move || view! {
                        <div class="brand">
                            <img src="Img/Logo.png" alt="RandomDex Logo" class="brand-logo" />
                            <div class="brand-title">
                                <span>"RandomDex"</span>
                                <span class="version-pill desktop-only">"V2 · RUST"</span>
                            </div>
                        </div>
                    }
                >
                    <a
                        href="./"
                        class="brand brand-link"
                        title=move || t(state.lang.get(), "Ir a la página principal", "Go to home page")
                    >
                        <img src="Img/Logo.png" alt="RandomDex Logo" class="brand-logo" />
                        <div class="brand-title">
                            <span>"RandomDex"</span>
                            <span class="version-pill desktop-only">"V2 · RUST"</span>
                        </div>
                    </a>
                    <button
                        class="icon-btn header-app-btn"
                        title=move || t(state.lang.get(), "Descargar app Android (.apk)", "Download Android app (.apk)")
                        on:click=move |_| state.android_modal_open.set(true)
                    >
                        <IconAndroidHead />
                        <span>"App"</span>
                    </button>
                </Show>
            </div>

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
                    class="icon-btn desktop-only-inline"
                    title=move || t(state.lang.get(), "Buscador global", "Global search")
                    on:click=move |_| state.search_open.set(true)
                >
                    <IconSearch />
                    <span>{move || t(state.lang.get(), "Buscar", "Search")}</span>
                    <span class="kbd">"Ctrl+K"</span>
                </button>
                <button
                    class="icon-btn desktop-only-inline"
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
                    class="icon-btn desktop-only-inline"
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
                    class="icon-btn desktop-only-inline"
                    class:toggled=move || state.turbo_mode.get()
                    title=move || t(state.lang.get(), "Modo Turbo (sin animación)", "Turbo Mode (no animation)")
                    on:click=move |_| state.turbo_mode.update(|v| *v = !*v)
                >
                    <IconTurbo />
                </button>
                <button
                    class="icon-btn desktop-only-inline"
                    class:toggled=move || state.offline_img_cache.get()
                    title=move || t(state.lang.get(), "Modo Offline / Caché de imágenes", "Offline Mode / Image cache")
                    on:click=move |_| {
                        state.offline_modal_open.set(true);
                        state.refresh_cache_stats();
                    }
                >
                    <IconOfflineCache />
                </button>

                // Compact mobile menu button (Audio, Turbo, Saved Projects)
                <button
                    class="icon-btn mobile-only-inline"
                    class:toggled=move || mobile_menu_open.get()
                    aria-label=move || t(state.lang.get(), "Menú", "Menu")
                    on:click=move |_| mobile_menu_open.update(|v| *v = !*v)
                >
                    <IconMenu />
                </button>
            </div>

            <Show when=move || mobile_menu_open.get()>
                <div class="mobile-menu-popover">
                    <button
                        class="mobile-menu-item"
                        class:active=move || state.audio_enabled.get()
                        on:click=move |_| state.audio_enabled.update(|v| *v = !*v)
                    >
                        <Show
                            when=move || state.audio_enabled.get()
                            fallback=move || view! { <IconSoundOff /> }
                        >
                            <IconSoundOn />
                        </Show>
                        <span>
                            {move || {
                                let lang = state.lang.get();
                                if state.audio_enabled.get() {
                                    t(lang, "Sonido: Activado", "Sound: On")
                                } else {
                                    t(lang, "Sonido: Silenciado", "Sound: Off")
                                }
                            }}
                        </span>
                    </button>
                    <button
                        class="mobile-menu-item"
                        class:active=move || state.turbo_mode.get()
                        on:click=move |_| state.turbo_mode.update(|v| *v = !*v)
                    >
                        <IconTurbo />
                        <span>
                            {move || {
                                let lang = state.lang.get();
                                if state.turbo_mode.get() {
                                    t(lang, "Modo Turbo: Activado", "Turbo Mode: On")
                                } else {
                                    t(lang, "Modo Turbo: Apagado", "Turbo Mode: Off")
                                }
                            }}
                        </span>
                    </button>
                    <button
                        class="mobile-menu-item"
                        class:active=move || state.offline_img_cache.get()
                        on:click=move |_| {
                            mobile_menu_open.set(false);
                            state.offline_modal_open.set(true);
                            state.refresh_cache_stats();
                        }
                    >
                        <IconOfflineCache />
                        <span>
                            {move || t(state.lang.get(), "Offline / Caché y Updates", "Offline / Cache & Updates")}
                        </span>
                    </button>
                    <button
                        class="mobile-menu-item"
                        on:click=move |_| {
                            mobile_menu_open.set(false);
                            state.saved_open.set(true);
                        }
                    >
                        <span>
                            {move || format!(
                                "{} ({})",
                                t(state.lang.get(), "Proyectos guardados", "Saved projects"),
                                state.saved_blueprints.get().len()
                            )}
                        </span>
                    </button>
                </div>
            </Show>
        </header>
    }
}

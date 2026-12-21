use leptos::prelude::*;
use randomdex_core::Franchise;

/// Small transparent representative icon for each of the 5 franchises.
#[component]
pub fn FranchiseIcon(franchise: Franchise) -> impl IntoView {
    match franchise {
        Franchise::Pokemon => view! {
            <svg class="franchise-icon" viewBox="0 0 24 24" aria-hidden="true">
                <circle cx="12" cy="12" r="10" fill="#ffffff" stroke="#1e293b" stroke-width="1.8" />
                <path d="M2 12a10 10 0 0 1 20 0Z" fill="#ef4444" stroke="#1e293b" stroke-width="1.5" />
                <line x1="2" y1="12" x2="22" y2="12" stroke="#1e293b" stroke-width="2.2" />
                <circle cx="12" cy="12" r="3.4" fill="#ffffff" stroke="#1e293b" stroke-width="1.9" />
                <circle cx="12" cy="12" r="1.4" fill="#e2e8f0" />
            </svg>
        }
        .into_any(),
        Franchise::Digimon => view! {
            <svg class="franchise-icon digivice-icon" viewBox="0 0 36 32" aria-hidden="true">
                // Angled top-left stub antenna
                <path d="M9.6 7.4 7.8 4.4a1.3 1.3 0 0 1 2.2-1.4l2 3.1Z" fill="#f8fafc" stroke="#0284c7" stroke-width="0.9" stroke-linejoin="round" />
                // Outer Digivice silhouette with top/bottom notches & rounded sides
                <path
                    d="M11.6 6.2 h2.6 v1.4 h2.2 v-1.4 h3.2 v1.4 h2.2 v-1.4 h2.6 c1.8 0 3.2 1.2 4.2 2.4 c2.4 0.5 3.6 2.1 3.6 4.4 v6 c0 2.3-1.2 3.9-3.6 4.4 c-1 1.2-2.4 2.4-4.2 2.4 h-2.6 v-1.4 h-2.2 v1.4 h-3.2 v-1.4 h-2.2 v1.4 h-2.6 c-1.8 0-3.2-1.2-4.2-2.4 c-2.4-0.5-3.6-2.1-3.6-4.4 v-6 c0-2.3 1.2-3.9 3.6-4.4 c1-1.2 2.4-2.4 4.2-2.4 Z"
                    fill="#ffffff"
                    stroke="#0284c7"
                    stroke-width="1.2"
                    stroke-linejoin="round"
                />
                // Circular inner bezel ring
                <circle cx="18" cy="16" r="8.2" fill="none" stroke="#0284c7" stroke-width="1.2" />
                // Left side notch bar & single round button
                <line x1="3.8" y1="16" x2="6.9" y2="16" stroke="#0284c7" stroke-width="1.2" />
                <circle cx="8.8" cy="16" r="2.2" fill="#ffffff" stroke="#0284c7" stroke-width="1.2" />
                <circle cx="8.8" cy="16" r="1.2" fill="#bae6fd" />
                // Right side notch bars & two stacked oval buttons
                <line x1="28.3" y1="13" x2="32.1" y2="13" stroke="#0284c7" stroke-width="1.15" />
                <line x1="28.3" y1="19" x2="32.1" y2="19" stroke="#0284c7" stroke-width="1.15" />
                <ellipse cx="26.6" cy="13" rx="2.1" ry="1.5" fill="#ffffff" stroke="#0284c7" stroke-width="1.15" />
                <ellipse cx="26.6" cy="19" rx="2.1" ry="1.5" fill="#ffffff" stroke="#0284c7" stroke-width="1.15" />
                // Clean empty rounded-square center screen (no emblem inside)
                <rect x="13.5" y="11.5" width="9" height="9" rx="2.2" fill="#bae6fd" stroke="#0284c7" stroke-width="1.05" />
                <rect x="14.6" y="12.6" width="6.8" height="6.8" rx="1.4" fill="#e0f2fe" opacity="0.85" />
            </svg>
        }
        .into_any(),
        Franchise::YuGiOh => view! {
            <svg class="franchise-icon" viewBox="0 0 24 24" aria-hidden="true">
                <circle cx="12" cy="4.2" r="2.2" fill="none" stroke="#facc15" stroke-width="1.8" />
                <polygon points="3,7 21,7 12,22" fill="#facc15" stroke="#a16207" stroke-width="1.3" stroke-linejoin="round" />
                <polygon points="6.5,8.2 17.5,8.2 12,18.2" fill="#eab308" opacity="0.65" />
                <path d="M8.5 11.4Q12 9 15.5 11.4Q12 13.8 8.5 11.4Z" fill="#78350f" />
                <circle cx="12" cy="11.4" r="1.15" fill="#fef08a" />
                <line x1="12" y1="13.8" x2="12" y2="16.2" stroke="#78350f" stroke-width="1.2" stroke-linecap="round" />
            </svg>
        }
        .into_any(),
        Franchise::Medabots => view! {
            <img
                src="Img/logo_medabots.png"
                class="franchise-icon franchise-icon-img"
                alt=""
                aria-hidden="true"
            />
        }
        .into_any(),
        Franchise::MonsterHunter => view! {
            <svg class="franchise-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path d="M12 2.2 20 6v6.2c0 4.6-3.3 8.1-8 9.6-4.7-1.5-8-5-8-9.6V6l8-3.8Z" fill="#10b981" stroke="#ecfdf5" stroke-width="1.2" />
                <path d="M12 5.4 16.8 8v4c0 2.9-2 5.2-4.8 6.3-2.8-1.1-4.8-3.4-4.8-6.3V8L12 5.4Z" fill="#064e3b" />
                <path d="M8.8 11.2 12 8l3.2 3.2-1.4 1.4-1.8-1.8-1.8 1.8-1.4-1.4Zm0 3.2L12 11.8l3.2 2.6L12 16.8l-3.2-2.4Z" fill="#fbbf24" />
            </svg>
        }
        .into_any(),
    }
}

/// Crisp inline SVG flag for Argentina (Spanish).
#[component]
pub fn FlagAr() -> impl IntoView {
    view! {
        <svg class="lang-flag" viewBox="0 0 24 16" aria-hidden="true">
            <rect width="24" height="16" rx="2" fill="#74acdf" />
            <rect y="5.33" width="24" height="5.34" fill="#ffffff" />
            <circle cx="12" cy="8" r="1.9" fill="#f6b40e" stroke="#854d0e" stroke-width="0.35" />
        </svg>
    }
}

/// Crisp inline SVG flag for the United States (English).
#[component]
pub fn FlagUs() -> impl IntoView {
    view! {
        <svg class="lang-flag" viewBox="0 0 24 16" aria-hidden="true">
            <rect width="24" height="16" rx="2" fill="#ffffff" />
            <rect y="0" width="24" height="1.23" fill="#b22234" />
            <rect y="2.46" width="24" height="1.23" fill="#b22234" />
            <rect y="4.92" width="24" height="1.23" fill="#b22234" />
            <rect y="7.38" width="24" height="1.23" fill="#b22234" />
            <rect y="9.84" width="24" height="1.23" fill="#b22234" />
            <rect y="12.3" width="24" height="1.23" fill="#b22234" />
            <rect y="14.77" width="24" height="1.23" fill="#b22234" />
            <rect width="10.2" height="8.62" rx="1" fill="#3c3b6e" />
            <circle cx="2" cy="1.8" r="0.5" fill="#fff" />
            <circle cx="4.1" cy="1.8" r="0.5" fill="#fff" />
            <circle cx="6.2" cy="1.8" r="0.5" fill="#fff" />
            <circle cx="8.3" cy="1.8" r="0.5" fill="#fff" />
            <circle cx="3.05" cy="3.4" r="0.5" fill="#fff" />
            <circle cx="5.15" cy="3.4" r="0.5" fill="#fff" />
            <circle cx="7.25" cy="3.4" r="0.5" fill="#fff" />
            <circle cx="2" cy="5.0" r="0.5" fill="#fff" />
            <circle cx="4.1" cy="5.0" r="0.5" fill="#fff" />
            <circle cx="6.2" cy="5.0" r="0.5" fill="#fff" />
            <circle cx="8.3" cy="5.0" r="0.5" fill="#fff" />
            <circle cx="3.05" cy="6.6" r="0.5" fill="#fff" />
            <circle cx="5.15" cy="6.6" r="0.5" fill="#fff" />
            <circle cx="7.25" cy="6.6" r="0.5" fill="#fff" />
        </svg>
    }
}

/// Monochrome grayscale Android head (Bugdroid) icon.
#[component]
pub fn IconAndroidHead() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M16.95 7.45l1.62-2.8a.55.55 0 0 0-.95-.55l-1.66 2.87a10.4 10.4 0 0 0-7.92 0L6.38 4.1a.55.55 0 0 0-.95.55l1.62 2.8A8.6 8.6 0 0 0 3.2 14.8v1.2h17.6v-1.2a8.6 8.6 0 0 0-3.85-7.35ZM8.6 12.6a1.1 1.1 0 1 1 0-2.2 1.1 1.1 0 0 1 0 2.2Zm6.8 0a1.1 1.1 0 1 1 0-2.2 1.1 1.1 0 0 1 0 2.2Z" />
        </svg>
    }
}

#[component]
pub fn IconSearch() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="11" cy="11" r="7.5" />
            <line x1="20.5" y1="20.5" x2="16.4" y2="16.4" />
        </svg>
    }
}

#[component]
pub fn IconFilter() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="4" y1="6" x2="20" y2="6" />
            <line x1="7" y1="12" x2="17" y2="12" />
            <line x1="10" y1="18" x2="14" y2="18" />
        </svg>
    }
}

#[component]
pub fn IconSoundOn() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="currentColor" stroke="none" />
            <path d="M15.5 8.5a5 5 0 0 1 0 7" />
            <path d="M18.8 5.5a9.2 9.2 0 0 1 0 13" />
        </svg>
    }
}

#[component]
pub fn IconSoundOff() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="currentColor" stroke="none" opacity="0.65" />
            <line x1="22" y1="9" x2="16" y2="15" />
            <line x1="16" y1="9" x2="22" y2="15" />
        </svg>
    }
}

#[component]
pub fn IconTurbo() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <polygon points="13 2 4 14 11 14 10 22 20 10 13 10 13 2" />
        </svg>
    }
}

#[component]
pub fn IconDice() -> impl IntoView {
    view! {
        <svg class="ui-icon dice-icon" viewBox="0 0 64 64" aria-hidden="true">
            // Back-left isometric die (top: 5, left: 2, right: hidden/partial)
            <g stroke="currentColor" stroke-width="2.8" stroke-linejoin="round" stroke-linecap="round">
                <path d="M25.5 8 L39.5 16 L25.5 24 L11.5 16 Z" fill="#f8fafc" />
                <path d="M11.5 16 L25.5 24 L25.5 40 L11.5 32 Z" fill="#e2e8f0" />
                <path d="M39.5 16 L25.5 24 L25.5 40 L39.5 32 Z" fill="#cbd5e1" />
            </g>
            // Pips on back die: top 5
            <g fill="#0f172a">
                <ellipse cx="25.5" cy="16" rx="2.1" ry="1.4" />
                <ellipse cx="25.5" cy="11.8" rx="1.9" ry="1.25" />
                <ellipse cx="25.5" cy="20.2" rx="1.9" ry="1.25" />
                <ellipse cx="18.2" cy="16" rx="1.9" ry="1.25" />
                <ellipse cx="32.8" cy="16" rx="1.9" ry="1.25" />
                // Left face: 2
                <ellipse cx="15.4" cy="22.4" rx="1.6" ry="2.2" transform="rotate(-24 15.4 22.4)" />
                <ellipse cx="21.6" cy="33.4" rx="1.6" ry="2.2" transform="rotate(-24 21.6 33.4)" />
            </g>

            // Front-right overlapping tilted 3D die (top: 1, left: 4, bottom: 6)
            <g stroke="currentColor" stroke-width="2.8" stroke-linejoin="round" stroke-linecap="round">
                <path d="M36 26.5 L53 33 L42 46 L25 39.5 Z" fill="#ffffff" />
                <path d="M25 39.5 L42 46 L35 58 L20 50.5 Z" fill="#e2e8f0" />
                <path d="M53 33 L42 46 L35 58 L48 45.5 Z" fill="#cbd5e1" />
            </g>
            // Pips on front die: top 1
            <g fill="#0f172a">
                <ellipse cx="39.2" cy="36.2" rx="2.3" ry="1.7" transform="rotate(-25 39.2 36.2)" />
                // Left face: 4
                <circle cx="28.2" cy="43.5" r="1.65" />
                <circle cx="36.4" cy="46.6" r="1.65" />
                <circle cx="24.8" cy="49.5" r="1.65" />
                <circle cx="33.0" cy="52.6" r="1.65" />
                // Right face: 6 (3x2 grid)
                <circle cx="43.2" cy="47.2" r="1.35" />
                <circle cx="40.6" cy="50.7" r="1.35" />
                <circle cx="38.0" cy="54.2" r="1.35" />
                <circle cx="47.5" cy="42.4" r="1.35" />
                <circle cx="44.9" cy="45.9" r="1.35" />
                <circle cx="42.3" cy="49.4" r="1.35" />
            </g>
        </svg>
    }
}

#[component]
pub fn IconFreeMode() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="16 3 21 3 21 8" />
            <line x1="4" y1="20" x2="21" y2="3" />
            <polyline points="21 16 21 21 16 21" />
            <line x1="15" y1="15" x2="21" y2="21" />
            <line x1="4" y1="4" x2="9" y2="9" />
        </svg>
    }
}

#[component]
pub fn IconTargetMode() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="8" />
            <circle cx="12" cy="12" r="3" />
            <line x1="12" y1="2" x2="12" y2="5" />
            <line x1="12" y1="19" x2="12" y2="22" />
            <line x1="2" y1="12" x2="5" y2="12" />
            <line x1="19" y1="12" x2="22" y2="12" />
        </svg>
    }
}

#[component]
pub fn IconAssemblies() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="3" width="7" height="7" rx="1.5" />
            <rect x="14" y="3" width="7" height="7" rx="1.5" />
            <rect x="3" y="14" width="7" height="7" rx="1.5" />
            <rect x="14" y="14" width="7" height="7" rx="1.5" />
        </svg>
    }
}

#[component]
pub fn IconComplete() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M9 11l3 3L22 4" />
            <path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11" />
        </svg>
    }
}

#[component]
pub fn IconMenu() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
            <line x1="4" y1="6.5" x2="20" y2="6.5" />
            <line x1="4" y1="12" x2="20" y2="12" />
            <line x1="4" y1="17.5" x2="20" y2="17.5" />
        </svg>
    }
}

#[component]
pub fn IconOfflineCache() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 3v12" />
            <polyline points="7 10 12 15 17 10" />
            <path d="M5 19h14a2 2 0 0 0 2-2v-1" />
            <path d="M3 16v1a2 2 0 0 0 2 2" />
        </svg>
    }
}

#[component]
pub fn IconDesktop() -> impl IntoView {
    view! {
        <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="2" y="3" width="20" height="14" rx="2" />
            <line x1="8" y1="21" x2="16" y2="21" />
            <line x1="12" y1="17" x2="12" y2="21" />
        </svg>
    }
}

#[component]
pub fn EvoConditionIcon(kind: String) -> impl IntoView {
    match kind.as_str() {
        "level" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <polyline points="8.5 13 12 9 15.5 13" />
                <line x1="12" y1="9" x2="12" y2="16.5" />
            </svg>
        }.into_any(),
        "trade" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="17 2 21 6 17 10" />
                <path d="M3 6h18" />
                <polyline points="7 22 3 18 7 14" />
                <path d="M21 18H3" />
            </svg>
        }.into_any(),
        "happiness" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M12 20.5s-7.5-4.7-9.6-9.1C.8 8 2.9 4.5 6.5 4.5c2 0 3.6 1 4.6 2.5h1.8c1-1.5 2.6-2.5 4.6-2.5 3.6 0 5.7 3.5 4.1 6.9-2.1 4.4-9.6 9.1-9.6 9.1z" />
            </svg>
        }.into_any(),
        "day" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" aria-hidden="true">
                <circle cx="12" cy="12" r="4" />
                <line x1="12" y1="2.5" x2="12" y2="5" />
                <line x1="12" y1="19" x2="12" y2="21.5" />
                <line x1="2.5" y1="12" x2="5" y2="12" />
                <line x1="19" y1="12" x2="21.5" y2="12" />
                <line x1="5.3" y1="5.3" x2="7.1" y2="7.1" />
                <line x1="16.9" y1="16.9" x2="18.7" y2="18.7" />
                <line x1="5.3" y1="18.7" x2="7.1" y2="16.9" />
                <line x1="16.9" y1="7.1" x2="18.7" y2="5.3" />
            </svg>
        }.into_any(),
        "night" | "dusk" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5a8.5 8.5 0 1 0 11 11z" />
            </svg>
        }.into_any(),
        "move" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <polygon points="13 2 4 14 11 14 10 22 20 10 13 10 13 2" />
            </svg>
        }.into_any(),
        "rain" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M12 2.5C8 8 5.5 11.4 5.5 14.8a6.5 6.5 0 0 0 13 0c0-3.4-2.5-6.8-6.5-12.3z" />
            </svg>
        }.into_any(),
        "mega" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" aria-hidden="true">
                <path d="M6 3c0 6 12 6 12 12 0 3-2 6-6 6s-6-3-6-6c0-6 12-6 12-12" />
                <line x1="7" y1="7" x2="17" y2="7" />
                <line x1="7" y1="17" x2="17" y2="17" />
            </svg>
        }.into_any(),
        "gmax" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M3 18h18l-2-9-4.5 3.5L12 6l-2.5 6.5L5 9l-2 9z" />
            </svg>
        }.into_any(),
        "region" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <path d="M3 12h18" />
                <path d="M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18z" />
            </svg>
        }.into_any(),
        "base" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <circle cx="12" cy="12" r="5" />
            </svg>
        }.into_any(),
        "digimental" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 2.5C8 2.5 5 8 5 13.5a7 7 0 0 0 14 0C19 8 16 2.5 12 2.5z" />
                <path d="M7.5 12l4.5 2.5L16.5 12" />
            </svg>
        }.into_any(),
        "jogress" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" aria-hidden="true">
                <circle cx="9" cy="12" r="5.5" />
                <circle cx="15" cy="12" r="5.5" />
            </svg>
        }.into_any(),
        "x_antibody" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" aria-hidden="true">
                <line x1="5" y1="5" x2="19" y2="19" />
                <line x1="19" y1="5" x2="5" y2="19" />
                <circle cx="12" cy="12" r="2.2" fill="currentColor" />
            </svg>
        }.into_any(),
        "spirit" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M12 2c2 4 6 6.2 6 11a6 6 0 1 1-12 0c0-2.7 1.6-4.9 3-6.4-.1 1.6.6 2.9 1.6 3.5C10.5 7.4 11.4 4.8 12 2z" />
            </svg>
        }.into_any(),
        "warp" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="5 6 11 12 5 18" />
                <polyline points="13 6 19 12 13 18" />
            </svg>
        }.into_any(),
        "digixros" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M12 2l2.2 6.8L21 11l-6.8 2.2L12 20l-2.2-6.8L3 11l6.8-2.2L12 2z" />
            </svg>
        }.into_any(),
        "mode" => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="6 15 12 9 18 15" />
                <polyline points="6 9 12 3 18 9" />
            </svg>
        }.into_any(),
        _ => view! {
            <svg class="evo-req-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M12 2l2.6 7.4L22 12l-7.4 2.6L12 22l-2.6-7.4L2 12l7.4-2.6L12 2z" />
            </svg>
        }.into_any(),
    }
}

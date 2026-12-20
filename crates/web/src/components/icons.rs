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

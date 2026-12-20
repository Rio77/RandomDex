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
            <svg class="franchise-icon" viewBox="0 0 24 24" aria-hidden="true">
                <rect x="14.5" y="1" width="3.4" height="4.2" rx="1.2" fill="#e2e8f0" stroke="#0f172a" stroke-width="1" />
                <rect x="2" y="9.2" width="2.4" height="6.8" rx="1.2" fill="#0284c7" stroke="#e0f2fe" stroke-width="0.9" />
                <rect x="19.6" y="9.2" width="2.4" height="6.8" rx="1.2" fill="#0284c7" stroke="#e0f2fe" stroke-width="0.9" />
                <rect x="3.8" y="4.2" width="16.4" height="17.2" rx="6.2" fill="#0ea5e9" stroke="#f0f9ff" stroke-width="1.2" />
                <rect x="6.3" y="6.8" width="11.4" height="8.2" rx="1.6" fill="#0f172a" stroke="#7dd3fc" stroke-width="1.1" />
                <rect x="7.6" y="8" width="8.8" height="5.8" rx="0.8" fill="#bae6fd" />
                <path d="M9.8 11h1.6m1.4-1.6v3.2m-1.6-1.6h3.2" stroke="#0369a1" stroke-width="1" stroke-linecap="round" opacity="0.65" />
                <circle cx="8.4" cy="18.1" r="1.4" fill="#f8fafc" stroke="#0369a1" stroke-width="0.8" />
                <circle cx="12.2" cy="18.1" r="1.4" fill="#f8fafc" stroke="#0369a1" stroke-width="0.8" />
                <circle cx="15.8" cy="18.1" r="1.4" fill="#facc15" stroke="#854d0e" stroke-width="0.8" />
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

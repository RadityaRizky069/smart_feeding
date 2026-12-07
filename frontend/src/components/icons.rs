use leptos::prelude::*;

#[component]
pub fn BrandLogo() -> impl IntoView {
    view! {
        <svg width="26" height="26" viewBox="0 0 64 64" fill="none">
            <defs>
                <linearGradient id="brandFishGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                    <stop offset="0%" stop-color="#FFFFFF"/>
                    <stop offset="100%" stop-color="rgba(255,255,255,0.68)"/>
                </linearGradient>
            </defs>
            <path d="M12 33 C20 18, 39 18, 48 31 C40 43, 21 43, 12 33 Z" fill="url(#brandFishGrad)"/>
            <path d="M46 31 L58 22 L55 31 L58 40 Z" fill="rgba(255,255,255,0.85)"/>
            <circle cx="22" cy="29.5" r="2.6" fill="rgba(16,23,27,0.82)"/>
            <path d="M10 49 Q22 44 32 49 T54 49" stroke="rgba(255,255,255,0.78)" stroke-width="3" stroke-linecap="round"/>
        </svg>
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(default = 19)] size: u32) -> impl IntoView {
    let s = size.to_string();
    let content = match name {
        "overview" => view! {
            <g>
                <rect x="3" y="3" width="7.5" height="7.5" rx="2"/>
                <rect x="13.5" y="3" width="7.5" height="7.5" rx="2"/>
                <rect x="3" y="13.5" width="7.5" height="7.5" rx="2"/>
                <rect x="13.5" y="13.5" width="7.5" height="7.5" rx="2"/>
            </g>
        }.into_any(),
        "monitoring" => view! {
            <polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/>
        }.into_any(),
        "feeding" => view! {
            <g>
                <path d="M4 12 C8 6, 15 6, 19 12 C15 18, 8 18, 4 12 Z"/>
                <path d="M19 12 L22 9 L21.5 12 L22 15 Z"/>
                <circle cx="9.5" cy="11" r="1"/>
            </g>
        }.into_any(),
        "water" => view! {
            <path d="M12 2.69l5.66 5.66a8 8 0 1 1-11.31 0z"/>
        }.into_any(),
        "schedules" => view! {
            <g>
                <rect x="3" y="4" width="18" height="18" rx="3"/>
                <line x1="16" y1="2" x2="16" y2="6"/>
                <line x1="8" y1="2" x2="8" y2="6"/>
                <line x1="3" y1="10" x2="21" y2="10"/>
            </g>
        }.into_any(),
        "logs" => view! {
            <g>
                <line x1="8" y1="6" x2="21" y2="6"/>
                <line x1="8" y1="12" x2="21" y2="12"/>
                <line x1="8" y1="18" x2="21" y2="18"/>
                <circle cx="4" cy="6" r="1"/>
                <circle cx="4" cy="12" r="1"/>
                <circle cx="4" cy="18" r="1"/>
            </g>
        }.into_any(),
        "bell" => view! {
            <g>
                <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/>
                <path d="M13.73 21a2 2 0 0 1-3.46 0"/>
            </g>
        }.into_any(),
        "device" => view! {
            <g>
                <rect x="4" y="4" width="16" height="16" rx="2"/>
                <rect x="9" y="9" width="6" height="6"/>
                <line x1="9" y1="1" x2="9" y2="4"/>
                <line x1="15" y1="1" x2="15" y2="4"/>
                <line x1="9" y1="20" x2="9" y2="23"/>
                <line x1="15" y1="20" x2="15" y2="23"/>
            </g>
        }.into_any(),
        "settings" => view! {
            <g>
                <circle cx="12" cy="12" r="3"/>
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.09a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51h.09a1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.09a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>
            </g>
        }.into_any(),
        "temp" => view! {
            <path d="M14 14.76V3.5a2.5 2.5 0 0 0-5 0v11.26a4.5 4.5 0 1 0 5 0z"/>
        }.into_any(),
        "ph" => view! {
            <g>
                <path d="M9 3h6"/>
                <path d="M10 3v6.5L5.2 18.2A2 2 0 0 0 7 21h10a2 2 0 0 0 1.8-2.8L14 9.5V3"/>
            </g>
        }.into_any(),
        "waves" => view! {
            <g>
                <path d="M2 8c2-2 4-2 6 0s4 2 6 0 4-2 6 0"/>
                <path d="M2 14c2-2 4-2 6 0s4 2 6 0 4-2 6 0"/>
                <path d="M2 20c2-2 4-2 6 0s4 2 6 0 4-2 6 0"/>
            </g>
        }.into_any(),
        "oxygen" => view! {
            <g>
                <circle cx="9" cy="11" r="5"/>
                <circle cx="17.5" cy="15.5" r="3"/>
            </g>
        }.into_any(),
        "wifi" => view! {
            <g>
                <path d="M5 12.55a11 11 0 0 1 14.08 0"/>
                <path d="M8.53 16.11a6 6 0 0 1 6.95 0"/>
                <line x1="12" y1="20" x2="12.01" y2="20"/>
            </g>
        }.into_any(),
        "shield" => view! {
            <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
        }.into_any(),
        "menu" => view! {
            <g>
                <line x1="3" y1="6" x2="21" y2="6"/>
                <line x1="3" y1="12" x2="21" y2="12"/>
                <line x1="3" y1="18" x2="21" y2="18"/>
            </g>
        }.into_any(),
        "refresh" => view! {
            <g>
                <polyline points="23 4 23 10 17 10"/>
                <path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/>
            </g>
        }.into_any(),
        "plus" => view! {
            <g>
                <line x1="12" y1="5" x2="12" y2="19"/>
                <line x1="5" y1="12" x2="19" y2="12"/>
            </g>
        }.into_any(),
        "trash" => view! {
            <g>
                <polyline points="3 6 5 6 21 6"/>
                <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/>
                <path d="M10 11v6"/>
                <path d="M14 11v6"/>
            </g>
        }.into_any(),
        "play" => view! {
            <polygon points="6 3 20 12 6 21 6 3"/>
        }.into_any(),
        "stop" => view! {
            <rect x="6" y="6" width="12" height="12" rx="2"/>
        }.into_any(),
        "lock" => view! {
            <g>
                <rect x="3" y="11" width="18" height="11" rx="2"/>
                <path d="M7 11V7a5 5 0 0 1 10 0v4"/>
            </g>
        }.into_any(),
        "edit" => view! {
            <g>
                <path d="M12 20h9"/>
                <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z"/>
            </g>
        }.into_any(),
        "undo" => view! {
            <g>
                <path d="M3 7v6h6"/>
                <path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>
            </g>
        }.into_any(),
        "redo" => view! {
            <g>
                <path d="M21 7v6h-6"/>
                <path d="M3 17a9 9 0 0 1 9-9 9 9 0 0 1 6 2.3L21 13"/>
            </g>
        }.into_any(),
        "rotate-ccw" => view! {
            <g>
                <path d="M3 12a9 9 0 1 0 3-6.7L3 8"/>
                <path d="M3 3v5h5"/>
            </g>
        }.into_any(),
        "rotate-cw" => view! {
            <g>
                <path d="M21 12a9 9 0 1 1-3-6.7L21 8"/>
                <path d="M21 3v5h-5"/>
            </g>
        }.into_any(),
        "minus" => view! {
            <line x1="5" y1="12" x2="19" y2="12"/>
        }.into_any(),
        "layers" => view! {
            <g>
                <polygon points="12 2 2 7 12 12 22 7 12 2"/>
                <polyline points="2 12 12 17 22 12"/>
                <polyline points="2 17 12 22 22 17"/>
            </g>
        }.into_any(),
        "copy" => view! {
            <g>
                <rect x="9" y="9" width="13" height="13" rx="2"/>
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
            </g>
        }.into_any(),
        "flip" => view! {
            <g>
                <line x1="12" y1="3" x2="12" y2="21"/>
                <polyline points="8 7 3 12 8 17"/>
                <polyline points="16 7 21 12 16 17"/>
            </g>
        }.into_any(),
        "check" => view! {
            <polyline points="20 6 9 17 4 12"/>
        }.into_any(),
        "x" => view! {
            <g>
                <line x1="18" y1="6" x2="6" y2="18"/>
                <line x1="6" y1="6" x2="18" y2="18"/>
            </g>
        }.into_any(),
        _ => view! {
            <circle cx="12" cy="12" r="8"/>
        }.into_any(),
    };

    view! {
        <svg
            width=s.clone()
            height=s
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.9"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {content}
        </svg>
    }
}

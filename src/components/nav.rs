use crate::app::{navigate, Route};
use crate::storage::UserProgress;
use leptos::prelude::*;

#[component]
pub fn TopNav(
    route: ReadSignal<Route>,
    progress: RwSignal<UserProgress>,
) -> impl IntoView {
    let review_badge = move || {
        let p = progress.get();
        let due = p.due_concept_tags().len();
        let weak = p.weak_spots.len();
        due.max(weak)
    };

    let streak = move || progress.get().effective_streak();
    let practiced_today = move || progress.get().practiced_today();
    let xp = move || progress.get().xp;

    view! {
        <header class="top-nav">
            <div class="top-nav-inner">
                <a
                    class="brand"
                    href="#/"
                    on:click=move |ev| {
                        ev.prevent_default();
                        navigate("#/");
                    }
                >
                    <span class="brand-logo" aria-hidden="true">
                        <svg viewBox="0 0 64 64" width="32" height="32">
                            <rect width="64" height="64" rx="16" fill="#21262d" />
                            <ellipse cx="32" cy="39" rx="19" ry="13" fill="#f74c00" />
                            <circle cx="25" cy="34" r="4" fill="#ffffff" />
                            <circle cx="39" cy="34" r="4" fill="#ffffff" />
                            <circle cx="26" cy="34" r="2" fill="#0d1117" />
                            <circle cx="40" cy="34" r="2" fill="#0d1117" />
                            <path d="M13 25 C9 15, 19 13, 21 23" stroke="#f74c00" stroke-width="5" stroke-linecap="round" fill="none" />
                            <path d="M51 25 C55 15, 45 13, 43 23" stroke="#f74c00" stroke-width="5" stroke-linecap="round" fill="none" />
                            <path d="M26 43 Q32 47 38 43" stroke="#0d1117" stroke-width="2.5" stroke-linecap="round" fill="none" />
                        </svg>
                    </span>
                    <span class="brand-text">
                        <span class="brand-name">"FerrisLingo"</span>
                        <span class="brand-edition">"Rust 2024"</span>
                    </span>
                </a>

                <nav class="nav-tabs" aria-label="Primary navigation">
                    <a
                        href="#/"
                        class=move || {
                            if matches!(route.get(), Route::Path | Route::Lesson(_)) {
                                "nav-tab active"
                            } else {
                                "nav-tab"
                            }
                        }
                        on:click=move |ev| {
                            ev.prevent_default();
                            navigate("#/");
                        }
                    >
                        <span class="nav-icon">"🧭"</span>
                        <span>"Learn"</span>
                    </a>

                    <a
                        href="#/review"
                        class=move || {
                            if matches!(route.get(), Route::Review) {
                                "nav-tab active"
                            } else {
                                "nav-tab"
                            }
                        }
                        on:click=move |ev| {
                            ev.prevent_default();
                            navigate("#/review");
                        }
                    >
                        <span class="nav-icon">"🔁"</span>
                        <span>"Review"</span>
                        <Show when=move || { review_badge() > 0 }>
                            <span class="nav-badge">{review_badge}</span>
                        </Show>
                    </a>

                    <a
                        href="#/playground"
                        class=move || {
                            if matches!(route.get(), Route::Playground) {
                                "nav-tab active"
                            } else {
                                "nav-tab"
                            }
                        }
                        on:click=move |ev| {
                            ev.prevent_default();
                            navigate("#/playground");
                        }
                    >
                        <span class="nav-icon">"🦀"</span>
                        <span>"Playground"</span>
                    </a>

                    <a
                        href="#/settings"
                        class=move || {
                            if matches!(route.get(), Route::Settings) {
                                "nav-tab active"
                            } else {
                                "nav-tab"
                            }
                        }
                        on:click=move |ev| {
                            ev.prevent_default();
                            navigate("#/settings");
                        }
                    >
                        <span class="nav-icon">"⚙️"</span>
                        <span>"Settings"</span>
                    </a>
                </nav>

                <div class="nav-stats">
                    <div
                        class=move || {
                            if practiced_today() {
                                "stat-pill stat-streak active"
                            } else {
                                "stat-pill stat-streak"
                            }
                        }
                        title="Daily learning streak (unlimited attempts — no hearts!)"
                    >
                        <span>"🔥"</span>
                        <span class="stat-val">{streak}</span>
                    </div>
                    <div class="stat-pill stat-xp" title="Total Rust XP earned">
                        <span>"⚡"</span>
                        <span class="stat-val">{xp}</span>
                        <span class="stat-unit">"XP"</span>
                    </div>
                </div>
            </div>
        </header>
    }
}

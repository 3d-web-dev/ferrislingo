use crate::app::navigate;
use crate::curriculum::{all_units, ExerciseKind, EASY_RUST_PLAYLIST};
use crate::storage::UserProgress;
use leptos::prelude::*;

#[component]
pub fn PathView(progress: RwSignal<UserProgress>) -> impl IntoView {
    let units = all_units();
    let total_lessons: usize = units.iter().map(|u| u.lessons.len()).sum();

    let completed_count = move || progress.get().completed_lessons.len();
    let due_count = move || {
        let p = progress.get();
        p.weak_spots.len().max(p.due_concept_tags().len())
    };
    let streak = move || progress.get().effective_streak();
    let practiced_today = move || progress.get().practiced_today();

    view! {
        <div class="page-container path-page">
            <section class="hero-card">
                <div class="hero-left">
                    <div class="hero-eyebrow">"🦀 Rust Edition 2024 • 100% Static Wasm • Zero Hearts"</div>
                    <h1 class="hero-title">"Learn Rust from the ground up."</h1>
                    <p class="hero-subtitle">
                        "Combine tap-to-assemble Code Blocks, compiler-error bridges, and a live Rust 2024 Playground. Unlimited retries — mistakes automatically fuel your spaced-repetition review queue."
                    </p>
                    <div class="hero-actions">
                        <Show when=move || { due_count() > 0 }>
                            <button
                                type="button"
                                class="btn btn-warning"
                                on:click=move |_| navigate("#/review")
                            >
                                {move || format!("🔁 Review {} Due / Weak Spots", due_count())}
                            </button>
                        </Show>
                        <button
                            type="button"
                            class="btn btn-ghost"
                            on:click=move |_| navigate("#/playground")
                        >
                            "🦀 Open Rust 2024 Sandbox"
                        </button>
                        <a
                            class="btn btn-ghost"
                            href=EASY_RUST_PLAYLIST
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            "📺 Easy Rust Playlist ↗"
                        </a>
                    </div>
                </div>

                <div class="hero-stats-grid">
                    <div class="mini-stat">
                        <div class="mini-stat-label">"Lessons Done"</div>
                        <div class="mini-stat-value">
                            {completed_count}" / "{total_lessons}
                        </div>
                    </div>
                    <div class="mini-stat">
                        <div class="mini-stat-label">"Daily Streak"</div>
                        <div class="mini-stat-value">
                            {move || format!("🔥 {} {}", streak(), if streak() == 1 { "day" } else { "days" })}
                        </div>
                        <div class="mini-stat-sub">
                            {move || if practiced_today() { "Active today!" } else { "Complete 1 lesson today" }}
                        </div>
                    </div>
                    <div class="mini-stat">
                        <div class="mini-stat-label">"Weak Spots"</div>
                        <div class="mini-stat-value">{move || progress.get().weak_spots.len()}</div>
                        <div class="mini-stat-sub">"Auto-queued on misses"</div>
                    </div>
                </div>
            </section>

            <div class="units-stack">
                {units.into_iter().map(|unit| {
                    let lesson_ids: Vec<&'static str> = unit.lessons.iter().map(|l| l.id).collect();
                    let unit_total = unit.lessons.len();
                    let unit_completed = Signal::derive(move || {
                        let p = progress.get();
                        lesson_ids.iter().filter(|&&id| p.completed_lessons.contains(id)).count()
                    });
                    let unit_pct = move || {
                        if unit_total == 0 {
                            0
                        } else {
                            (unit_completed.get() * 100) / unit_total
                        }
                    };

                    view! {
                        <section class=format!("unit-section {}", unit.color_class)>
                            <div class="unit-banner">
                                <div class="unit-banner-text">
                                    <div class="unit-kicker">{format!("UNIT {}", unit.number)}</div>
                                    <h2 class="unit-title">{unit.title}</h2>
                                    <p class="unit-subtitle">{unit.subtitle}</p>
                                </div>
                                <div class="unit-progress-wrap">
                                    <div class="unit-progress-text">
                                        {unit_completed}"/"{unit_total}" lessons"
                                    </div>
                                    <div class="progress-track">
                                        <div
                                            class="progress-fill"
                                            style=move || format!("width: {}%;", unit_pct())
                                        ></div>
                                    </div>
                                </div>
                            </div>

                            <div class="skill-path">
                                {unit.lessons.into_iter().enumerate().map(|(idx, lesson)| {
                                    let lesson_id = lesson.id;
                                    let concept_tag = lesson.concept_tag;
                                    let ex_count = lesson.exercises.len();
                                    let pg_count = lesson
                                        .exercises
                                        .iter()
                                        .filter(|e| matches!(e.kind, ExerciseKind::Playground(_)))
                                        .count();

                                    let is_done = move || progress.get().completed_lessons.contains(lesson_id);
                                    let strength = move || progress.get().concept_strength(concept_tag);
                                    let has_weak = {
                                        let ex_ids: Vec<&'static str> = lesson.exercises.iter().map(|e| e.id).collect();
                                        move || {
                                            let p = progress.get();
                                            ex_ids.iter().any(|id| p.weak_spots.iter().any(|w| w == id))
                                        }
                                    };

                                    // Gentle Duolingo-inspired zigzag offset on desktop
                                    let offset_class = match idx % 4 {
                                        0 => "path-node offset-center",
                                        1 => "path-node offset-right",
                                        2 => "path-node offset-center",
                                        _ => "path-node offset-left",
                                    };

                                    view! {
                                        <div class=offset_class>
                                            <button
                                                type="button"
                                                class=move || {
                                                    if is_done() {
                                                        "lesson-card lesson-done"
                                                    } else {
                                                        "lesson-card"
                                                    }
                                                }
                                                on:click=move |_| navigate(&format!("#/lesson/{lesson_id}"))
                                            >
                                                <div class="lesson-badge-circle">
                                                    {move || if is_done() {
                                                        "✓".to_string()
                                                    } else {
                                                        format!("{}.{}", unit.number, lesson.number)
                                                    }}
                                                </div>

                                                <div class="lesson-card-body">
                                                    <div class="lesson-card-top">
                                                        <h3 class="lesson-card-title">{lesson.title}</h3>
                                                        <Show when=has_weak>
                                                            <span class="pill-weak">"Needs Review"</span>
                                                        </Show>
                                                    </div>
                                                    <div class="lesson-card-meta">
                                                        <span>{format!("{ex_count} exercises")}</span>
                                                        <span>"•"</span>
                                                        <span>{format!("{pg_count} Playground")}</span>
                                                        <span>"•"</span>
                                                        <span>{format!("+{} XP", lesson.xp_reward)}</span>
                                                    </div>
                                                    {move || strength().map(|str_pct| view! {
                                                        <div class="mastery-mini">
                                                            <div class="mastery-mini-bar">
                                                                <div
                                                                    class="mastery-mini-fill"
                                                                    style=format!("width: {str_pct}%;")
                                                                ></div>
                                                            </div>
                                                            <span class="mastery-mini-label">{format!("{str_pct}% mastery")}</span>
                                                        </div>
                                                    })}
                                                </div>

                                                <div class="lesson-card-cta">
                                                    {move || if is_done() { "Practice" } else { "Start →" }}
                                                </div>
                                            </button>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </section>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

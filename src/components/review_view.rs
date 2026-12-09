use crate::app::navigate;
use crate::components::code_block::CodeBlockView;
use crate::components::fill_blank::FillBlankView;
use crate::components::rust_editor::PlaygroundExerciseView;
use crate::curriculum::{all_exercises, concept_label, Exercise, ExerciseKind};
use crate::storage::{now_ms, save_progress, UserProgress};
use leptos::prelude::*;

fn build_review_queue(progress: &UserProgress) -> Vec<(String, Exercise)> {
    let catalog = all_exercises();
    let mut selected: Vec<(String, Exercise)> = Vec::new();
    let mut seen_ids = std::collections::BTreeSet::new();

    // 1. Prioritize missed weak-spot exercises first
    for weak_id in &progress.weak_spots {
        if let Some((lesson_title, ex)) = catalog.iter().find(|(_, e)| e.id == weak_id.as_str())
            && seen_ids.insert(ex.id)
        {
            selected.push((lesson_title.clone(), ex.clone()));
        }
    }

    // 2. Add exercises from due concepts (mixing CodeBlock, FillBlank, and Playground)
    let due_tags = progress.due_concept_tags();
    for tag in &due_tags {
        for (lesson_title, ex) in &catalog {
            if ex.concept_tag == tag.as_str() && seen_ids.insert(ex.id) {
                selected.push((lesson_title.clone(), ex.clone()));
                if selected.len() >= 8 {
                    break;
                }
            }
        }
        if selected.len() >= 8 {
            break;
        }
    }

    // 3. Ensure at least one Playground exercise is included when available from practiced concepts
    let has_pg = selected
        .iter()
        .any(|(_, e)| matches!(e.kind, ExerciseKind::Playground(_)));
    if !has_pg && !selected.is_empty() {
        let practiced_tags: std::collections::BTreeSet<&str> =
            progress.concepts.keys().map(|k| k.as_str()).collect();
        if let Some((lt, ex)) = catalog.iter().find(|(_, e)| {
            matches!(e.kind, ExerciseKind::Playground(_))
                && practiced_tags.contains(e.concept_tag)
                && !seen_ids.contains(e.id)
        }) {
            selected.push((lt.clone(), ex.clone()));
        }
    }

    selected.truncate(8);
    selected
}

fn build_quick_mix(progress: &UserProgress) -> Vec<(String, Exercise)> {
    let catalog = all_exercises();
    let mut pool: Vec<(String, Exercise)> = catalog
        .iter()
        .filter(|(_, e)| progress.concepts.contains_key(e.concept_tag))
        .cloned()
        .collect();

    if pool.is_empty() {
        // Brand-new learner: sample Unit 1 exercises across modes
        pool = catalog.into_iter().take(12).collect();
    }

    // Pick a balanced mix: up to 2 CodeBlock, 2 FillBlank, 1 Playground
    let mut out = Vec::new();
    for (lt, ex) in &pool {
        if matches!(ex.kind, ExerciseKind::CodeBlock(_)) && out.len() < 2 {
            out.push((lt.clone(), ex.clone()));
        }
    }
    for (lt, ex) in &pool {
        if matches!(ex.kind, ExerciseKind::FillBlank(_)) && out.len() < 4 {
            out.push((lt.clone(), ex.clone()));
        }
    }
    if let Some((lt, ex)) = pool
        .iter()
        .find(|(_, e)| matches!(e.kind, ExerciseKind::Playground(_)))
    {
        out.push((lt.clone(), ex.clone()));
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
enum ReviewState {
    Hub,
    Active {
        queue: Vec<(String, Exercise)>,
        index: usize,
        earned_xp: u32,
    },
    Done {
        reviewed_count: usize,
        earned_xp: u32,
    },
}

#[component]
pub fn ReviewView(progress: RwSignal<UserProgress>) -> impl IntoView {
    let state = RwSignal::new(ReviewState::Hub);

    view! {
        <div class="page-container review-page">
            {move || match state.get() {
                ReviewState::Hub => {
                    let p = progress.get();
                    let now = now_ms();
                    let due_tags = p.due_concept_tags();
                    let weak_count = p.weak_spots.len();
                    let due_count = due_tags.len();
                    let mastered_count = p.concepts.values().filter(|m| m.strength >= 80).count();
                    let review_queue_preview = build_review_queue(&p);
                    let has_due_or_weak = !review_queue_preview.is_empty();

                    let catalog = all_exercises();
                    let weak_items: Vec<(String, &'static str, &'static str)> = p
                        .weak_spots
                        .iter()
                        .filter_map(|id| {
                            catalog.iter().find(|(_, e)| e.id == id.as_str()).map(|(lt, ex)| {
                                let mode = match ex.kind {
                                    ExerciseKind::CodeBlock(_) => "Code-Block",
                                    ExerciseKind::FillBlank(_) => "Bridge",
                                    ExerciseKind::Playground(_) => "Playground",
                                };
                                (lt.clone(), ex.id, mode)
                            })
                        })
                        .collect();

                    let concepts_list: Vec<(String, crate::storage::ConceptMastery)> =
                        p.concepts.into_iter().collect();

                    view! {
                        <div class="review-hub">
                            <div class="section-header-card">
                                <div>
                                    <div class="hero-eyebrow">"🔁 Leitner Spaced Repetition"</div>
                                    <h1 class="section-title">"Review & Weak Spots"</h1>
                                    <p class="section-sub">
                                        "Every missed exercise lands here automatically — zero hearts lost. Reviewing due concepts strengthens long-term Rust retention across Code-Block, Bridge, and Playground exercises."
                                    </p>
                                </div>
                                <div class="review-cta-group">
                                    {if has_due_or_weak {
                                        let q = review_queue_preview.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class="btn btn-primary btn-lg"
                                                on:click=move |_| {
                                                    state.set(ReviewState::Active {
                                                        queue: q.clone(),
                                                        index: 0,
                                                        earned_xp: 0,
                                                    });
                                                }
                                            >
                                                {format!("▶ Start Review ({} items)", review_queue_preview.len())}
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <button
                                                type="button"
                                                class="btn btn-primary btn-lg"
                                                on:click=move |_| {
                                                    let q = build_quick_mix(&progress.get());
                                                    state.set(ReviewState::Active {
                                                        queue: q,
                                                        index: 0,
                                                        earned_xp: 0,
                                                    });
                                                }
                                            >
                                                "▶ Quick Practice Mix (5 items)"
                                            </button>
                                        }.into_any()
                                    }}
                                </div>
                            </div>

                            <div class="stats-row-4">
                                <div class="stat-card">
                                    <div class="stat-card-num">{weak_count}</div>
                                    <div class="stat-card-label">"Weak Spots Queued"</div>
                                </div>
                                <div class="stat-card">
                                    <div class="stat-card-num">{due_count}</div>
                                    <div class="stat-card-label">"Concepts Due Now"</div>
                                </div>
                                <div class="stat-card">
                                    <div class="stat-card-num">{mastered_count}</div>
                                    <div class="stat-card-label">"Strong Concepts (80%+)"</div>
                                </div>
                                <div class="stat-card">
                                    <div class="stat-card-num">{p.review_sessions_completed}</div>
                                    <div class="stat-card-label">"Reviews Completed"</div>
                                </div>
                            </div>

                            <div class="review-columns">
                                <div class="panel-card">
                                    <h2 class="panel-title">"🎯 Weak Spots Queue"</h2>
                                    {if weak_items.is_empty() {
                                        view! {
                                            <p class="muted">
                                                "No weak spots queued right now! Any missed exercise during a lesson is automatically added here for targeted practice."
                                            </p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <ul class="weak-list">
                                                {weak_items.into_iter().map(|(lesson_title, _id, mode)| view! {
                                                    <li class="weak-item">
                                                        <span>{lesson_title}</span>
                                                        <span class="pill-mode">{mode}</span>
                                                    </li>
                                                }).collect_view()}
                                            </ul>
                                        }.into_any()
                                    }}
                                </div>

                                <div class="panel-card">
                                    <h2 class="panel-title">"📊 Concept Mastery (Leitner Boxes)"</h2>
                                    {if concepts_list.is_empty() {
                                        view! {
                                            <p class="muted">
                                                "Complete your first exercises on the Learn path to start tracking concept mastery and spaced-repetition intervals."
                                            </p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="concept-list">
                                                {concepts_list.into_iter().map(|(tag, mastery)| {
                                                    let due = mastery.is_due(now);
                                                    let label = concept_label(&tag);
                                                    view! {
                                                        <div class="concept-row">
                                                            <div class="concept-row-top">
                                                                <span class="concept-name">{label}</span>
                                                                <span class=if due { "concept-due due" } else { "concept-due fresh" }>
                                                                    {if due {
                                                                        format!("Due • Box {}", mastery.box_level)
                                                                    } else {
                                                                        format!("Box {} • {}%", mastery.box_level, mastery.strength)
                                                                    }}
                                                                </span>
                                                            </div>
                                                            <div class="mastery-mini-bar">
                                                                <div
                                                                    class="mastery-mini-fill"
                                                                    style=format!("width: {}%;", mastery.strength)
                                                                ></div>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            </div>
                        </div>
                    }.into_any()
                }

                ReviewState::Active { queue, index, earned_xp } => {
                    let total = queue.len();
                    let Some((lesson_title, ex)) = queue.get(index).cloned() else {
                        state.set(ReviewState::Done {
                            reviewed_count: total,
                            earned_xp,
                        });
                        return view! { <div></div> }.into_any();
                    };

                    let pct = if total == 0 { 100 } else { (index * 100) / total };
                    let ex_id = ex.id.to_string();
                    let ex_id_correct = ex_id.clone();
                    let ex_id_mistake = ex_id.clone();
                    let concept_tag = ex.concept_tag;
                    let ex_xp = ex.xp;

                    let on_correct = Callback::new(move |()| {
                        progress.update(|p| {
                            p.record_exercise_correct(&ex_id_correct, concept_tag, ex_xp, true);
                            save_progress(p);
                        });
                    });

                    let on_mistake = Callback::new(move |()| {
                        progress.update(|p| {
                            p.record_exercise_mistake(&ex_id_mistake, concept_tag);
                            save_progress(p);
                        });
                    });

                    let queue_next = queue.clone();
                    let on_continue = Callback::new(move |()| {
                        let new_xp = earned_xp + ex_xp;
                        if index + 1 < total {
                            state.set(ReviewState::Active {
                                queue: queue_next.clone(),
                                index: index + 1,
                                earned_xp: new_xp,
                            });
                        } else {
                            let bonus = 25;
                            progress.update(|p| {
                                p.record_review_session_complete(bonus);
                                save_progress(p);
                            });
                            state.set(ReviewState::Done {
                                reviewed_count: total,
                                earned_xp: new_xp + bonus,
                            });
                        }
                    });

                    view! {
                        <div class="lesson-page">
                            <div class="lesson-topbar">
                                <button
                                    type="button"
                                    class="btn btn-ghost btn-sm"
                                    on:click=move |_| state.set(ReviewState::Hub)
                                >
                                    "← Exit Review"
                                </button>
                                <div class="lesson-progress-center">
                                    <div class="lesson-breadcrumb">
                                        {format!("Review Session • {} ({}/{})", lesson_title, index + 1, total)}
                                    </div>
                                    <div class="progress-track progress-lg">
                                        <div class="progress-fill" style=format!("width: {pct}%;")></div>
                                    </div>
                                </div>
                            </div>

                            {match ex.kind {
                                ExerciseKind::CodeBlock(cb) => view! {
                                    <CodeBlockView
                                        exercise_id=format!("rev_{ex_id}_{index}")
                                        exercise=cb
                                        on_correct=on_correct
                                        on_mistake=on_mistake
                                        on_continue=on_continue
                                    />
                                }.into_any(),
                                ExerciseKind::FillBlank(fb) => view! {
                                    <FillBlankView
                                        exercise=fb
                                        on_correct=on_correct
                                        on_mistake=on_mistake
                                        on_continue=on_continue
                                    />
                                }.into_any(),
                                ExerciseKind::Playground(pg) => view! {
                                    <PlaygroundExerciseView
                                        exercise=pg
                                        on_correct=on_correct
                                        on_mistake=on_mistake
                                        on_continue=on_continue
                                    />
                                }.into_any(),
                            }}
                        </div>
                    }.into_any()
                }

                ReviewState::Done { reviewed_count, earned_xp } => view! {
                    <div class="complete-card">
                        <div class="complete-icon">"🧠✨"</div>
                        <h1 class="complete-title">"Review Session Complete!"</h1>
                        <p class="complete-sub">
                            {format!("You strengthened {reviewed_count} Rust exercises and advanced your Leitner boxes.")}
                        </p>
                        <div class="complete-stats">
                            <div class="complete-stat">
                                <div class="complete-stat-val">{format!("+{earned_xp} XP")}</div>
                                <div class="complete-stat-label">"XP Earned"</div>
                            </div>
                            <div class="complete-stat">
                                <div class="complete-stat-val">{format!("🔥 {}", progress.get().effective_streak())}</div>
                                <div class="complete-stat-label">"Day Streak"</div>
                            </div>
                        </div>
                        <div class="complete-actions">
                            <button type="button" class="btn btn-ghost" on:click=move |_| state.set(ReviewState::Hub)>
                                "Back to Review Hub"
                            </button>
                            <button type="button" class="btn btn-primary" on:click=move |_| navigate("#/")>
                                "Continue Learning →"
                            </button>
                        </div>
                    </div>
                }.into_any(),
            }}
        </div>
    }
}

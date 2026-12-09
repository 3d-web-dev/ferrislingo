use crate::app::navigate;
use crate::components::code_block::CodeBlockView;
use crate::components::fill_blank::FillBlankView;
use crate::components::rust_editor::PlaygroundExerciseView;
use crate::curriculum::{all_units, find_lesson, ExerciseKind};
use crate::storage::{save_progress, UserProgress};
use crate::syntax::tokenize_rust;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LessonPhase {
    Notes,
    Exercise(usize),
    Complete,
}

fn next_lesson_id(current_id: &str) -> Option<&'static str> {
    let all: Vec<&'static str> = all_units()
        .into_iter()
        .flat_map(|u| u.lessons.into_iter().map(|l| l.id))
        .collect();
    let idx = all.iter().position(|&id| id == current_id)?;
    all.get(idx + 1).copied()
}

#[component]
pub fn LessonView(lesson_id: String, progress: RwSignal<UserProgress>) -> impl IntoView {
    let found = find_lesson(&lesson_id);

    let Some((unit, lesson)) = found else {
        return view! {
            <div class="page-container">
                <div class="empty-card">
                    <h2>"Lesson not found"</h2>
                    <p>"We couldn't find that lesson in the Rust 2024 curriculum."</p>
                    <button type="button" class="btn btn-primary" on:click=move |_| navigate("#/")>
                        "← Back to Skill Tree"
                    </button>
                </div>
            </div>
        }
        .into_any();
    };

    let phase = RwSignal::new(LessonPhase::Notes);
    let show_notes_drawer = RwSignal::new(false);
    let session_xp = RwSignal::new(0u32);
    let session_mistakes = RwSignal::new(0u32);

    let total_exercises = lesson.exercises.len();
    let lesson_stored = StoredValue::new(lesson.clone());
    let next_id = next_lesson_id(lesson.id);

    let progress_pct = move || match phase.get() {
        LessonPhase::Notes => 0,
        LessonPhase::Exercise(idx) => {
            if total_exercises == 0 {
                100
            } else {
                ((idx) * 100) / total_exercises
            }
        }
        LessonPhase::Complete => 100,
    };

    view! {
        <div class="page-container lesson-page">
            <div class="lesson-topbar">
                <button
                    type="button"
                    class="btn btn-ghost btn-sm"
                    on:click=move |_| navigate("#/")
                >
                    "← Path"
                </button>

                <div class="lesson-progress-center">
                    <div class="lesson-breadcrumb">
                        {format!("Unit {} • Lesson {}: {}", unit.number, lesson.number, lesson.title)}
                    </div>
                    <div class="progress-track progress-lg">
                        <div
                            class="progress-fill"
                            style=move || format!("width: {}%;", progress_pct())
                        ></div>
                    </div>
                </div>

                <Show when=move || matches!(phase.get(), LessonPhase::Exercise(_))>
                    <button
                        type="button"
                        class="btn btn-ghost btn-sm"
                        on:click=move |_| show_notes_drawer.update(|v| *v = !*v)
                    >
                        {move || if show_notes_drawer.get() { "Hide Notes" } else { "📖 Notes" }}
                    </button>
                </Show>
            </div>

            // Peekable Lesson Notes Drawer during exercises
            <Show when=move || show_notes_drawer.get() && matches!(phase.get(), LessonPhase::Exercise(_))>
                {
                    let l = lesson_stored.get_value();
                    let tokens = tokenize_rust(l.notes.example_code);
                    view! {
                        <div class="notes-peek-drawer">
                            <div class="notes-peek-header">
                                <strong>{"📖 Quick Notes: "}{l.title}</strong>
                                <button type="button" class="btn-link" on:click=move |_| show_notes_drawer.set(false)>
                                    "Close"
                                </button>
                            </div>
                            <ul class="notes-bullets compact">
                                {l.notes.bullets.into_iter().map(|b| view! { <li>{b}</li> }).collect_view()}
                            </ul>
                            <pre class="code-preview"><code>
                                {tokens.into_iter().map(|t| view! {
                                    <span class=t.kind.css_class()>{t.text}</span>
                                }).collect_view()}
                            </code></pre>
                        </div>
                    }
                }
            </Show>

            {move || match phase.get() {
                LessonPhase::Notes => {
                    let l = lesson_stored.get_value();
                    let tokens = tokenize_rust(l.notes.example_code);
                    view! {
                        <div class="notes-card">
                            <div class="notes-header">
                                <span class="mode-badge badge-notes">"📖 Lesson Notes"</span>
                                <span class="edition-chip">"Rust Edition 2024"</span>
                            </div>

                            <h1 class="notes-title">{l.title}</h1>
                            <p class="notes-summary">{l.notes.summary}</p>

                            <ul class="notes-bullets">
                                {l.notes.bullets.into_iter().map(|b| view! { <li>{b}</li> }).collect_view()}
                            </ul>

                            <div class="notes-snippet">
                                <div class="notes-snippet-label">"Example (Rust 2024)"</div>
                                <pre class="code-preview"><code>
                                    {tokens.into_iter().map(|t| view! {
                                        <span class=t.kind.css_class()>{t.text}</span>
                                    }).collect_view()}
                                </code></pre>
                            </div>

                            <div class="notes-footer">
                                <a
                                    class="btn btn-ghost"
                                    href=l.notes.playlist_url
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    "📺 Watch Easy Rust Playlist ↗"
                                </a>

                                <button
                                    type="button"
                                    class="btn btn-primary btn-lg"
                                    on:click=move |_| phase.set(LessonPhase::Exercise(0))
                                >
                                    {format!("Start {} Exercises →", total_exercises)}
                                </button>
                            </div>
                        </div>
                    }.into_any()
                }

                LessonPhase::Exercise(idx) => {
                    let l = lesson_stored.get_value();
                    let Some(ex) = l.exercises.get(idx).cloned() else {
                        phase.set(LessonPhase::Complete);
                        return view! { <div></div> }.into_any();
                    };

                    let ex_id = ex.id.to_string();
                    let ex_id_for_correct = ex_id.clone();
                    let ex_id_for_mistake = ex_id.clone();
                    let concept_tag = ex.concept_tag;
                    let ex_xp = ex.xp;
                    let lesson_id_done = l.id;
                    let lesson_bonus_xp = l.xp_reward;

                    let on_correct = Callback::new(move |()| {
                        session_xp.update(|x| *x += ex_xp);
                        progress.update(|p| {
                            p.record_exercise_correct(&ex_id_for_correct, concept_tag, ex_xp, false);
                            save_progress(p);
                        });
                    });

                    let on_mistake = Callback::new(move |()| {
                        session_mistakes.update(|m| *m += 1);
                        progress.update(|p| {
                            p.record_exercise_mistake(&ex_id_for_mistake, concept_tag);
                            save_progress(p);
                        });
                    });

                    let on_continue = Callback::new(move |()| {
                        show_notes_drawer.set(false);
                        if idx + 1 < total_exercises {
                            phase.set(LessonPhase::Exercise(idx + 1));
                        } else {
                            session_xp.update(|x| *x += lesson_bonus_xp);
                            progress.update(|p| {
                                p.record_lesson_complete(lesson_id_done, lesson_bonus_xp);
                                save_progress(p);
                            });
                            phase.set(LessonPhase::Complete);
                        }
                    });

                    view! {
                        <div class="exercise-step-label">
                            {format!("Exercise {} of {}", idx + 1, total_exercises)}
                        </div>
                        {match ex.kind {
                            ExerciseKind::CodeBlock(cb) => view! {
                                <CodeBlockView
                                    exercise_id=ex_id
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
                    }.into_any()
                }

                LessonPhase::Complete => {
                    let l = lesson_stored.get_value();
                    let streak_now = progress.get().effective_streak();
                    let mistakes = session_mistakes.get();
                    view! {
                        <div class="complete-card">
                            <div class="complete-icon">"🎉🦀"</div>
                            <h1 class="complete-title">"Lesson Complete!"</h1>
                            <p class="complete-sub">
                                {format!("You finished \"{}\". Your spaced-repetition schedule and daily streak are updated!", l.title)}
                            </p>

                            <div class="complete-stats">
                                <div class="complete-stat">
                                    <div class="complete-stat-val">{format!("+{} XP", session_xp.get())}</div>
                                    <div class="complete-stat-label">"XP Earned"</div>
                                </div>
                                <div class="complete-stat">
                                    <div class="complete-stat-val">{format!("🔥 {}", streak_now)}</div>
                                    <div class="complete-stat-label">"Day Streak"</div>
                                </div>
                                <div class="complete-stat">
                                    <div class="complete-stat-val">{mistakes}</div>
                                    <div class="complete-stat-label">"Queued for Review"</div>
                                </div>
                            </div>

                            <div class="complete-actions">
                                <button
                                    type="button"
                                    class="btn btn-ghost"
                                    on:click=move |_| navigate("#/")
                                >
                                    "Back to Skill Tree"
                                </button>
                                <Show when=move || { mistakes > 0 }>
                                    <button
                                        type="button"
                                        class="btn btn-warning"
                                        on:click=move |_| navigate("#/review")
                                    >
                                        "Review Weak Spots"
                                    </button>
                                </Show>
                                {next_id.map(|nid| view! {
                                    <button
                                        type="button"
                                        class="btn btn-primary btn-lg"
                                        on:click=move |_| navigate(&format!("#/lesson/{nid}"))
                                    >
                                        "Next Lesson →"
                                    </button>
                                })}
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
    .into_any()
}

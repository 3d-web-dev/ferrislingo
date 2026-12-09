use crate::curriculum::FillBlankExercise;
use crate::syntax::tokenize_rust;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
enum BlankCheck {
    Idle,
    Correct,
    Wrong(String),
}

#[component]
pub fn FillBlankView(
    exercise: FillBlankExercise,
    on_correct: Callback<()>,
    on_mistake: Callback<()>,
    on_continue: Callback<()>,
) -> impl IntoView {
    let blank_count = exercise.blanks.len();
    let values = RwSignal::new(vec![String::new(); blank_count]);
    let active_blank = RwSignal::new(0usize);
    let check_state = RwSignal::new(BlankCheck::Idle);
    let show_hint = RwSignal::new(false);
    let reported_mistake = RwSignal::new(false);
    let reported_correct = RwSignal::new(false);

    let blanks_stored = StoredValue::new(exercise.blanks.clone());
    let segments_stored = StoredValue::new(exercise.segments.clone());
    let hint = exercise.hint;
    let explanation = exercise.explanation;

    let run_check = move || {
        let vals = values.get();
        if vals.iter().any(|v| v.trim().is_empty()) {
            return;
        }
        let blanks = blanks_stored.get_value();
        let mut wrong_slots = Vec::new();
        for (i, blank) in blanks.iter().enumerate() {
            let answer = vals.get(i).map(|s| s.trim()).unwrap_or("");
            if !blank.accepted.iter().any(|acc| *acc == answer) {
                wrong_slots.push(i + 1);
            }
        }

        if wrong_slots.is_empty() {
            check_state.set(BlankCheck::Correct);
            if !reported_correct.get() {
                reported_correct.set(true);
                on_correct.run(());
            }
        } else {
            let slot_desc = if blank_count == 1 {
                "Check the blank in your Rust snippet.".to_string()
            } else {
                format!(
                    "Check blank {} — remember how Rust syntax fits here.",
                    wrong_slots
                        .iter()
                        .map(|n| format!("#{n}"))
                        .collect::<Vec<_>>()
                        .join(" and ")
                )
            };
            check_state.set(BlankCheck::Wrong(format!("{slot_desc} {explanation}")));
            if !reported_mistake.get() {
                reported_mistake.set(true);
                on_mistake.run(());
            }
        }
    };

    let all_filled = move || values.get().iter().all(|v| !v.trim().is_empty());

    let pick_choice = move |choice: &'static str| {
        if matches!(check_state.get(), BlankCheck::Correct) {
            return;
        }
        let idx = active_blank.get().min(blank_count.saturating_sub(1));
        values.update(|v| {
            if let Some(slot) = v.get_mut(idx) {
                *slot = choice.to_string();
            }
        });
        if matches!(check_state.get(), BlankCheck::Wrong(_)) {
            check_state.set(BlankCheck::Idle);
        }
        // Auto-advance to next empty blank
        if idx + 1 < blank_count {
            active_blank.set(idx + 1);
        }
    };

    view! {
        <div class="exercise-card">
            <div class="exercise-header">
                <span class="mode-badge badge-bridge">{"🔍 "}{exercise.mode_badge}</span>
                <span class="unlimited-tag">"∞ Unlimited attempts"</span>
            </div>

            <h2 class="exercise-prompt">{exercise.prompt}</h2>

            <div class=move || match check_state.get() {
                BlankCheck::Correct => "fill-code-box box-correct",
                BlankCheck::Wrong(_) => "fill-code-box box-wrong",
                BlankCheck::Idle => "fill-code-box",
            }>
                <pre class="fill-code-pre"><code>
                    {move || {
                        let segs = segments_stored.get_value();
                        let blanks = blanks_stored.get_value();
                        segs.into_iter().enumerate().map(|(i, seg)| {
                            let tokens = tokenize_rust(seg);
                            let blank_opt = blanks.get(i).cloned();
                            view! {
                                {tokens.into_iter().map(|t| view! {
                                    <span class=t.kind.css_class()>{t.text}</span>
                                }).collect_view()}
                                {blank_opt.map(|b| {
                                    let is_active = move || active_blank.get() == i;
                                    let width_ch = move || {
                                        let len = values.get().get(i).map(|s| s.len()).unwrap_or(0);
                                        len.max(b.placeholder.len()).max(5) + 2
                                    };
                                    view! {
                                        <input
                                            type="text"
                                            class=move || if is_active() { "blank-input active" } else { "blank-input" }
                                            style=move || format!("width: {}ch;", width_ch())
                                            placeholder=b.placeholder
                                            spellcheck="false"
                                            autocomplete="off"
                                            autocapitalize="off"
                                            disabled=move || matches!(check_state.get(), BlankCheck::Correct)
                                            prop:value=move || values.get().get(i).cloned().unwrap_or_default()
                                            on:focus=move |_| active_blank.set(i)
                                            on:input=move |ev| {
                                                let val = event_target_value(&ev);
                                                values.update(|vs| {
                                                    if let Some(slot) = vs.get_mut(i) {
                                                        *slot = val;
                                                    }
                                                });
                                                if matches!(check_state.get(), BlankCheck::Wrong(_)) {
                                                    check_state.set(BlankCheck::Idle);
                                                }
                                            }
                                            on:keydown=move |ev| {
                                                if ev.key() == "Enter" {
                                                    ev.prevent_default();
                                                    run_check();
                                                }
                                            }
                                        />
                                    }
                                })}
                            }
                        }).collect_view()
                    }}
                </code></pre>
            </div>

            <div class="quick-choices">
                <div class="quick-choices-label">
                    {move || {
                        if blank_count > 1 {
                            format!("Quick-pick for Blank #{} (or type directly):", active_blank.get() + 1)
                        } else {
                            "Quick-pick a Rust token (or type directly):".to_string()
                        }
                    }}
                </div>
                <div class="choice-chips">
                    {move || {
                        let idx = active_blank.get().min(blank_count.saturating_sub(1));
                        let choices = blanks_stored
                            .get_value()
                            .get(idx)
                            .map(|b| b.choices.clone())
                            .unwrap_or_default();
                        choices.into_iter().map(|ch| {
                            view! {
                                <button
                                    type="button"
                                    class="token-pill"
                                    disabled=move || matches!(check_state.get(), BlankCheck::Correct)
                                    on:click=move |_| pick_choice(ch)
                                >
                                    {ch}
                                </button>
                            }
                        }).collect_view()
                    }}
                </div>
            </div>

            <Show when=move || show_hint.get()>
                <div class="hint-callout">
                    <strong>"💡 Hint: "</strong>
                    <span>{hint}</span>
                </div>
            </Show>

            {move || match check_state.get() {
                BlankCheck::Idle => view! { <div></div> }.into_any(),
                BlankCheck::Wrong(msg) => view! {
                    <div class="feedback-banner feedback-wrong">
                        <div class="feedback-title">"Not quite — try adjusting the blank! (Queued for extra review)"</div>
                        <p class="feedback-body">{msg}</p>
                    </div>
                }.into_any(),
                BlankCheck::Correct => view! {
                    <div class="feedback-banner feedback-correct">
                        <div class="feedback-title">"✅ Clean Rust!"</div>
                        <p class="feedback-body">{explanation}</p>
                    </div>
                }.into_any(),
            }}

            <div class="exercise-actions">
                <div class="action-group-left">
                    <button
                        type="button"
                        class="btn btn-ghost"
                        on:click=move |_| show_hint.update(|h| *h = !*h)
                    >
                        {move || if show_hint.get() { "Hide Hint" } else { "💡 Hint" }}
                    </button>
                    <button
                        type="button"
                        class="btn btn-ghost"
                        disabled=move || matches!(check_state.get(), BlankCheck::Correct)
                        on:click=move |_| {
                            values.set(vec![String::new(); blank_count]);
                            active_blank.set(0);
                            check_state.set(BlankCheck::Idle);
                        }
                    >
                        "Clear"
                    </button>
                </div>

                <Show
                    when=move || matches!(check_state.get(), BlankCheck::Correct)
                    fallback=move || view! {
                        <button
                            type="button"
                            class="btn btn-primary"
                            disabled=move || !all_filled()
                            on:click=move |_| run_check()
                        >
                            "Check Answer"
                        </button>
                    }
                >
                    <button
                        type="button"
                        class="btn btn-success"
                        on:click=move |_| on_continue.run(())
                    >
                        "Continue →"
                    </button>
                </Show>
            </div>
        </div>
    }
}

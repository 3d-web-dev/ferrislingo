use crate::curriculum::CodeBlockExercise;
use crate::syntax::tokenize_rust;
use leptos::prelude::*;

/// Deterministic shuffle seeded by exercise ID so token pills stay in a stable shuffled order.
fn shuffled_tokens(exercise_id: &str, tokens: &[&'static str]) -> Vec<(usize, &'static str)> {
    let mut items: Vec<(usize, &'static str)> = tokens.iter().copied().enumerate().collect();
    let mut seed: u64 = 14695981039346656037;
    for b in exercise_id.bytes() {
        seed ^= b as u64;
        seed = seed.wrapping_mul(1099511628211);
    }
    if items.len() > 1 {
        for i in (1..items.len()).rev() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = ((seed >> 32) as usize) % (i + 1);
            items.swap(i, j);
        }
    }
    items
}

fn should_break_line_after(tok: &str) -> bool {
    matches!(tok, ";" | "{" | "}") || tok.ends_with(';') || tok.ends_with('{')
}

#[derive(Clone, Debug, PartialEq)]
enum CheckState {
    Idle,
    Correct,
    Wrong(String),
}

#[component]
pub fn CodeBlockView(
    exercise_id: String,
    exercise: CodeBlockExercise,
    on_correct: Callback<()>,
    on_mistake: Callback<()>,
    on_continue: Callback<()>,
) -> impl IntoView {
    let bank = StoredValue::new(shuffled_tokens(&exercise_id, &exercise.tokens));
    let selected_indices = RwSignal::new(Vec::<usize>::new());
    let check_state = RwSignal::new(CheckState::Idle);
    let show_hint = RwSignal::new(false);
    let reported_mistake = RwSignal::new(false);
    let reported_correct = RwSignal::new(false);

    let accepted = StoredValue::new(exercise.accepted_sequences.clone());
    let wrong_feedback = StoredValue::new(exercise.wrong_token_feedback.clone());
    let explanation = exercise.explanation;
    let hint = exercise.hint;

    let add_token = move |idx: usize| {
        if matches!(check_state.get(), CheckState::Correct) {
            return;
        }
        selected_indices.update(|sel| {
            if !sel.contains(&idx) {
                sel.push(idx);
            }
        });
        if matches!(check_state.get(), CheckState::Wrong(_)) {
            check_state.set(CheckState::Idle);
        }
    };

    let remove_at = move |pos: usize| {
        if matches!(check_state.get(), CheckState::Correct) {
            return;
        }
        selected_indices.update(|sel| {
            if pos < sel.len() {
                sel.remove(pos);
            }
        });
        if matches!(check_state.get(), CheckState::Wrong(_)) {
            check_state.set(CheckState::Idle);
        }
    };

    let clear_all = move |_| {
        if matches!(check_state.get(), CheckState::Correct) {
            return;
        }
        selected_indices.set(Vec::new());
        check_state.set(CheckState::Idle);
    };

    let check_answer = move |_| {
        let sel = selected_indices.get();
        if sel.is_empty() {
            return;
        }
        let bank_items = bank.get_value();
        let chosen: Vec<&str> = sel
            .iter()
            .filter_map(|&idx| bank_items.iter().find(|(i, _)| *i == idx).map(|(_, t)| *t))
            .collect();

        let is_match = accepted
            .get_value()
            .iter()
            .any(|seq| seq.as_slice() == chosen.as_slice());

        if is_match {
            check_state.set(CheckState::Correct);
            if !reported_correct.get() {
                reported_correct.set(true);
                on_correct.run(());
            }
        } else {
            // Find specific feedback for any distractor token chosen
            let specific = wrong_feedback.get_value().into_iter().find_map(|(tok, msg)| {
                if chosen.contains(&tok) {
                    Some(msg.to_string())
                } else {
                    None
                }
            });

            let msg = specific.unwrap_or_else(|| {
                format!("Not quite in the right Rust order yet. {explanation}")
            });
            check_state.set(CheckState::Wrong(msg));
            if !reported_mistake.get() {
                reported_mistake.set(true);
                on_mistake.run(());
            }
        }
    };

    // Group selected tokens into visual code lines
    let tray_lines = move || {
        let sel = selected_indices.get();
        let bank_items = bank.get_value();
        let mut lines: Vec<Vec<(usize, &'static str)>> = vec![Vec::new()];
        for (pos, &orig_idx) in sel.iter().enumerate() {
            if let Some((_, text)) = bank_items.iter().find(|(i, _)| *i == orig_idx) {
                lines.last_mut().unwrap().push((pos, *text));
                if should_break_line_after(text) {
                    lines.push(Vec::new());
                }
            }
        }
        if lines.len() > 1 && lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        lines
    };

    view! {
        <div class="exercise-card">
            <div class="exercise-header">
                <span class="mode-badge badge-blocks">"🧱 Code-Block Builder"</span>
                <span class="unlimited-tag">"∞ Unlimited attempts"</span>
            </div>

            <h2 class="exercise-prompt">{exercise.prompt}</h2>

            {exercise.context_code.map(|snippet| {
                let tokens = tokenize_rust(snippet);
                view! {
                    <div class="context-code-box">
                        <div class="context-code-label">"Context"</div>
                        <pre class="code-preview"><code>
                            {tokens.into_iter().map(|t| view! {
                                <span class=t.kind.css_class()>{t.text}</span>
                            }).collect_view()}
                        </code></pre>
                    </div>
                }
            })}

            <div class=move || match check_state.get() {
                CheckState::Correct => "answer-tray tray-correct",
                CheckState::Wrong(_) => "answer-tray tray-wrong",
                CheckState::Idle => "answer-tray",
            }>
                <div class="tray-header">
                    <span>"Your Rust code (click any block to remove):"</span>
                    <button
                        type="button"
                        class="btn-link"
                        disabled=move || selected_indices.get().is_empty() || matches!(check_state.get(), CheckState::Correct)
                        on:click=clear_all
                    >
                        "Clear"
                    </button>
                </div>

                <Show
                    when=move || !selected_indices.get().is_empty()
                    fallback=|| view! {
                        <div class="tray-placeholder">"Tap Rust syntax blocks below to assemble your answer..."</div>
                    }
                >
                    <div class="tray-lines">
                        {move || {
                            tray_lines()
                                .into_iter()
                                .enumerate()
                                .map(|(line_idx, line)| {
                                    view! {
                                        <div class="tray-line">
                                            <span class="tray-line-num">{line_idx + 1}</span>
                                            <div class="tray-line-tokens">
                                                {line.into_iter().map(|(pos, text)| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="token-pill token-selected"
                                                            on:click=move |_| remove_at(pos)
                                                        >
                                                            {text}
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                </Show>
            </div>

            <div class="token-bank" role="group" aria-label="Available Rust code blocks">
                {bank.get_value().into_iter().map(|(orig_idx, text)| {
                    let is_used = move || selected_indices.get().contains(&orig_idx);
                    view! {
                        <button
                            type="button"
                            class=move || if is_used() { "token-pill token-used" } else { "token-pill" }
                            disabled=is_used
                            on:click=move |_| add_token(orig_idx)
                        >
                            {text}
                        </button>
                    }
                }).collect_view()}
            </div>

            <Show when=move || show_hint.get()>
                <div class="hint-callout">
                    <strong>"💡 Hint: "</strong>
                    <span>{hint}</span>
                </div>
            </Show>

            {move || match check_state.get() {
                CheckState::Idle => view! { <div></div> }.into_any(),
                CheckState::Wrong(msg) => view! {
                    <div class="feedback-banner feedback-wrong">
                        <div class="feedback-title">"Not quite — keep going! (Queued for extra review)"</div>
                        <p class="feedback-body">{msg}</p>
                    </div>
                }.into_any(),
                CheckState::Correct => view! {
                    <div class="feedback-banner feedback-correct">
                        <div class="feedback-title">"✅ Spot on!"</div>
                        <p class="feedback-body">{explanation}</p>
                    </div>
                }.into_any(),
            }}

            <div class="exercise-actions">
                <button
                    type="button"
                    class="btn btn-ghost"
                    on:click=move |_| show_hint.update(|h| *h = !*h)
                >
                    {move || if show_hint.get() { "Hide Hint" } else { "💡 Hint" }}
                </button>

                <Show
                    when=move || matches!(check_state.get(), CheckState::Correct)
                    fallback=move || view! {
                        <button
                            type="button"
                            class="btn btn-primary"
                            disabled=move || selected_indices.get().is_empty()
                            on:click=check_answer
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

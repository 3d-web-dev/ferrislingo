use crate::curriculum::PlaygroundExercise;
use crate::playground_api::{
    open_in_playground_url, run_and_grade, ExecutionError, GradeResult,
};
use crate::syntax::tokenize_rust;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

/// Lightweight Rust-native code editor with synced line numbers, Tab=4 spaces,
/// Enter auto-indent, and a live Rust-tokenized syntax highlighting overlay.
#[component]
pub fn RustCodeEditor(
    code: RwSignal<String>,
    #[prop(optional)] on_run_shortcut: Option<Callback<()>>,
    #[prop(default = 260)] min_height_px: u32,
) -> impl IntoView {
    let textarea_ref = NodeRef::<html::Textarea>::new();
    let pre_ref = NodeRef::<html::Pre>::new();
    let gutter_ref = NodeRef::<html::Div>::new();

    let sync_scroll = move || {
        if let Some(ta) = textarea_ref.get() {
            let top = ta.scroll_top();
            let left = ta.scroll_left();
            if let Some(pre) = pre_ref.get() {
                pre.set_scroll_top(top);
                pre.set_scroll_left(left);
            }
            if let Some(gutter) = gutter_ref.get() {
                gutter.set_scroll_top(top);
            }
        }
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();

        // Cmd+Enter or Ctrl+Enter runs code
        if key == "Enter" && (ev.meta_key() || ev.ctrl_key()) {
            if let Some(cb) = on_run_shortcut {
                ev.prevent_default();
                cb.run(());
            }
            return;
        }

        let Some(target) = ev.target() else { return };
        let Ok(ta) = target.dyn_into::<web_sys::HtmlTextAreaElement>() else {
            return;
        };

        if key == "Tab" {
            ev.prevent_default();
            let current = ta.value();
            let start = ta.selection_start().ok().flatten().unwrap_or(0) as usize;
            let end = ta.selection_end().ok().flatten().unwrap_or(start as u32) as usize;

            let byte_start = utf16_to_byte_idx(&current, start);
            let byte_end = utf16_to_byte_idx(&current, end);

            let mut updated = String::with_capacity(current.len() + 4);
            updated.push_str(&current[..byte_start]);
            updated.push_str("    ");
            updated.push_str(&current[byte_end..]);

            code.set(updated.clone());
            ta.set_value(&updated);
            let new_pos = (start + 4) as u32;
            let _ = ta.set_selection_range(new_pos, new_pos);
            sync_scroll();
        } else if key == "Enter" {
            ev.prevent_default();
            let current = ta.value();
            let start = ta.selection_start().ok().flatten().unwrap_or(0) as usize;
            let end = ta.selection_end().ok().flatten().unwrap_or(start as u32) as usize;

            let byte_start = utf16_to_byte_idx(&current, start);
            let byte_end = utf16_to_byte_idx(&current, end);

            let before = &current[..byte_start];
            let current_line = before.rsplit('\n').next().unwrap_or("");
            let base_indent: String = current_line
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect();
            let extra = if current_line.trim_end().ends_with('{') {
                "    "
            } else {
                ""
            };
            let insertion = format!("\n{base_indent}{extra}");

            let mut updated = String::with_capacity(current.len() + insertion.len());
            updated.push_str(before);
            updated.push_str(&insertion);
            updated.push_str(&current[byte_end..]);

            let added_utf16 = insertion.encode_utf16().count();
            code.set(updated.clone());
            ta.set_value(&updated);
            let new_pos = (start + added_utf16) as u32;
            let _ = ta.set_selection_range(new_pos, new_pos);
            sync_scroll();
        }
    };

    let line_count = move || {
        let c = code.get();
        c.lines().count().max(1) + if c.ends_with('\n') { 1 } else { 0 }
    };

    view! {
        <div class="rust-editor-shell" style=format!("min-height: {min_height_px}px;")>
            <div class="editor-gutter" node_ref=gutter_ref aria-hidden="true">
                {move || {
                    (1..=line_count())
                        .map(|n| view! { <div class="gutter-line">{n}</div> })
                        .collect_view()
                }}
            </div>

            <div class="editor-stage">
                <pre class="editor-highlight" node_ref=pre_ref aria-hidden="true"><code>
                    {move || {
                        let src = code.get();
                        let tokens = tokenize_rust(&src);
                        let trailing = if src.ends_with('\n') { "\n " } else { "" };
                        view! {
                            {tokens.into_iter().map(|t| view! {
                                <span class=t.kind.css_class()>{t.text}</span>
                            }).collect_view()}
                            {trailing}
                        }
                    }}
                </code></pre>

                <textarea
                    node_ref=textarea_ref
                    class="editor-textarea"
                    aria-label="Rust 2024 code editor"
                    spellcheck="false"
                    autocomplete="off"
                    autocapitalize="off"
                    prop:value=move || code.get()
                    on:input=move |ev| {
                        code.set(event_target_value(&ev));
                        sync_scroll();
                    }
                    on:scroll=move |_| sync_scroll()
                    on:keydown=handle_keydown
                />
            </div>
        </div>
    }
}

fn utf16_to_byte_idx(s: &str, utf16_offset: usize) -> usize {
    let mut u16_count = 0;
    for (byte_idx, ch) in s.char_indices() {
        if u16_count >= utf16_offset {
            return byte_idx;
        }
        u16_count += ch.len_utf16();
    }
    s.len()
}

#[derive(Clone, Debug, PartialEq)]
enum RunState {
    Idle,
    Running,
    Graded(GradeResult),
    ApiFailed(ExecutionError),
    SelfMarkedComplete,
}

#[component]
pub fn PlaygroundExerciseView(
    exercise: PlaygroundExercise,
    on_correct: Callback<()>,
    on_mistake: Callback<()>,
    on_continue: Callback<()>,
) -> impl IntoView {
    let code = RwSignal::new(exercise.starter_code.to_string());
    let run_state = RwSignal::new(RunState::Idle);
    let hint_level = RwSignal::new(0usize); // 0 = closed, 1..=3 = hints revealed
    let show_compare = RwSignal::new(false);
    let reported_correct = RwSignal::new(false);
    let reported_mistake = RwSignal::new(false);

    let starter = exercise.starter_code;
    let solution = exercise.solution_code;
    let grading = StoredValue::new(exercise.grading.clone());
    let hints = exercise.hints;
    let explanation = exercise.explanation;

    let execute_and_check = move || {
        if matches!(run_state.get(), RunState::Running) {
            return;
        }
        let src = code.get();
        let rule = grading.get_value();
        run_state.set(RunState::Running);

        spawn_local(async move {
            match run_and_grade(&src, &rule).await {
                Ok(result) => {
                    if result.passed {
                        if !reported_correct.get_untracked() {
                            reported_correct.set(true);
                            on_correct.run(());
                        }
                    } else if !reported_mistake.get_untracked() {
                        reported_mistake.set(true);
                        on_mistake.run(());
                    }
                    run_state.set(RunState::Graded(result));
                }
                Err(err) => {
                    run_state.set(RunState::ApiFailed(err));
                }
            }
        });
    };

    let is_passed = move || {
        matches!(
            run_state.get(),
            RunState::Graded(GradeResult { passed: true, .. }) | RunState::SelfMarkedComplete
        )
    };

    view! {
        <div class="exercise-card exercise-card-wide">
            <div class="exercise-header">
                <span class="mode-badge badge-playground">"🦀 Rust 2024 Playground"</span>
                <span class="edition-chip">"stable • debug • edition 2024"</span>
                <span class="unlimited-tag">"∞ Unlimited attempts"</span>
            </div>

            <h2 class="exercise-prompt">{exercise.prompt}</h2>

            <div class="editor-toolbar">
                <span class="toolbar-hint">"Tab = 4 spaces • Ctrl/⌘ + Enter to Run"</span>
                <div class="toolbar-actions">
                    <button
                        type="button"
                        class="btn-link"
                        on:click=move |_| {
                            code.set(starter.to_string());
                            run_state.set(RunState::Idle);
                        }
                    >
                        "Reset Starter"
                    </button>
                    <a
                        class="btn-link"
                        href=move || open_in_playground_url(&code.get())
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "Open in play.rust-lang.org ↗"
                    </a>
                </div>
            </div>

            <RustCodeEditor
                code=code
                on_run_shortcut=Callback::new(move |_| execute_and_check())
                min_height_px=240
            />

            <div class="exercise-actions">
                <div class="action-group-left">
                    <button
                        type="button"
                        class="btn btn-ghost"
                        on:click=move |_| {
                            hint_level.update(|lvl| {
                                if *lvl < 3 {
                                    *lvl += 1;
                                } else {
                                    *lvl = 0;
                                }
                            });
                        }
                    >
                        {move || match hint_level.get() {
                            0 => "💡 Hint 1 (Concept)",
                            1 => "💡 Hint 2 (Skeleton)",
                            2 => "💡 Hint 3 (Reveal Solution)",
                            _ => "Hide Hints",
                        }}
                    </button>
                </div>

                <div class="action-group-right">
                    <button
                        type="button"
                        class="btn btn-primary"
                        disabled=move || matches!(run_state.get(), RunState::Running)
                        on:click=move |_| execute_and_check()
                    >
                        {move || if matches!(run_state.get(), RunState::Running) {
                            "⏳ Compiling on Rust 2024..."
                        } else {
                            "▶ Run & Check"
                        }}
                    </button>

                    <Show when=is_passed>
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

            // Progressive Hints Drawer (Zero Penalty)
            <Show when=move || { hint_level.get() > 0 }>
                <div class="hints-drawer">
                    <div class="hints-drawer-header">
                        <span>"Progressive Hints (zero XP penalty)"</span>
                        <button
                            type="button"
                            class="btn-link"
                            on:click=move |_| hint_level.set(0)
                        >
                            "Close"
                        </button>
                    </div>
                    <div class="hint-step">
                        <strong>"1. Concept Reminder: "</strong>
                        <span>{hints[0]}</span>
                    </div>
                    <Show when=move || { hint_level.get() >= 2 }>
                        <div class="hint-step">
                            <strong>"2. Syntax Skeleton:"</strong>
                            <pre class="code-preview"><code>{hints[1]}</code></pre>
                        </div>
                    </Show>
                    <Show when=move || { hint_level.get() >= 3 }>
                        <div class="hint-step">
                            <div class="hint-solution-header">
                                <strong>"3. Reference Solution: "</strong>
                                <button
                                    type="button"
                                    class="btn btn-ghost btn-sm"
                                    on:click=move |_| code.set(solution.to_string())
                                >
                                    "Load Solution into Editor"
                                </button>
                            </div>
                            <p class="hint-note">{hints[2]}</p>
                            <pre class="code-preview"><code>
                                {tokenize_rust(solution).into_iter().map(|t| view! {
                                    <span class=t.kind.css_class()>{t.text}</span>
                                }).collect_view()}
                            </code></pre>
                        </div>
                    </Show>
                </div>
            </Show>

            // Output Console & Grading Feedback
            {move || match run_state.get() {
                RunState::Idle => view! { <div></div> }.into_any(),
                RunState::Running => view! {
                    <div class="console-box console-loading">
                        <div class="console-header">"Compiler Console (play.rust-lang.org • Rust 2024)"</div>
                        <div class="console-body">"Sending code to play.rust-lang.org/execute (stable, debug, edition 2024)..."</div>
                    </div>
                }.into_any(),
                RunState::Graded(res) => {
                    let has_stdout = !res.stdout.is_empty();
                    let has_stderr = !res.stderr.is_empty();
                    let stdout = res.stdout;
                    let stderr = res.stderr;
                    view! {
                        <div class="playground-result">
                            <div class=if res.passed { "feedback-banner feedback-correct" } else { "feedback-banner feedback-wrong" }>
                                <div class="feedback-title">
                                    {if res.passed { "✅ Passed on Rust 2024!" } else { "⚠️ Not passing yet — unlimited retries!" }}
                                </div>
                                <p class="feedback-body pre-wrap">{res.summary}</p>
                                {if res.passed {
                                    Some(view! { <p class="feedback-explain">{explanation}</p> })
                                } else {
                                    None
                                }}
                            </div>

                            <div class="console-box">
                                <div class="console-header">
                                    <span>"Compiler & Program Output"</span>
                                    <span class="console-meta">"stable • debug • edition 2024"</span>
                                </div>
                                {has_stdout.then(|| view! {
                                    <div class="console-section">
                                        <div class="console-label console-label-stdout">"stdout"</div>
                                        <pre class="console-pre">{stdout}</pre>
                                    </div>
                                })}
                                {has_stderr.then(|| view! {
                                    <div class="console-section">
                                        <div class="console-label console-label-stderr">"stderr (rustc)"</div>
                                        <pre class="console-pre console-stderr">{stderr}</pre>
                                    </div>
                                })}
                                {(!has_stdout && !has_stderr).then(|| view! {
                                    <div class="console-body muted">"(No output printed)"</div>
                                })}
                            </div>
                        </div>
                    }.into_any()
                },
                RunState::ApiFailed(err) => view! {
                    <div class="fallback-box">
                        <div class="fallback-title">"🌐 Offline / Rate-Limit Fallback"</div>
                        <p class="fallback-msg">{err.message()}</p>
                        <p class="fallback-sub">
                            "You can run your code directly on the official Rust Playground or compare with the reference solution and mark complete."
                        </p>
                        <div class="fallback-actions">
                            <a
                                class="btn btn-primary"
                                href=move || open_in_playground_url(&code.get())
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                "Open in Rust Playground ↗"
                            </a>
                            <button
                                type="button"
                                class="btn btn-ghost"
                                on:click=move |_| show_compare.update(|v| *v = !*v)
                            >
                                {move || if show_compare.get() { "Hide Solution Comparison" } else { "Compare with Solution" }}
                            </button>
                            <button
                                type="button"
                                class="btn btn-success"
                                on:click=move |_| {
                                    if !reported_correct.get() {
                                        reported_correct.set(true);
                                        on_correct.run(());
                                    }
                                    run_state.set(RunState::SelfMarkedComplete);
                                }
                            >
                                "Mark Complete"
                            </button>
                        </div>

                        <Show when=move || show_compare.get()>
                            <div class="compare-grid">
                                <div>
                                    <div class="compare-label">"Your Code"</div>
                                    <pre class="code-preview"><code>{move || code.get()}</code></pre>
                                </div>
                                <div>
                                    <div class="compare-label">"Reference Solution (Rust 2024)"</div>
                                    <pre class="code-preview"><code>
                                        {tokenize_rust(solution).into_iter().map(|t| view! {
                                            <span class=t.kind.css_class()>{t.text}</span>
                                        }).collect_view()}
                                    </code></pre>
                                </div>
                            </div>
                        </Show>
                    </div>
                }.into_any(),
                RunState::SelfMarkedComplete => view! {
                    <div class="feedback-banner feedback-correct">
                        <div class="feedback-title">"✅ Marked Complete (Offline Fallback)"</div>
                        <p class="feedback-body">{explanation}</p>
                    </div>
                }.into_any(),
            }}
        </div>
    }
}

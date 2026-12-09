use crate::components::rust_editor::RustCodeEditor;
use crate::playground_api::{
    execute_rust_2024, open_in_playground_url, ExecutionError, PlaygroundResponse,
};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

const PRESETS: &[(&str, &str)] = &[
    (
        "Hello Rust 2024",
        r#"fn main() {
    let language = "Rust";
    let edition = 2024;
    println!("Hello from {language} Edition {edition}!");
}
"#,
    ),
    (
        "Ownership & Borrowing",
        r#"fn shout(text: &mut String) {
    text.push_str("!!!");
}

fn main() {
    let mut greeting = String::from("Ferris says hi");
    shout(&mut greeting);
    println!("{greeting}");
}
"#,
    ),
    (
        "Match & Option",
        r#"fn describe_score(score: Option<u32>) -> &'static str {
    match score {
        Some(90..=100) => "Rustacean Master",
        Some(50..=89) => "Solid Progress",
        Some(_) => "Keep Practicing",
        None => "No score yet",
    }
}

fn main() {
    println!("{}", describe_score(Some(95)));
    println!("{}", describe_score(None));
}
"#,
    ),
    (
        "Vectors & Loops",
        r#"fn main() {
    let mut nums = vec![2, 4, 6];
    nums.push(8);

    let mut sum = 0;
    for n in &nums {
        sum += n;
    }
    println!("nums = {nums:?}, sum = {sum}");
}
"#,
    ),
];

#[derive(Clone, Debug, PartialEq)]
enum SandboxStatus {
    Idle,
    Running,
    Output(PlaygroundResponse),
    Error(ExecutionError),
}

#[component]
pub fn PlaygroundView() -> impl IntoView {
    let code = RwSignal::new(PRESETS[0].1.to_string());
    let status = RwSignal::new(SandboxStatus::Idle);

    let run_code = move || {
        if matches!(status.get(), SandboxStatus::Running) {
            return;
        }
        let src = code.get();
        status.set(SandboxStatus::Running);
        spawn_local(async move {
            match execute_rust_2024(src, false).await {
                Ok(resp) => status.set(SandboxStatus::Output(resp)),
                Err(err) => status.set(SandboxStatus::Error(err)),
            }
        });
    };

    view! {
        <div class="page-container playground-page">
            <div class="section-header-card">
                <div>
                    <div class="hero-eyebrow">"🦀 Free-Form Sandbox"</div>
                    <h1 class="section-title">"Rust 2024 Playground"</h1>
                    <p class="section-sub">
                        "Experiment freely with Rust Edition 2024 (stable, debug mode). Executes directly from your browser via "
                        <code>"play.rust-lang.org/execute"</code>"."
                    </p>
                </div>
                <div class="sandbox-presets">
                    {PRESETS.iter().map(|&(label, snippet)| {
                        view! {
                            <button
                                type="button"
                                class="btn btn-ghost btn-sm"
                                on:click=move |_| {
                                    code.set(snippet.to_string());
                                    status.set(SandboxStatus::Idle);
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="exercise-card exercise-card-wide">
                <div class="editor-toolbar">
                    <span class="edition-chip">"channel: stable • mode: debug • edition: 2024"</span>
                    <div class="toolbar-actions">
                        <span class="toolbar-hint">"Ctrl/⌘ + Enter to Run"</span>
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
                    on_run_shortcut=Callback::new(move |_| run_code())
                    min_height_px=340
                />

                <div class="exercise-actions">
                    <button
                        type="button"
                        class="btn btn-ghost"
                        on:click=move |_| {
                            code.set(PRESETS[0].1.to_string());
                            status.set(SandboxStatus::Idle);
                        }
                    >
                        "Reset"
                    </button>
                    <button
                        type="button"
                        class="btn btn-primary"
                        disabled=move || matches!(status.get(), SandboxStatus::Running)
                        on:click=move |_| run_code()
                    >
                        {move || if matches!(status.get(), SandboxStatus::Running) {
                            "⏳ Compiling..."
                        } else {
                            "▶ Run Rust 2024"
                        }}
                    </button>
                </div>

                {move || match status.get() {
                    SandboxStatus::Idle => view! {
                        <div class="console-box">
                            <div class="console-header">"Output Console"</div>
                            <div class="console-body muted">"Click \"Run Rust 2024\" (or press Ctrl/⌘ + Enter) to compile and run."</div>
                        </div>
                    }.into_any(),
                    SandboxStatus::Running => view! {
                        <div class="console-box console-loading">
                            <div class="console-header">"Output Console"</div>
                            <div class="console-body">"Running on play.rust-lang.org (stable • debug • edition 2024)..."</div>
                        </div>
                    }.into_any(),
                    SandboxStatus::Output(resp) => {
                        let has_stdout = !resp.stdout.is_empty();
                        let has_stderr = !resp.stderr.is_empty();
                        let stdout = resp.stdout;
                        let stderr = resp.stderr;
                        view! {
                            <div class="console-box">
                                <div class="console-header">
                                    <span>{if resp.success { "✅ Execution Succeeded" } else { "❌ Compilation / Runtime Error" }}</span>
                                    <span class="console-meta">"edition 2024"</span>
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
                                    <div class="console-body muted">"(Program finished with no output)"</div>
                                })}
                            </div>
                        }.into_any()
                    },
                    SandboxStatus::Error(err) => view! {
                        <div class="fallback-box">
                            <div class="fallback-title">"🌐 Offline / Rate-Limit Notice"</div>
                            <p class="fallback-msg">{err.message()}</p>
                            <div class="fallback-actions">
                                <a
                                    class="btn btn-primary"
                                    href=move || open_in_playground_url(&code.get())
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    "Open in Rust Playground ↗"
                                </a>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

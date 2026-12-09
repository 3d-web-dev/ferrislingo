use crate::curriculum::EASY_RUST_PLAYLIST;
use crate::storage::{save_progress, UserProgress};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn trigger_json_download(filename: &str, contents: &str) {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(contents));
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = document.create_element("a")
        && let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>()
    {
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

#[component]
pub fn SettingsView(progress: RwSignal<UserProgress>) -> impl IntoView {
    let import_text = RwSignal::new(String::new());
    let status_msg = RwSignal::new(Option::<(bool, String)>::None);
    let confirm_reset = RwSignal::new(false);

    let export_json = move || progress.get().export_json();

    let on_download = move |_| {
        let json = progress.get().export_json();
        trigger_json_download("ferrislingo-progress.json", &json);
        status_msg.set(Some((
            true,
            "Downloaded ferrislingo-progress.json!".to_string(),
        )));
    };

    let on_copy = move |_| {
        let json = progress.get().export_json();
        if let Some(win) = web_sys::window() {
            let clipboard = win.navigator().clipboard();
            let _ = clipboard.write_text(&json);
            status_msg.set(Some((
                true,
                "Copied progress JSON to clipboard!".to_string(),
            )));
        }
    };

    let on_import = move |_| {
        let raw = import_text.get();
        match UserProgress::import_json(&raw) {
            Ok(parsed) => {
                save_progress(&parsed);
                progress.set(parsed);
                import_text.set(String::new());
                status_msg.set(Some((
                    true,
                    "Progress imported and saved to localStorage!".to_string(),
                )));
            }
            Err(err) => {
                status_msg.set(Some((false, err)));
            }
        }
    };

    let on_file_upload = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };
        let Ok(reader) = web_sys::FileReader::new() else {
            return;
        };
        let reader_clone = reader.clone();
        let onload = wasm_bindgen::closure::Closure::wrap(Box::new(move |_e: web_sys::Event| {
            if let Ok(val) = reader_clone.result()
                && let Some(text) = val.as_string()
            {
                import_text.set(text);
                status_msg.set(Some((
                    true,
                    "Loaded file into import box — click \"Import JSON\" to apply.".to_string(),
                )));
            }
        }) as Box<dyn FnMut(_)>);
        reader.set_onload(Some(onload.as_ref().unchecked_ref()));
        onload.forget();
        let _ = reader.read_as_text(&file);
    };

    view! {
        <div class="page-container settings-page">
            <div class="section-header-card">
                <div>
                    <div class="hero-eyebrow">"💾 100% Client-Side Persistence"</div>
                    <h1 class="section-title">"Settings & Progress Backup"</h1>
                    <p class="section-sub">
                        "Your XP, daily streak, weak spots, and spaced-repetition schedule live in your browser's "
                        <code>"localStorage"</code>
                        ". Export a JSON backup anytime to move between browsers or devices."
                    </p>
                </div>
            </div>

            {move || status_msg.get().map(|(ok, msg)| view! {
                <div class=if ok { "feedback-banner feedback-correct" } else { "feedback-banner feedback-wrong" }>
                    <div class="feedback-body">{msg}</div>
                </div>
            })}

            <div class="settings-grid">
                <section class="panel-card">
                    <h2 class="panel-title">"📤 Export Progress (JSON)"</h2>
                    <p class="muted">
                        "Save a copy of your FerrisLingo progress JSON."
                    </p>
                    <textarea
                        class="json-textarea"
                        readonly
                        prop:value=export_json
                    />
                    <div class="settings-actions">
                        <button type="button" class="btn btn-primary" on:click=on_download>
                            "⬇ Download JSON File"
                        </button>
                        <button type="button" class="btn btn-ghost" on:click=on_copy>
                            "📋 Copy JSON"
                        </button>
                    </div>
                </section>

                <section class="panel-card">
                    <h2 class="panel-title">"📥 Import Progress (JSON)"</h2>
                    <p class="muted">
                        "Paste exported JSON below or select a backup file to restore your streak, XP, and reviews."
                    </p>
                    <label class="file-upload-label">
                        <span>"Choose .json backup file"</span>
                        <input
                            type="file"
                            accept=".json,application/json"
                            on:change=on_file_upload
                        />
                    </label>
                    <textarea
                        class="json-textarea"
                        placeholder="Paste FerrisLingo progress JSON here..."
                        prop:value=move || import_text.get()
                        on:input=move |ev| import_text.set(event_target_value(&ev))
                    />
                    <div class="settings-actions">
                        <button
                            type="button"
                            class="btn btn-primary"
                            disabled=move || import_text.get().trim().is_empty()
                            on:click=on_import
                        >
                            "Import JSON"
                        </button>
                    </div>
                </section>
            </div>

            <section class="panel-card danger-card">
                <h2 class="panel-title">"🧹 Reset Local Progress"</h2>
                <p class="muted">
                    "Clear your local XP, streak, completed lessons, and spaced-repetition state. Export a backup first if you might want it later."
                </p>
                <Show
                    when=move || confirm_reset.get()
                    fallback=move || view! {
                        <button
                            type="button"
                            class="btn btn-danger-outline"
                            on:click=move |_| confirm_reset.set(true)
                        >
                            "Reset All Progress"
                        </button>
                    }
                >
                    <div class="settings-actions">
                        <button
                            type="button"
                            class="btn btn-danger"
                            on:click=move |_| {
                                let fresh = UserProgress::default();
                                save_progress(&fresh);
                                progress.set(fresh);
                                confirm_reset.set(false);
                                status_msg.set(Some((true, "All local progress has been reset.".to_string())));
                            }
                        >
                            "Confirm: Erase Progress"
                        </button>
                        <button
                            type="button"
                            class="btn btn-ghost"
                            on:click=move |_| confirm_reset.set(false)
                        >
                            "Cancel"
                        </button>
                    </div>
                </Show>
            </section>

            <section class="panel-card about-card">
                <h2 class="panel-title">"🦀 About FerrisLingo"</h2>
                <p class="muted">
                    "Built purely in stable Rust (Edition 2024) + Leptos (CSR) + WebAssembly for static GitHub Pages hosting. Curriculum progression inspired by mithradates' "
                    <a href=EASY_RUST_PLAYLIST target="_blank" rel="noopener noreferrer">
                        "Easy Rust / Learn Rust in a Month of Lunches ↗"
                    </a>
                    ". Live code execution powered by "
                    <a href="https://play.rust-lang.org/?version=stable&mode=debug&edition=2024" target="_blank" rel="noopener noreferrer">
                        "The Rust Playground (Edition 2024) ↗"
                    </a>
                    "."
                </p>
            </section>
        </div>
    }
}

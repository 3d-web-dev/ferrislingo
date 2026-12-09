use crate::components::lesson_view::LessonView;
use crate::components::nav::TopNav;
use crate::components::path_view::PathView;
use crate::components::playground_view::PlaygroundView;
use crate::components::review_view::ReviewView;
use crate::components::settings_view::SettingsView;
use crate::storage::load_progress;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Path,
    Lesson(String),
    Review,
    Playground,
    Settings,
}

pub fn parse_hash(hash: &str) -> Route {
    let trimmed = hash.trim_start_matches('#').trim_start_matches('/');
    if trimmed.is_empty() {
        return Route::Path;
    }
    if let Some(rest) = trimmed.strip_prefix("lesson/") {
        let id = rest.trim_matches('/');
        if !id.is_empty() {
            return Route::Lesson(id.to_string());
        }
    }
    match trimmed.trim_matches('/') {
        "review" => Route::Review,
        "playground" => Route::Playground,
        "settings" => Route::Settings,
        _ => Route::Path,
    }
}

fn current_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

pub fn navigate(hash: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash(hash);
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (route, set_route) = signal(parse_hash(&current_hash()));
    let progress = RwSignal::new(load_progress());

    // Listen for hashchange events so browser back/forward & refresh never 404 on GitHub Pages
    if let Some(window) = web_sys::window() {
        let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
            set_route.set(parse_hash(&current_hash()));
        }) as Box<dyn FnMut(_)>);
        let _ = window.add_event_listener_with_callback("hashchange", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    view! {
        <div class="app-shell">
            <TopNav route=route progress=progress />
            <main class="app-main">
                {move || match route.get() {
                    Route::Path => view! { <PathView progress=progress /> }.into_any(),
                    Route::Lesson(id) => view! {
                        <LessonView lesson_id=id progress=progress />
                    }.into_any(),
                    Route::Review => view! { <ReviewView progress=progress /> }.into_any(),
                    Route::Playground => view! { <PlaygroundView /> }.into_any(),
                    Route::Settings => view! { <SettingsView progress=progress /> }.into_any(),
                }}
            </main>
            <footer class="app-footer">
                <span>"🦀 FerrisLingo • Rust Edition 2024 • Pure Rust + WebAssembly • Zero Hearts"</span>
            </footer>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_routes_parse_without_404s() {
        assert_eq!(parse_hash(""), Route::Path);
        assert_eq!(parse_hash("#/"), Route::Path);
        assert_eq!(parse_hash("#/lesson/u1_l1"), Route::Lesson("u1_l1".to_string()));
        assert_eq!(parse_hash("#/review"), Route::Review);
        assert_eq!(parse_hash("#/playground"), Route::Playground);
        assert_eq!(parse_hash("#/settings"), Route::Settings);
        assert_eq!(parse_hash("#/unknown"), Route::Path);
    }
}

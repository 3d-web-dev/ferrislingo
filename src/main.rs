mod app;
mod components;
mod curriculum;
mod playground_api;
mod storage;
mod syntax;

use app::App;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}

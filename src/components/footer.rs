use leptos::prelude::*;

use crate::data::PROFILE;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container">
                <p>
                    "© 2026 " <strong>{PROFILE.name}</strong>
                    " — Dibangun dengan " <strong>"Rust"</strong>
                    ", " <strong>"Leptos"</strong>
                    " & " <strong>"WebAssembly"</strong>
                </p>
            </div>
        </footer>
    }
}

use leptos::prelude::*;

use crate::data::PROFILE;

/// Navbar dengan state menu mobile menggunakan `signal` (mirip `useState` di React)
#[component]
pub fn Navbar() -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);

    let toggle_menu = move |_| {
        set_menu_open.update(|open| *open = !*open);
    };

    let close_menu = move |_| {
        set_menu_open.set(false);
    };

    view! {
        <header class="navbar">
            <div class="container navbar-inner">
                <a href="#top" class="brand">
                    <span>{PROFILE.name}</span>
                    <span class="brand-badge mono">"Rust + WASM"</span>
                </a>

                <nav aria-label="Navigasi utama">
                    <ul class="nav-links">
                        <li><a href="#about">"Tentang"</a></li>
                        <li><a href="#projects">"Proyek"</a></li>
                        <li><a href="#education">"Pendidikan"</a></li>
                        <li><a href="#contact">"Kontak"</a></li>
                    </ul>
                </nav>

                <button
                    type="button"
                    class="menu-btn"
                    on:click=toggle_menu
                    aria-label="Toggle menu"
                >
                    {move || if menu_open.get() { "Tutup" } else { "Menu" }}
                </button>
            </div>

            <div class="mobile-menu" class:open=move || menu_open.get()>
                <a href="#about" on:click=close_menu>"Tentang"</a>
                <a href="#projects" on:click=close_menu>"Proyek"</a>
                <a href="#education" on:click=close_menu>"Pendidikan"</a>
                <a href="#contact" on:click=close_menu>"Kontak"</a>
            </div>
        </header>
    }
}

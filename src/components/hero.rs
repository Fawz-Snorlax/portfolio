use leptos::prelude::*;

use crate::data::PROFILE;

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <section id="top" class="hero">
            <div class="container">
                <div class="hero-pill">
                    <span class="hero-dot"></span>
                    <span>"Sedang belajar Rust & WebAssembly"</span>
                </div>

                <h1 class="hero-title">
                    "Halo, saya "
                    <span class="highlight">{PROFILE.name}</span>
                </h1>

                <p class="hero-role">{PROFILE.role}</p>
                <p class="hero-tagline">{PROFILE.tagline}</p>

                <div class="hero-actions">
                    <a href="#projects" class="btn btn-primary">"Lihat Proyek"</a>
                    <a
                        href=PROFILE.github_url
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn btn-secondary"
                    >
                        "GitHub"
                    </a>
                    <a href="#contact" class="btn btn-secondary">"Hubungi Saya"</a>
                </div>
            </div>
        </section>
    }
}

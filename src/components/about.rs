use leptos::prelude::*;

use crate::data::{SkillCategory, PROFILE};

/// Bagian Tentang & Skill interaktif.
/// Konsep Rust yang dipelajari di sini:
/// - `signal(SkillCategory::Semua)` untuk menyimpan filter aktif
/// - `.iter().filter(...)` untuk menyaring slice berdasarkan enum
/// - `class:active=...` untuk styling reaktif
#[component]
pub fn About() -> impl IntoView {
    let (active_cat, set_active_cat) = signal(SkillCategory::Semua);

    let filtered_skills = move || {
        let current = active_cat.get();
        PROFILE
            .skills
            .iter()
            .filter(move |skill| {
                current == SkillCategory::Semua || skill.category == current
            })
            .cloned()
            .collect::<Vec<_>>()
    };

    view! {
        <section id="about" class="section">
            <div class="container">
                <div class="section-header">
                    <span class="section-kicker mono">"01 / Tentang"</span>
                    <h2 class="section-title">"Tentang Saya & Skill"</h2>
                </div>

                <div class="about-grid">
                    <div class="card">
                        <p class="about-text">{PROFILE.about}</p>
                        <div class="rust-note">
                            <strong>"Kenapa Rust?"</strong>
                            " Logika frontend halaman ini ditulis dalam Rust dengan framework "
                            <code>"Leptos"</code>
                            " dan dikompilasi ke WebAssembly — jadi tidak ada satu baris JavaScript pun yang ditulis manual."
                        </div>
                    </div>

                    <div class="card">
                        <div class="filter-row">
                            {SkillCategory::ALL
                                .into_iter()
                                .map(|category| {
                                    view! {
                                        <button
                                            type="button"
                                            class="filter-btn"
                                            class:active=move || active_cat.get() == category
                                            on:click=move |_| set_active_cat.set(category)
                                        >
                                            {category.label()}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <div class="skills-list">
                            {move || {
                                filtered_skills()
                                    .into_iter()
                                    .map(|skill| {
                                        view! {
                                            <span
                                                class="skill-chip"
                                                class:rust-chip=skill.highlight
                                            >
                                                {skill.name}
                                            </span>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}

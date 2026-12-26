use leptos::prelude::*;

use crate::data::PROFILE;

const TECH_FILTERS: [&str; 4] = ["Semua", "Rust", "TypeScript", "React"];

/// Daftar proyek dengan filter teknologi interaktif.
/// Konsep Rust: `slice::contains`, `Option::map`, dan reactive closure.
#[component]
pub fn Projects() -> impl IntoView {
    let (selected_tech, set_selected_tech) = signal("Semua");

    let visible_projects = move || {
        let filter = selected_tech.get();
        PROFILE
            .projects
            .iter()
            .filter(move |project| filter == "Semua" || project.tech.contains(&filter))
            .cloned()
            .collect::<Vec<_>>()
    };

    view! {
        <section id="projects" class="section">
            <div class="container">
                <div class="section-header">
                    <span class="section-kicker mono">"02 / Proyek"</span>
                    <h2 class="section-title">"Proyek Pilihan"</h2>
                    <p class="section-desc">
                        "Beberapa proyek yang sudah dan sedang saya kerjakan sambil memperdalam Rust & Web Development."
                    </p>
                </div>

                <div class="filter-row">
                    {TECH_FILTERS
                        .into_iter()
                        .map(|tech| {
                            view! {
                                <button
                                    type="button"
                                    class="filter-btn"
                                    class:active=move || selected_tech.get() == tech
                                    on:click=move |_| set_selected_tech.set(tech)
                                >
                                    {tech}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="projects-grid">
                    {move || {
                        visible_projects()
                            .into_iter()
                            .map(|project| {
                                view! {
                                    <article
                                    class="card project-card"
                                    class:featured-card=project.featured
                                    >
                                        <div>
                                            <div class="project-top">
                                                <h3 class="project-title">{project.title}</h3>
                                                {project.featured.then(|| view! { 
                                                    <span class="brand-badge mono">"Unggulan"</span>
                                                })}
                                                </div>
                                            <p class="project-desc">{project.description}</p>
                                        </div>
                                        <div>
                                            <div class="tech-tags">
                                                {project
                                                    .tech
                                                    .iter()
                                                    .map(|tag| {
                                                        view! { <span class="tech-tag mono">{*tag}</span> }
                                                    })
                                                    .collect_view()}
                                            </div>

                                            <div class="project-links">
                                                <a
                                                    href=project.github_url
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                >
                                                    "Kode di GitHub ->"
                                                </a>
                                                {project.demo_url.map(|url| {
                                                    view! {
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                        >
                                                            "Live Demo ->"
                                                        </a>
                                                    }
                                                })}
                                            </div>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>
        </section>
    }
}

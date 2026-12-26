use leptos::prelude::*;

use crate::data::PROFILE;

#[component]
pub fn EducationSection() -> impl IntoView {
    view! {
        <section id="education" class="section">
            <div class="container">
                <div class="section-header">
                    <span class="section-kicker mono">"03 / Pendidikan"</span>
                    <h2 class="section-title">"Riwayat Pendidikan"</h2>
                </div>

                <div class="edu-list">
                    {PROFILE
                        .education
                        .iter()
                        .map(|edu| {
                            view! {
                                <div class="card">
                                    <div class="edu-top">
                                        <h3 class="edu-school">{edu.school}</h3>
                                        <span class="edu-period mono">{edu.period}</span>
                                    </div>
                                    <p class="edu-major">{edu.major}</p>
                                    <ul class="edu-highlights">
                                        {edu.highlights
                                            .iter()
                                            .map(|item| view! { <li>{*item}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

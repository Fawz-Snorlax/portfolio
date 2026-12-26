use leptos::prelude::*;

use crate::data::PROFILE;

/// Bagian Kontak dengan tombol salin email menggunakan Browser Clipboard API (`web-sys`).
#[component]
pub fn Contact() -> impl IntoView {
    let (copied, set_copied) = signal(false);

    let copy_email = move |_| {
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(PROFILE.email);
            set_copied.set(true);
        }
    };

    let mailto = format!("mailto:{}", PROFILE.email);

    view! {
        <section id="contact" class="section">
            <div class="container">
                <div class="card contact-box">
                    <div>
                        <span class="section-kicker mono">"04 / Kontak"</span>
                        <h2 class="section-title">"Mari Terhubung"</h2>
                        <p class="section-desc">
                            "Terbuka untuk diskusi proyek, belajar bareng Rust/Web, atau kolaborasi tugas."
                        </p>
                    </div>

                    <div class="contact-actions">
                        <a href=mailto class="btn btn-primary">"Kirim Email"</a>
                        <button type="button" class="btn btn-secondary" on:click=copy_email>
                            {move || if copied.get() { "Email Tersalin!" } else { "Salin Email" }}
                        </button>
                        <a
                            href=PROFILE.github_url
                            target="_blank"
                            rel="noopener noreferrer"
                            class="btn btn-secondary"
                        >
                            "GitHub"
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}

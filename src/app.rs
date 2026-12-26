use leptos::prelude::*;

use crate::components::{
    about::About,
    contact::Contact,
    education::EducationSection,
    footer::Footer,
    hero::Hero,
    navbar::Navbar,
    projects::Projects,
};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Navbar />
        <main>
            <Hero />
            <About />
            <Projects />
            <EducationSection />
            <Contact />
        </main>
        <Footer />
    }
}

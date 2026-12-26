// ============================================================
// DATA PORTOFOLIO (Konsep Rust: struct, enum, &'static str)
// ============================================================
// Di Rust, kita mendefinisikan bentuk data secara ketat lewat
// `struct` (mirip `interface` di TypeScript) dan `enum` (untuk
// pilihan kategori yang terbatas dan aman di-cek saat compile).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkillCategory {
    Semua,
    Web,
    Systems,
    Tools,
    Hardware,
}

impl SkillCategory {
    /// Daftar semua tab filter yang ditampilkan di UI
    pub const ALL: [SkillCategory; 5] = [
        SkillCategory::Semua,
        SkillCategory::Web,
        SkillCategory::Systems,
        SkillCategory::Tools,
        SkillCategory::Hardware,
    ];

    /// Label teks untuk tiap varian enum (contoh penggunaan `match`)
    pub fn label(self) -> &'static str {
        match self {
            SkillCategory::Semua => "Semua",
            SkillCategory::Web => "Web",
            SkillCategory::Systems => "Systems & Embedded",
            SkillCategory::Tools => "Database & Tools",
            SkillCategory::Hardware => "Hardware & IoT",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Skill {
    pub name: &'static str,
    pub category: SkillCategory,
    pub highlight: bool,
}

#[derive(Clone, PartialEq)]
pub struct Project {
    pub title: &'static str,
    pub description: &'static str,
    pub tech: &'static [&'static str],
    pub github_url: &'static str,
    pub demo_url: Option<&'static str>,
    pub featured: bool,
}

#[derive(Clone, PartialEq)]
pub struct Education {
    pub school: &'static str,
    pub major: &'static str,
    pub period: &'static str,
    pub highlights: &'static [&'static str],
}

pub struct Profile {
    pub name: &'static str,
    pub role: &'static str,
    pub tagline: &'static str,
    pub about: &'static str,
    pub email: &'static str,
    pub github_url: &'static str,
    pub skills: &'static [Skill],
    pub projects: &'static [Project],
    pub education: &'static [Education],
}

// Edit data portofolio kamu langsung di konstanta PROFILE ini
pub const PROFILE: Profile = Profile {
    name: "Fawaz Hanan",
    role: "Mahasiswa Teknik Informatika",
    tagline: "Membangun aplikasi web yang rapi, cepat, dan mudah digunakan sambil terus belajar Rust & WebAssembly.",
    about: "Saya seorang mahasiswa Teknik Informatika ITERA angkatan 25. Saat ini fokus memperdalam dasar pemrograman web serta mulai mengeksplorasi bahasa Rust untuk membangun aplikasi yang aman dan berkinerja tinggi.",
    email: "fawz0607@gmail.com",
    github_url: "https://github.com/Fawz-Snorlax",
    skills: &[
        Skill { name: "Rust", category: SkillCategory::Systems, highlight: true },
        Skill { name: "Leptos & WASM", category: SkillCategory::Web, highlight: true },
        Skill { name: "TypeScript", category: SkillCategory::Web, highlight: false },
        Skill { name: "React", category: SkillCategory::Web, highlight: false },
        Skill { name: "HTML & CSS", category: SkillCategory::Web, highlight: false },
        Skill { name: "Tailwind CSS", category: SkillCategory::Web, highlight: false },
        Skill { name: "C++", category: SkillCategory::Systems, highlight: false },
        Skill { name: "Java", category: SkillCategory::Systems, highlight: false },
        Skill { name: "ESP-32 & Arduino", category: SkillCategory::Hardware, highlight: false },
        Skill { name: "PLC & Robotics", category: SkillCategory::Hardware, highlight: false },
        Skill { name: "MySQL", category: SkillCategory::Tools, highlight: false },
        Skill { name: "Git & GitHub", category: SkillCategory::Tools, highlight: false },
        Skill { name: "Linux", category: SkillCategory::Tools, highlight: false },
    ],
    projects: &[
        Project {
            title: "Portfolio Rust (WASM)",
            description: "Website portofolio pribadi dengan logika frontend Rust (tanpa JavaScript manual), framework Leptos, WebAssembly, dan CSS untuk belajar pemrograman frontend modern di Rust.",
            tech: &["Rust", "Leptos", "WebAssembly", "CSS"],
            github_url: "https://github.com/Fawz-Snorlax/portfolio",
            demo_url: Some("https://fawz-snorlax.github.io/portfolio/"),
            featured: true,
        },
        Project {
            title: "Website Portofolio (React)",
            description: "Website portofolio pribadi versi sebelumnya yang dibangun menggunakan React, TypeScript, Vite, dan Tailwind CSS.",
            tech: &["React", "TypeScript", "Tailwind CSS"],
            github_url: "https://github.com/Fawz-Snorlax/portfolio",
            demo_url: None,
            featured: false,
        },
        Project {
            title: "Catatan Tugas Kuliah",
            description: "Contoh proyek berikutnya — ganti dengan proyek Rust atau web yang sedang kamu kerjakan.",
            tech: &["Rust", "TypeScript"],
            github_url: "https://github.com/Fawz-Snorlax",
            demo_url: None,
            featured: false,
        },
    ],
    education: &[
        Education {
            school: "Institut Teknologi Sumatera",
            major: "S1 Teknik Informatika",
            period: "2025 - Sekarang",
            highlights: &[
                "Fokus memperdalam pemrograman web (TypeScript, React), Rust, serta C++, Java, dan MySQL",
            ],
        },
        Education {
            school: "SMK 1 Perguruan Cikini",
            major: "Elektronika Industri",
            period: "2022 - 2025",
            highlights: &[
                "Fokus memperdalam Robotics, PLC, ESP-32, Arduino, dan Pneumatik",
            ],
        },
    ],
};

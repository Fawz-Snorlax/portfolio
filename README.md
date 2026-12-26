# Portfolio Rust — Fawaz Hanan

Website portofolio pribadi dengan logika frontend yang ditulis menggunakan **Rust** (tanpa JavaScript manual), framework **Leptos (CSR)**, **WebAssembly (WASM)**, serta **HTML/CSS**, dan dibundle menggunakan **Trunk**.

Live demo: [fawz-snorlax.github.io/portfolio](https://fawz-snorlax.github.io/portfolio/)

## Cara Menjalankan (Development)

```bash
trunk serve --open
```

Server lokal akan berjalan di `http://127.0.0.1:8080` dengan *auto-reload* setiap kali kamu menyimpan file `.rs` atau `.css`.

## Build untuk Produksi

```bash
trunk build --release
```

Hasil file statis siap deploy (HTML + CSS + `.wasm` + JS glue) akan tersimpan di folder `dist/`.

## Peta Belajar Rust dari Proyek Ini

Kalau kamu mau belajar Rust sambil memodifikasi portofolio ini, coba pelajari urut dari file berikut:

1. **`src/data/mod.rs`** — Belajar `struct`, `enum`, `impl`, `match`, `Option<T>`, dan `&'static str`. Coba tambahkan proyek baru atau kategori skill baru di konstanta `PROFILE`.
2. **`src/components/navbar.rs`** — Belajar reactive `signal(false)`, closure `move |_|`, dan conditional class (`class:open=...`).
3. **`src/components/about.rs`** — Belajar memfilter slice pakai `.iter().filter(...)` berdasarkan varian `enum SkillCategory`.
4. **`src/components/projects.rs`** — Belajar `Option::map` (menampilkan link demo hanya kalau `Some(url)`), dan iterator rendering dengan `.collect_view()`.
5. **`src/components/contact.rs`** — Belajar `format!()` dan berinteraksi dengan Web API browser (`web_sys::window().navigator().clipboard()`).
6. **`src/app.rs` & `src/main.rs`** — Melihat sistem modul Rust (`mod`, `use crate::...`) dan entry point `mount_to_body`.

## Ide Latihan Mandiri Berikutnya
- Tambahkan tombol **Dark / Light Mode** dengan `signal` baru di `Navbar` / `App`.
- Tambahkan halaman/komponen **Rust Learning Log** untuk mencatat progres belajar Rust kamu tiap minggu.
- ~~Deploy gratis ke **GitHub Pages** menggunakan GitHub Actions (`trunk build --release --public-url /portfolio/`).~~ *(Sudah aktif via `.github/workflows/deploy.yml`)*

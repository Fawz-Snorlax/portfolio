mod app;
mod components;
mod data;

use app::App;
use leptos::prelude::*;

fn main() {
    // Menampilkan pesan error Rust dengan jelas di console browser (F12)
    console_error_panic_hook::set_once();

    // Merender komponen utama App ke dalam <body> HTML
    mount_to_body(App);
}

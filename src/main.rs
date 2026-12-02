#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod counter;
mod platform;

fn main() {
    let mut backend = platform::create_backend();
    if let Err(err) = backend.run_event_loop() {
        eprintln!("mojimoji error: {err}");
        std::process::exit(1);
    }
}

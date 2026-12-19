// Without this, Windows opens a console window next to the program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    gamesbenched_scanner::run();
}

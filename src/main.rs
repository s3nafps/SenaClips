#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    desktop::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("The desktop UI targets Windows 11. Run cargo test for the media workflow.");
}

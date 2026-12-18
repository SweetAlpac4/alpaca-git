#[path = "../brand.rs"]
mod brand;
#[path = "../config.rs"]
mod config;
#[path = "../http.rs"]
mod http;
#[path = "../workspace/mod.rs"]
mod workspace;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() {
    if let Err(e) = workspace::launch() {
        eprintln!("alpaca-git: {e}");
        std::process::exit(1)
    }
}

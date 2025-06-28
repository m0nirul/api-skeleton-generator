use log::info;
use env_logger;

fn main() {
    env_logger::init();
    info!("Initializing API Skeleton Generator");
    if let Err(e) = api_skeleton_generator::generate_api() {
        eprintln!("Error generating API: {}", e);
    }
}
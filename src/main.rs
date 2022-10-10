use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "api-skeleton-generator")]
#[command(about = "Rapidly generate boilerplate code for RESTful APIs", long_about = None)]
struct Args {
    // CLI arguments will be defined here
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args);
}
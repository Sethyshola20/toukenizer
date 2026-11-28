mod api;
mod artifact;
mod cli;
mod core;
mod decoding;
mod encoding;
mod training;

use cli::commands::{parse_args, run};

#[tokio::main]
async fn main() {
    match parse_args() {
        Ok(cmd) => run(cmd).await,
        Err(err) => eprintln!("{err}"),
    }
}

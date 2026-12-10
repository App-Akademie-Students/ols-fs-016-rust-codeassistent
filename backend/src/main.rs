mod api;
mod assistant;
mod config;
mod context;
mod models;
mod ollama;
mod retrieval;

use std::env;
use std::path::Path;
use std::process::ExitCode;

use tiny_http::Server;

use crate::assistant::Assistant;
use crate::ollama::OllamaClient;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Start fehlgeschlagen: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let env_file = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    let config = config::load(&env_file, |name| env::var(name).ok())?;
    let context_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context");
    let notes = retrieval::load_notes(&context_dir.join("notes"))?;
    let system = context::load_system_message(&context_dir.join("answer-instructions.md"))?;
    let client = OllamaClient::new(&config.ollama_url, &config.ollama_model);

    let addr = config.bind_addr;
    let server = Server::http(&addr).map_err(|e| format!("{addr}: {e}"))?;
    println!("Rust-Codeassistent läuft auf http://{addr}");
    api::serve(&server, &Assistant::new(notes, system, client));
    Ok(())
}

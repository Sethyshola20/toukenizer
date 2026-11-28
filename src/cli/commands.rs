use std::{path::Path, sync::Arc};
use tokio::sync::RwLock;

use crate::{
    api::{AppState, server::start_server},
    artifact::{load::load_tokenizer, save::save_tokenizer},
    core::tokenizer::Tokenizer,
    training::trainer::Trainer,
};

pub enum Command {
    Train {
        input: String,
        vocab_size: Option<usize>,
        output: String,
    },
    Encode {
        artifact: String,
        text: String,
    },
    Decode {
        artifact: String,
        ids: Vec<u32>,
    },
    Serve {
        addr: String,
        artifact: Option<String>,
    },
}

pub fn parse_args() -> Result<Command, String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        let prog = args.first().map(|s| s.as_str()).unwrap_or("tokenizer");
        return Err(format!(
            "Usage:\n  {prog} train <input_file> [vocab_size|auto] <output_file>\n  {prog} serve [addr] [artifact_file]\n  {prog} encode <artifact_file> <text>\n  {prog} decode <artifact_file> <id1,id2,...>"
        ));
    }

    match args[1].as_str() {
        "train" => {
            if args.len() < 4 {
                return Err("Usage: train <input_file> [vocab_size|auto] <output_file>".into());
            }
            let input = args[2].clone();
            if args.len() == 4 {
                let output = args[3].clone();
                Ok(Command::Train { input, vocab_size: None, output })
            } else {
                let vocab_size = if args[3].eq_ignore_ascii_case("auto") {
                    None
                } else {
                    Some(args[3].parse().map_err(|e| format!("Invalid vocab_size (number or 'auto'): {e}"))?)
                };
                let output = args[4].clone();
                Ok(Command::Train { input, vocab_size, output })
            }
        }
        "serve" => {
            let addr = args.get(2).cloned().unwrap_or_else(|| "0.0.0.0:3000".to_string());
            let artifact = args.get(3).cloned();
            Ok(Command::Serve { addr, artifact })
        }
        "encode" => {
            if args.len() < 4 {
                return Err("Usage: encode <artifact_file> <text>".into());
            }
            Ok(Command::Encode {
                artifact: args[2].clone(),
                text: args[3].clone(),
            })
        }
        "decode" => {
            if args.len() < 4 {
                return Err("Usage: decode <artifact_file> <id1,id2,...>".into());
            }
            let ids = args[3]
                .split(',')
                .map(|s| s.trim().parse::<u32>())
                .collect::<Result<Vec<u32>, _>>()
                .map_err(|e| format!("Invalid ids: {e}"))?;
            Ok(Command::Decode {
                artifact: args[2].clone(),
                ids,
            })
        }
        other => Err(format!("Unknown command: '{other}'")),
    }
}

pub async fn run(cmd: Command) {
    match cmd {
        Command::Train { input, vocab_size, output } => {
            println!("Reading training text from '{input}'...");
            let text = match std::fs::read_to_string(&input) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Failed to read '{input}': {e}");
                    return;
                }
            };
            let trainer = match vocab_size {
                Some(size) => {
                    println!("Training tokenizer to target vocab_size {size}...");
                    Trainer::new(size)
                }
                None => {
                    let auto_trainer = Trainer::auto(text.len());
                    println!(
                        "Inferred target vocab_size {} based on text size ({} bytes)...",
                        auto_trainer.vocab_size,
                        text.len()
                    );
                    auto_trainer
                }
            };
            let tokenizer = trainer.train(&text);
            println!(
                "Training complete. Merges: {}, Vocab size: {}",
                tokenizer.merges.len(),
                tokenizer.vocab.len()
            );

            if let Err(e) = save_tokenizer(&tokenizer, Path::new(&output)) {
                eprintln!("Failed to save artifact to '{output}': {e}");
            } else {
                println!("Saved tokenizer artifact to '{output}'");
            }
        }
        Command::Serve { addr, artifact } => {
            let artifact_path = artifact.unwrap_or_else(|| "artifacts/tokenizer.json".to_string());
            let path = Path::new(&artifact_path);

            let tokenizer = if path.exists() {
                println!("Loading tokenizer from '{}'...", path.display());
                match load_tokenizer(path) {
                    Ok(tok) => tok,
                    Err(e) => {
                        eprintln!("Failed to load '{}': {e}", path.display());
                        return;
                    }
                }
            } else {
                println!("No artifact at '{}', initializing with base bytes vocab", path.display());
                Tokenizer::new(crate::core::vocabulary::Vocabulary::base_bytes(), Vec::new())
            };

            let state = AppState {
                tokenizer: Arc::new(RwLock::new(tokenizer)),
            };

            println!("Server listening on http://{addr}");
            if let Err(err) = start_server(&addr, state).await {
                eprintln!("Server error: {err}");
            }
        }
        Command::Encode { artifact, text } => {
            let tokenizer = match load_tokenizer(Path::new(&artifact)) {
                Ok(tok) => tok,
                Err(e) => {
                    eprintln!("Failed to load artifact '{artifact}': {e}");
                    return;
                }
            };
            let ids = tokenizer.encode(&text);
            println!("{ids:?}");
        }
        Command::Decode { artifact, ids } => {
            let tokenizer = match load_tokenizer(Path::new(&artifact)) {
                Ok(tok) => tok,
                Err(e) => {
                    eprintln!("Failed to load artifact '{artifact}': {e}");
                    return;
                }
            };
            match tokenizer.decode(&ids) {
                Ok(text) => println!("{text}"),
                Err(e) => eprintln!("Failed to decode ids: {e}"),
            }
        }
    }
}

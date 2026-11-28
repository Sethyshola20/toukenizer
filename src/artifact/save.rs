use std::{fs::File, io, path::Path};

use crate::core::tokenizer::Tokenizer;

pub fn save_tokenizer(tokenizer: &Tokenizer, path: &Path) -> io::Result<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, tokenizer).map_err(io::Error::other)
}

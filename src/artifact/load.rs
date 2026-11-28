use std::{fs::File, io, path::Path};

use crate::core::tokenizer::Tokenizer;

pub fn load_tokenizer(path: &Path) -> io::Result<Tokenizer> {
    let file = File::open(path)?;
    serde_json::from_reader(file).map_err(io::Error::other)
}

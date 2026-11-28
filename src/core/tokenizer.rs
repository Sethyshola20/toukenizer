use std::string::FromUtf8Error;

use serde::{Deserialize, Serialize};

use crate::{core::{merge::MergeRule, vocabulary::Vocabulary}, decoding::decoder, encoding::encoder};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokenizer {
    pub vocab: Vocabulary,
    pub merges: Vec<MergeRule>,
}

impl Tokenizer {
    pub fn new(vocab: Vocabulary, merges: Vec<MergeRule>) -> Self {
        Self { vocab, merges }
    }

    pub fn encode(&self, text: &str) -> Vec<u32> {
        encoder::encode(text, &self.merges)
    }

    pub fn decode(&self, ids: &[u32]) -> Result<String, FromUtf8Error> {
        decoder::decode(ids, &self.vocab)
    }
}

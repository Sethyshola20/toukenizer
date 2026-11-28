use std::{collections::HashMap, io::Write};

use crate::core::{merge::{self, MergeRule, Pair}, tokenizer::Tokenizer, vocabulary::Vocabulary};

pub struct Trainer {
    pub vocab_size: usize,
}

impl Trainer {
    pub fn new(vocab_size: usize) -> Self {
        Self { vocab_size }
    }

    /// Automatically infers an optimal target vocabulary size based on text size (in bytes).
    pub fn auto(text_len_bytes: usize) -> Self {
        let merges = match text_len_bytes {
            0..=1_000 => 50,
            1_001..=10_000 => 150,
            10_001..=100_000 => 400,
            100_001..=1_000_000 => 800,
            1_001..=5_000_000 => 1_500,
            5_000_001..=20_000_000 => 4_000,
            _ => 10_000,
        };
        Self {
            vocab_size: 256 + merges,
        }
    }

    pub fn train(&self, text: &str) -> Tokenizer {
        // transform the slice of text into a vector of bytes
        // decide how many merges we do
        // init our vocab, which is the first 256 bytes
        let mut vocab = Vocabulary::base_bytes();
        let mut merges = Vec::new();

        let mut sequence: Vec<u32> = text.as_bytes().iter().map(|&b| u32::from(b)).collect();
        let total_merges = self.vocab_size.saturating_sub(256);

        while vocab.len() < self.vocab_size {
            let counts = count_pairs(&sequence);
            let best_pair = match most_frequent_pair(&counts) {
                Some(pair) if counts.get(&pair).copied().unwrap_or(0) >= 2 => pair,
                _ => break,
            };
            let mut new_bytes = Vec::new();
            new_bytes.extend_from_slice(vocab.get_bytes(best_pair.0).unwrap());
            new_bytes.extend_from_slice(vocab.get_bytes(best_pair.1).unwrap());
            let new_id = vocab.add_token(new_bytes);
            merges.push(MergeRule { pair: best_pair, new_id });

            sequence = merge::replace_pair(&sequence, (best_pair.0, best_pair.1), new_id);

            let current_merge = merges.len();
            if current_merge % 50 == 0 || current_merge == total_merges {
                print!(
                    "\rMerge {}/{} ({:.1}%) - sequence len: {}",
                    current_merge,
                    total_merges,
                    (current_merge as f64 / total_merges as f64) * 100.0,
                    sequence.len()
                );
                let _ = std::io::stdout().flush();
            }
        }

        if !merges.is_empty() {
            println!();
        }

        Tokenizer { vocab, merges }
    }
}

fn count_pairs(ids: &[u32]) -> HashMap<Pair, usize> {
    let mut counts: HashMap<Pair, usize> = HashMap::new(); 
    for window in ids.windows(2){
        *counts.entry(Pair(window[0], window[1])).or_insert(0) += 1
    }
    counts
}

fn most_frequent_pair(counts: &HashMap<Pair, usize>) -> Option<Pair> {
    counts.iter().max_by(|a, b| a.1.cmp(&b.1)).map(|(&k, _v)| k)
}

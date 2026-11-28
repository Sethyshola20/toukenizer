use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "VocabHelper", into = "VocabHelper")]
pub struct Vocabulary {
    id_to_token: Vec<Vec<u8>>,
    token_to_id: HashMap<Vec<u8>, u32>,
}

#[derive(Serialize, Deserialize)]
struct VocabHelper {
    tokens: Vec<Vec<u8>>,
}

impl From<VocabHelper> for Vocabulary {
    fn from(helper: VocabHelper) -> Self {
        let mut token_to_id = HashMap::new();
        for (id, bytes) in helper.tokens.iter().enumerate() {
            token_to_id.insert(bytes.clone(), id as u32);
        }
        Self {
            id_to_token: helper.tokens,
            token_to_id,
        }
    }
}

impl From<Vocabulary> for VocabHelper {
    fn from(v: Vocabulary) -> Self {
        VocabHelper {
            tokens: v.id_to_token,
        }
    }
}

impl Vocabulary {
    pub fn new() -> Self {
        Self {
            id_to_token: Vec::new(),
            token_to_id: HashMap::new(),
        }
    }

    pub fn base_bytes() -> Self {
        let mut vocab = Self::new();
        for b in 0..=u8::MAX {
            vocab.add_token(vec![b]);
        }
        vocab
    }

    pub fn add_token(&mut self, bytes: Vec<u8>) -> u32 {
        if let Some(&id) = self.token_to_id.get(&bytes) {
            return id;
        }
        let id = self.id_to_token.len() as u32;
        self.token_to_id.insert(bytes.clone(), id);
        self.id_to_token.push(bytes);
        id
    }

    #[allow(dead_code)]
    pub fn get_id(&self, bytes: &[u8]) -> Option<u32> {
        self.token_to_id.get(bytes).copied()
    }

    pub fn get_bytes(&self, id: u32) -> Option<&[u8]> {
        self.id_to_token.get(id as usize).map(Vec::as_slice)
    }

    pub fn len(&self) -> usize {
        self.id_to_token.len()
    }
}

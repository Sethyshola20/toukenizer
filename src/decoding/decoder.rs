use std::string::FromUtf8Error;

use crate::core::{timer::Timer, vocabulary::Vocabulary};

pub fn decode(ids: &[u32], vocab: &Vocabulary) -> Result<String, FromUtf8Error> {
    let _timer = Timer::start("decode");
    let mut bytes = Vec::new();

    for &id in ids {
        if let Some(token_bytes) = vocab.get_bytes(id) {
            bytes.extend_from_slice(token_bytes);
        }
    }

    String::from_utf8(bytes)
}

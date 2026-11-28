use std::string::FromUtf8Error;

use crate::core::vocabulary::Vocabulary;

pub fn decode(ids: &[u32], vocab: &Vocabulary) -> Result<String, FromUtf8Error> {
   let mut bytes = Vec::new();

    for &id in ids {
        let token_bytes = vocab.get_bytes(id).unwrap();
        bytes.extend_from_slice(token_bytes);
    }

    String::from_utf8(bytes)
}

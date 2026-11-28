use crate::core::merge::{self, MergeRule};

pub fn encode(text: &str, merges: &[MergeRule]) -> Vec<u32> {
    let mut ids:Vec<u32> = text.as_bytes().iter().map(|&byte| u32::from(byte)).collect();
    for rule in merges {
        ids = merge::replace_pair(ids.as_slice(), (rule.pair.0, rule.pair.1), rule.new_id);
    }
    ids
}

use crate::{
    core::{merge::{self, MergeRule}, timer::Timer},
    pre_tokenizer::pretokenizer,
};

pub fn encode(text: &str, merges: &[MergeRule]) -> Vec<u32> {
    let _timer = Timer::start("encode");
    let chunks = pretokenizer::pretouk(text);
    let mut all_ids = Vec::new();

    for chunk in chunks {
        let mut ids: Vec<u32> = chunk.as_bytes().iter().map(|&byte| u32::from(byte)).collect();
        for rule in merges {
            ids = merge::replace_pair(ids.as_slice(), (rule.pair.0, rule.pair.1), rule.new_id);
        }
        all_ids.extend(ids);
    }

    all_ids
}

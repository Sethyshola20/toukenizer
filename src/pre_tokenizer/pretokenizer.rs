use std::sync::LazyLock;
use regex::Regex;

use crate::core::timer::Timer;

static RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"'s|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+").unwrap()
});

pub fn pretouk(text: &str) -> Vec<&str> {
    let _timer = Timer::start("pre_tokenization");
    RE.find_iter(text).map(|m| m.as_str()).collect()
}

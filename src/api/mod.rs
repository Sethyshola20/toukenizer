pub mod routes;
pub mod server;

use std::sync::Arc;
use tokio::sync::RwLock;
use crate::core::tokenizer::Tokenizer;

#[derive(Clone)]
pub struct AppState {
    pub tokenizer: Arc<RwLock<Tokenizer>>,
}


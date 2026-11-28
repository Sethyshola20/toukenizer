use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::api::AppState;

#[derive(Deserialize)]
pub struct TrainRequest {
    pub text: String,
    pub vocab_size: Option<usize>,
}

#[derive(Serialize)]
pub struct TrainResponse {
    pub vocab_size: usize,
}

#[derive(Deserialize)]
pub struct EncodeRequest {
    pub text: String,
}

#[derive(Serialize)]
pub struct EncodeResponse {
    pub ids: Vec<u32>,
}

#[derive(Deserialize)]
pub struct DecodeRequest {
    pub ids: Vec<u32>,
}

#[derive(Serialize)]
pub struct DecodeResponse {
    pub text: String,
}

pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, self.message).into_response()
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/train", post(train))
        .route("/encode", post(encode))
        .route("/decode", post(decode))
        .with_state(state)
}

async fn health_check() -> &'static str {
    "ok"
}

async fn train(
    State(state): State<AppState>,
    Json(payload): Json<TrainRequest>,
) -> Result<Json<TrainResponse>, ApiError> {
    let _timer = crate::core::timer::Timer::start("HTTP POST /train");
    let trainer = match payload.vocab_size {
        Some(size) => crate::training::trainer::Trainer::new(size),
        None => crate::training::trainer::Trainer::auto(payload.text.len()),
    };
    let new_tokenizer = trainer.train(&payload.text);
    let vocab_size = new_tokenizer.vocab.len();

    let mut lock = state.tokenizer.write().await;
    *lock = new_tokenizer;

    Ok(Json(TrainResponse { vocab_size }))
}

async fn encode(
    State(state): State<AppState>,
    Json(payload): Json<EncodeRequest>,
) -> Result<Json<EncodeResponse>, ApiError> {
    let _timer = crate::core::timer::Timer::start("HTTP POST /encode");
    let lock = state.tokenizer.read().await;
    let ids = lock.encode(&payload.text);
    Ok(Json(EncodeResponse { ids }))
}

async fn decode(
    State(state): State<AppState>,
    Json(payload): Json<DecodeRequest>,
) -> Result<Json<DecodeResponse>, ApiError> {
    let _timer = crate::core::timer::Timer::start("HTTP POST /decode");
    let lock = state.tokenizer.read().await;
    match lock.decode(&payload.ids) {
        Ok(text) => Ok(Json(DecodeResponse { text })),
        Err(err) => Err(ApiError {
            status: StatusCode::BAD_REQUEST,
            message: format!("UTF-8 decode error: {err}"),
        }),
    }
}

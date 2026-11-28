use std::io;

use tokio::net::TcpListener;

use crate::api::{AppState, routes::create_router};

pub async fn start_server(addr: &str, state: AppState) -> io::Result<()> {
    let app = create_router(state);
    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}

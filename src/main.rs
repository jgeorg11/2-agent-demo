mod agents;
mod tools;
use anyhow::Result;
use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{EnvFilter, fmt::format::FmtSpan};

#[derive(Debug, Deserialize)]
struct ProcessRequest {
    prompt: String,
    my_text: String,
}

#[derive(Debug, Serialize)]
struct ProcessResponse {
    arxiv_response: String,
    validation_response: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();

    // structured JSON logs (same as before)
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("info".parse().unwrap())
                .add_directive("rig=info".parse().unwrap()),
        )
        .with_span_events(FmtSpan::CLOSE)
        .json()
        .init();

    // serve HTTP
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([reqwest::header::CONTENT_TYPE])
        .allow_origin(Any);

    let app = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/process", post(process))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("listening on http://0.0.0.0:{port}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn process(Json(body): Json<ProcessRequest>) -> Result<Json<ProcessResponse>, AppError> {
    // Use the request body instead of hard-coded strings
    let arxiv = agents::arxiv_agent(&body.prompt).await?;

    // Keep your validation flow the same, using the arxiv result + my_text
    let prompt2 = format!("Validate the following response: {arxiv}");
    let response = agents::validation_agent(&prompt2, &body.my_text).await?;

    Ok(Json(ProcessResponse {
        arxiv_response: arxiv,
        validation_response: response,
    }))
}

// --- error mapping to JSON ---
struct AppError(anyhow::Error);

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let payload = serde_json::json!({ "error": self.0.to_string() });
        (StatusCode::INTERNAL_SERVER_ERROR, Json(payload)).into_response()
    }
}

async fn shutdown_signal() {
    // Graceful shutdown on Ctrl+C
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}

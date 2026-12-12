use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::{Duration, Instant}};
use tokio::sync::Mutex;

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    last_sent: Arc<Mutex<Option<Instant>>>,
}

#[derive(Deserialize)]
struct SendRequest {
    webhook_url: String,
    message: String,
}

#[derive(Serialize)]
struct ApiResponse {
    ok: bool,
    message: String,
}

async fn home() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn send_webhook(
    State(state): State<AppState>,
    Json(input): Json<SendRequest>,
) -> impl IntoResponse {
    let message = input.message.trim();
    if message.is_empty() {
        return response(StatusCode::BAD_REQUEST, false, "Write a message first.");
    }
    if message.chars().count() > 2000 {
        return response(StatusCode::BAD_REQUEST, false, "Discord messages must be 2,000 characters or fewer.");
    }
    if message.contains("@everyone") || message.contains("@here") {
        return response(StatusCode::BAD_REQUEST, false, "Mass mentions are disabled in this sender.");
    }

    let url = match Url::parse(input.webhook_url.trim()) {
        Ok(url) => url,
        Err(_) => return response(StatusCode::BAD_REQUEST, false, "That webhook URL is not valid."),
    };
    let valid_path = url.path().starts_with("/api/webhooks/")
        && url.path().trim_matches('/').split('/').count() == 4;
    if url.scheme() != "https" || url.host_str() != Some("discord.com")
        || url.port().is_some() || url.username() != "" || url.password().is_some()
        || url.query().is_some() || url.fragment().is_some() || !valid_path
    {
        return response(StatusCode::BAD_REQUEST, false, "Use a standard https://discord.com/api/webhooks/... URL.");
    }

    // One message per click, with a server-side five-second cooldown.
    let mut last_sent = state.last_sent.lock().await;
    if let Some(previous) = *last_sent {
        let elapsed = previous.elapsed();
        if elapsed < Duration::from_secs(5) {
            let wait = 5 - elapsed.as_secs();
            return response(StatusCode::TOO_MANY_REQUESTS, false, &format!("Please wait about {wait} more second(s)."));
        }
    }

    let payload = serde_json::json!({
        "content": message,
        "allowed_mentions": { "parse": [] }
    });

    match state.client.post(url).json(&payload).send().await {
        Ok(result) if result.status().is_success() => {
            *last_sent = Some(Instant::now());
            response(StatusCode::OK, true, "Message sent successfully.")
        }
        Ok(result) => response(StatusCode::BAD_GATEWAY, false, &format!("Discord returned HTTP {}.", result.status())),
        Err(_) => response(StatusCode::BAD_GATEWAY, false, "Could not reach Discord. Check your connection and webhook URL."),
    }
}

fn response(status: StatusCode, ok: bool, message: &str) -> (StatusCode, Json<ApiResponse>) {
    (status, Json(ApiResponse { ok, message: message.to_string() }))
}

#[tokio::main]
async fn main() {
    let state = AppState {
        client: reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(10))
            .build()
            .expect("HTTP client should build"),
        last_sent: Arc::new(Mutex::new(None)),
    };

    let app = Router::new()
        .route("/", get(home))
        .route("/send", post(send_webhook))
        .with_state(state);

    // Localhost only: the webhook sender is not exposed to your network.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Could not bind to 127.0.0.1:3000");
    println!("Webhook Sender is running at http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("Server error");
}

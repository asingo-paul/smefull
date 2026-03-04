use axum::{
    extract::{Json, State},
    http::{StatusCode, Method},
    response::Html,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tower_http::{cors::CorsLayer, services::ServeDir};
use uuid::Uuid;
use sqlx::{SqlitePool, migrate::Migrator, Row};
use std::path::Path;

mod sms;
mod contacts;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub phone: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsMessage {
    pub id: String,
    pub recipients: Vec<String>,
    pub message: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct SendSmsRequest {
    pub recipients: Vec<String>,
    pub message: String,
}

#[derive(Serialize)]
pub struct SendSmsResponse {
    pub success: bool,
    pub message: String,
    pub sent_count: usize,
    pub failed_count: usize,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    // Initialize database
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:bulk_sms.db".to_string());
    let db = SqlitePool::connect(&database_url).await.expect("Failed to connect to database");

    // Run migrations
    let migrator = Migrator::new(Path::new("./migrations")).await.expect("Failed to create migrator");
    migrator.run(&db).await.expect("Failed to run migrations");

    let state = AppState { db };

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_origin(tower_http::cors::Any);

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/api/sms/send", post(send_sms))
        .route("/api/contacts/validate", post(validate_contacts))
        .route("/api/contacts", get(get_contacts))
        .route("/api/contacts", post(add_contact))
        .route("/api/messages", get(get_messages))
        .nest_service("/static", ServeDir::new("static"))
        .layer(cors)
        .with_state(state);

    println!("🚀 Server running on http://localhost:8000");
    
    axum::Server::bind(&"0.0.0.0:8000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn serve_index() -> Html<String> {
    let html = tokio::fs::read_to_string("static/index.html")
        .await
        .unwrap_or_else(|_| "<h1>Error loading page</h1>".to_string());
    Html(html)
}

async fn send_sms(
    State(state): State<AppState>,
    Json(payload): Json<SendSmsRequest>,
) -> Result<Json<SendSmsResponse>, StatusCode> {
    if payload.recipients.is_empty() || payload.message.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let valid_numbers = sms::validate_kenyan_numbers(&payload.recipients);
    let sent_count = valid_numbers.len();
    let failed_count = payload.recipients.len() - sent_count;

    if sent_count == 0 {
        return Ok(Json(SendSmsResponse {
            success: false,
            message: "No valid recipients found".to_string(),
            sent_count: 0,
            failed_count: payload.recipients.len(),
        }));
    }

    // Send SMS via Africa's Talking (simplified for now)
    println!("Sending SMS to {} recipients: {}", valid_numbers.len(), payload.message);
    let success_count = valid_numbers.len();
    let success = success_count > 0;
    let message = format!("SMS sent to {} recipients", sent_count);

    // Store message in database
    let recipients_json = serde_json::to_string(&valid_numbers).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let message_id = Uuid::new_v4().to_string();
    let message_text = payload.message.clone();
    let message_status = if success { "sent" } else { "failed" };

    sqlx::query("INSERT INTO messages (id, recipients, message, status) VALUES (?, ?, ?, ?)")
        .bind(&message_id)
        .bind(&recipients_json)
        .bind(&message_text)
        .bind(&message_status)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SendSmsResponse {
        success,
        message,
        sent_count: if success { sent_count } else { 0 },
        failed_count: if success { failed_count } else { payload.recipients.len() },
    }))
}

async fn validate_contacts(Json(numbers): Json<Vec<String>>) -> Json<serde_json::Value> {
    let valid = sms::validate_kenyan_numbers(&numbers);
    let invalid: Vec<String> = numbers
        .into_iter()
        .filter(|n| !valid.contains(n))
        .collect();

    Json(serde_json::json!({
        "valid": valid,
        "invalid": invalid
    }))
}

async fn get_contacts(State(state): State<AppState>) -> Result<Json<Vec<Contact>>, StatusCode> {
    let contacts = sqlx::query("SELECT id, phone, name FROM contacts ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|row| Contact {
            id: row.get("id"),
            phone: row.get("phone"),
            name: row.get("name"),
        })
        .collect();

    Ok(Json(contacts))
}

async fn add_contact(
    State(state): State<AppState>,
    Json(contact): Json<Contact>,
) -> Result<Json<Contact>, StatusCode> {
    let contact_id = Uuid::new_v4().to_string();
    let contact_phone = contact.phone.clone();
    let contact_name = contact.name.clone();

    sqlx::query("INSERT INTO contacts (id, phone, name) VALUES (?, ?, ?)")
        .bind(&contact_id)
        .bind(&contact_phone)
        .bind(&contact_name)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let new_contact = Contact {
        id: contact_id,
        phone: contact_phone,
        name: contact_name,
    };

    Ok(Json(new_contact))
}

async fn get_messages(State(state): State<AppState>) -> Result<Json<Vec<SmsMessage>>, StatusCode> {
    let messages: Vec<SmsMessage> = sqlx::query("SELECT id, recipients, message, status, created_at FROM messages ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|row| {
            let recipients: Vec<String> = serde_json::from_str(&row.get::<String, _>("recipients")).unwrap_or_default();
            SmsMessage {
                id: row.get("id"),
                recipients,
                message: row.get("message"),
                status: row.get("status"),
                created_at: row.get::<String, _>("created_at"),
            }
        })
        .collect();

    Ok(Json(messages))
}
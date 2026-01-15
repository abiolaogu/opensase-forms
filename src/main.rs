//! OpenSASE Forms - Self-hosted Form Builder

use anyhow::Result;
use axum::{extract::{Path, Query, State}, http::StatusCode, routing::{get, post, put, delete}, Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Form {
    pub id: Uuid, pub name: String, pub description: Option<String>, pub slug: String,
    pub fields: serde_json::Value, pub settings: serde_json::Value,
    pub status: String, pub submission_count: i32,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Submission {
    pub id: Uuid, pub form_id: Uuid, pub data: serde_json::Value,
    pub metadata: serde_json::Value, pub created_at: DateTime<Utc>,
}

#[derive(Clone)] pub struct AppState { pub db: sqlx::PgPool }

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry().with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).with(tracing_subscriber::fmt::layer()).init();
    let db = PgPoolOptions::new().max_connections(10).connect(&std::env::var("DATABASE_URL")?).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    let state = AppState { db };

    let app = Router::new()
        .route("/health", get(|| async { Json(serde_json::json!({"status": "healthy", "service": "opensase-forms"})) }))
        .route("/api/v1/forms", get(list_forms).post(create_form))
        .route("/api/v1/forms/:id", get(get_form).put(update_form).delete(delete_form))
        .route("/api/v1/forms/:id/submissions", get(list_submissions))
        .route("/api/v1/forms/:slug/submit", post(submit_form))
        .layer(TraceLayer::new_for_http()).layer(CorsLayer::permissive()).with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8087".to_string());
    tracing::info!("🚀 OpenSASE Forms listening on 0.0.0.0:{}", port);
    axum::serve(tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?, app).await?;
    Ok(())
}

#[derive(Debug, Deserialize)] pub struct ListParams { pub page: Option<u32>, pub per_page: Option<u32> }
#[derive(Debug, Serialize)] pub struct PaginatedResponse<T> { pub data: Vec<T>, pub total: i64, pub page: u32 }

async fn list_forms(State(s): State<AppState>, Query(p): Query<ListParams>) -> Result<Json<PaginatedResponse<Form>>, (StatusCode, String)> {
    let page = p.page.unwrap_or(1).max(1); let per_page = p.per_page.unwrap_or(20).min(100);
    let forms = sqlx::query_as::<_, Form>("SELECT * FROM forms ORDER BY created_at DESC LIMIT $1 OFFSET $2")
        .bind(per_page as i64).bind(((page-1)*per_page) as i64).fetch_all(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM forms").fetch_one(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(PaginatedResponse { data: forms, total: total.0, page }))
}

async fn get_form(State(s): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Form>, (StatusCode, String)> {
    sqlx::query_as::<_, Form>("SELECT * FROM forms WHERE id = $1").bind(id).fetch_optional(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?.map(Json).ok_or((StatusCode::NOT_FOUND, "Not found".to_string()))
}

#[derive(Debug, Deserialize)] pub struct CreateFormRequest { pub name: String, pub description: Option<String>, pub fields: serde_json::Value, pub settings: Option<serde_json::Value> }

async fn create_form(State(s): State<AppState>, Json(r): Json<CreateFormRequest>) -> Result<(StatusCode, Json<Form>), (StatusCode, String)> {
    let slug = format!("{}-{}", r.name.to_lowercase().replace(' ', "-"), &Uuid::new_v4().to_string()[..8]);
    let form = sqlx::query_as::<_, Form>("INSERT INTO forms (id, name, description, slug, fields, settings, status, submission_count, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, 'active', 0, NOW(), NOW()) RETURNING *")
        .bind(Uuid::now_v7()).bind(&r.name).bind(&r.description).bind(&slug).bind(&r.fields).bind(r.settings.unwrap_or(serde_json::json!({})))
        .fetch_one(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(form)))
}

async fn update_form(State(s): State<AppState>, Path(id): Path<Uuid>, Json(r): Json<CreateFormRequest>) -> Result<Json<Form>, (StatusCode, String)> {
    let form = sqlx::query_as::<_, Form>("UPDATE forms SET name = $2, description = $3, fields = $4, updated_at = NOW() WHERE id = $1 RETURNING *")
        .bind(id).bind(&r.name).bind(&r.description).bind(&r.fields)
        .fetch_optional(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?.ok_or((StatusCode::NOT_FOUND, "Not found".to_string()))?;
    Ok(Json(form))
}

async fn delete_form(State(s): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, (StatusCode, String)> {
    sqlx::query("DELETE FROM forms WHERE id = $1").bind(id).execute(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_submissions(State(s): State<AppState>, Path(form_id): Path<Uuid>) -> Result<Json<Vec<Submission>>, (StatusCode, String)> {
    let subs = sqlx::query_as::<_, Submission>("SELECT * FROM submissions WHERE form_id = $1 ORDER BY created_at DESC")
        .bind(form_id).fetch_all(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(subs))
}

async fn submit_form(State(s): State<AppState>, Path(slug): Path<String>, Json(data): Json<serde_json::Value>) -> Result<(StatusCode, Json<Submission>), (StatusCode, String)> {
    let form = sqlx::query_as::<_, Form>("SELECT * FROM forms WHERE slug = $1 AND status = 'active'").bind(&slug)
        .fetch_optional(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?.ok_or((StatusCode::NOT_FOUND, "Form not found".to_string()))?;
    let sub = sqlx::query_as::<_, Submission>("INSERT INTO submissions (id, form_id, data, metadata, created_at) VALUES ($1, $2, $3, '{}', NOW()) RETURNING *")
        .bind(Uuid::now_v7()).bind(form.id).bind(&data).fetch_one(&s.db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    sqlx::query("UPDATE forms SET submission_count = submission_count + 1 WHERE id = $1").bind(form.id).execute(&s.db).await.ok();
    Ok((StatusCode::CREATED, Json(sub)))
}

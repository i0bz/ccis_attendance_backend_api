use crate::db::*;
use axum::{Router, http::{HeaderName, HeaderValue, Method, StatusCode, header}, routing::get};
use tower_http::cors::{AllowOrigin, CorsLayer};


mod db;
mod dto;
mod entities;
mod routes;

#[tokio::main]
async fn main() {
    let cors_layer = CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            HeaderValue::from_static("http://tauri.localhost"),
            HeaderValue::from_static("http://localhost:1420") //development origin, ikkatem ukwa after
        ]))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::PUT
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderName::from_static("x-admin-key")
        ])
        .allow_credentials(true);

    dotenvy::dotenv().ok();
    std::env::var("ADMIN_KEY").expect("ADMIN_KEY not set!");
    let db_url = std::env::var("DB_URL").expect("DB_URL not set!");
    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{server_port}");

    let db_connection = db::connect_to_db(&db_url).await.unwrap();
    let session_layer = set_session_stores(db_connection.clone()).await;

    let application_routes = Router::new()
        .nest("/api/v1/", routes::api_routes(db_connection.clone()))
        .layer(session_layer);

    let health_routes = Router::new()
        .route("/health", get(health_check))
        .route("/health/db", get(db_check));

    let app = Router::new()
        .merge(application_routes)
        .merge(health_routes)
        .with_state(db_connection)
        .layer(cors_layer);

    let listener = tokio::net::TcpListener::bind(&server_address)
        .await
        .unwrap();
    println!("http://{server_address}");

    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

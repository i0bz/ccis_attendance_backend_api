use axum::{Router, http::StatusCode, routing::get};
use sea_orm::DatabaseConnection;
use crate::db::*;

mod db;
mod dto;
mod entities;
mod routes;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    std::env::var("ADMIN_KEY").expect("ADMIN_KEY not set!");
    let db_url = std::env::var("DB_URL").expect("DB_URL not set!");
    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{}", server_port);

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
            .with_state(db_connection);

    let listener = tokio::net::TcpListener::bind(&server_address)
        .await
        .unwrap();
    println!("http://{}", &server_address);

    axum::serve(listener, app).await.unwrap();
}


async fn health_check() -> StatusCode
{
    StatusCode::OK
}



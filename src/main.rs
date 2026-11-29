use axum::Router;
mod db;
mod entities;
mod dto;
mod routes;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DB_URL").expect("DB_URL not set!");
    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{}", server_port);


    let db_connection = db::connect_to_db(&db_url).await.unwrap();
    let app = Router::new()
                .nest("/api/v1/", routes::api_routes())
                .with_state(db_connection);

    let listener = tokio::net::TcpListener::bind(&server_address).await.unwrap();
    println!("http://{}", &server_address);

    axum::serve(listener, app).await.unwrap();

}

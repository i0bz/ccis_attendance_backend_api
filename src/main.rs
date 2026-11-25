use axum::{routing::get, Router};
mod db;
mod entitities;

#[tokio::main]
async fn main() {

    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{}", server_port);

    let app = Router::new().route("/", get(get_test));

    let listener = tokio::net::TcpListener::bind(&server_address).await.unwrap();
    println!("{}", &server_address);

    axum::serve(listener, app).await.unwrap();
}




async fn get_test() -> String
{
    "Test".to_string()
}
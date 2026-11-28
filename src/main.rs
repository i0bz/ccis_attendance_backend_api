use std::str::FromStr;

use axum::{Router, extract::State, routing::get};
use sea_orm::{ActiveModelTrait, ActiveValue::{Set}, DatabaseConnection};
mod db;
mod entities;
use rust_decimal::Decimal;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DB_URL").expect("DB_URL not set!");
    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{}", server_port);

    

    let db_connection = db::connect_to_db(&db_url).await.expect("lol");
    let app = Router::new()
                .route("/", get(get_test))
                .with_state(db_connection);

    let listener = tokio::net::TcpListener::bind(&server_address).await.unwrap();
    println!("{}", &server_address);

    axum::serve(listener, app).await.unwrap();

}


async fn get_test(State(state): State<DatabaseConnection>) -> String
{

    let test = entities::organizations::ActiveModel
    {
        name: Set("Honor Society".into()),
        penalty_multiplier: Set(Decimal::from_str("2.0".into()).expect("Invalid decimal")),
        ..Default::default()
    };

    let _ =  test.insert(&state).await.expect("lol");
    "Test".to_string()
}
use axum::{Json, Router, extract::State, routing::get};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter};

use crate::dto::class_groups;

mod db;
mod entities;
mod dto;




#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("SESSION_DB_URL").expect("DB_URL not set!");
    let server_port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let server_address = format!("0.0.0.0:{}", server_port);

    

    let db_connection = db::connect_to_db(&db_url).await.expect("lol");
    let app = Router::new()
                .route("/", get(get_test))
                .with_state(db_connection);

    let listener = tokio::net::TcpListener::bind(&server_address).await.unwrap();
    println!("http://{}", &server_address);

    axum::serve(listener, app).await.unwrap();

}


async fn get_test(State(state): State<DatabaseConnection>) -> Json<Vec<dto::class_groups::ClassDetailsModel>>
{
    let classes = entities::class_groups::Entity::load().with(entities::students::Entity).all(&state).await.expect("".into());
    let dtos: Vec<dto::class_groups::ClassDetailsModel> = classes.into_iter().map(Into::into).collect();

    Json(dtos)
}
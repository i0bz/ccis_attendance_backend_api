use axum::{
    Json, Router, extract::{OriginalUri, Path, State}, http::StatusCode, routing::{get, post},
};
use sea_orm::{Set, TransactionTrait, entity::prelude::*};
use crate::{dto::{self, CreateClassModel, PostResponse, UpdateClassModel}, entities::class_groups};
use crate::entities;
use super::error::db_err;



pub fn class_routes() -> Router<DatabaseConnection>
{
    Router::new()
    .route("/", get(list_classes).post(create_class))
    .route("/{id}", get(get_class).put(update_class))
    .route("/batch", post(batch_creation))
}

async fn batch_creation()
{

}


async fn list_classes(State(state): State<DatabaseConnection>) -> 
    Result<(StatusCode, Json<Vec<dto::ClassDetailsModel>>), (StatusCode, String)>
{
    let classes = entities::class_groups::Entity::find()
        .all(&state).await
        .map_err(db_err)?;

    let dtos: Vec<dto::class_groups::ClassDetailsModel> = classes
        .into_iter()
        .map(Into::into)
        .collect();

    Ok((StatusCode::OK, Json(dtos)))
}


async fn get_class(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) -> 
    Result<(StatusCode, Json<dto::ClassDetailsModel>), (StatusCode, String)>
{
    let class = class_groups::Entity::find_by_id(id)
        .one(&state).await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Class not found!".into()))?;

    Ok((StatusCode::OK, Json(class.into())))
}


async fn create_class(State(state): State<DatabaseConnection>,
                    OriginalUri(uri): OriginalUri,
                    Json(payload): Json<CreateClassModel>) ->
    Result<(StatusCode, Json<PostResponse>), (StatusCode, String)>
{

    let result = class_groups::ActiveModel 
    {
        department: Set(payload.department),
        section: Set(payload.section),
        year_level: Set(payload.year_level),
        ..Default::default()
    }.insert(&state)
    .await
    .map_err(db_err)?;

    Ok((StatusCode::CREATED, Json(PostResponse { location: format!("{}/{}", uri, result.id) })))
}

async fn update_class(State(state): State<DatabaseConnection>,
                    Path(id): Path<Uuid>,
                    Json(payload): Json<UpdateClassModel>) ->
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin().await.map_err(db_err)?;

    let result = payload.to_active_model(id).update(&transaction).await;

    match result {
        Ok(_) => {
            transaction.commit().await.map_err(db_err)?;
            return Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => {
            return Err((StatusCode::NOT_FOUND, format!("id:{} Not Found!", id)))
        }
        Err(error) => return Err(db_err(error))
    } 
}
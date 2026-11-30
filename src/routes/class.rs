use axum::{
    Json, 
    Router, 
    extract::{OriginalUri, Path, State}, 
    http::StatusCode, 
    routing::{get, post, put},
    middleware
};
use sea_orm::{IntoActiveModel, Set, TransactionTrait, entity::prelude::*};
use crate::{dto::{self, CreateClassModel, PostResponse, UpdateClassModel}, routes::auth::{require_admin, require_admin_or_self}};
use crate::entities;
use super::error::db_err;



pub fn class_routes() -> Router<DatabaseConnection>
{
    let admin_only = Router::new()
        .route("/", get(list_classes).post(create_class))
        .route("/batch", post(batch_creation))
        .route("/{id}", put(update_class).delete(delete_class))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/{id}", get(get_class))
        .route_layer(middleware::from_fn(require_admin_or_self));

    Router::new()
        .merge(admin_only)
        .merge(normal_routes)
}

async fn batch_creation(State(state): State<DatabaseConnection>, Json(payload): Json<Vec<CreateClassModel>>) ->
    Result<StatusCode, (StatusCode, String)>
{
    if payload.is_empty()
    {
        return Ok(StatusCode::CREATED);
    }
    
    let classes: Vec<entities::class_groups::ActiveModel> = payload.into_iter()
        .map(|item| entities::class_groups::ActiveModel
            {
                department: Set(item.department),
                year_level: Set(item.year_level),
                section: Set(item.section),
                ..Default::default()
            }).collect();

    entities::class_groups::Entity::insert_many(classes)
        .exec(&state)
        .await.map_err(db_err)?;

    Ok(StatusCode::CREATED)
}


async fn list_classes(State(state): State<DatabaseConnection>) -> 
    Result<(StatusCode, Json<Vec<dto::ClassDetailsModel>>), (StatusCode, String)>
{
    let classes = entities::class_groups::Entity::find()
        .all(&state)
        .await.map_err(db_err)?;

    let dtos: Vec<dto::class_groups::ClassDetailsModel> = classes
        .into_iter()
        .map(Into::into)
        .collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn delete_class(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) -> 
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin()
        .await
        .map_err(db_err)?;

    if let Some(model) = entities::class_groups::Entity::find_by_id(id)
        .one(&transaction)
        .await.map_err(db_err)?
    {
        let class = model.into_active_model();
        class.delete(&transaction)
            .await.map_err(db_err)?;
    }
    transaction.commit()
        .await.map_err(db_err)?;

    Ok(StatusCode::NO_CONTENT)
}


async fn get_class(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) -> 
    Result<(StatusCode, Json<dto::ClassDetailsModel>), (StatusCode, String)>
{
    let class = entities::class_groups::Entity::find_by_id(id)
        .one(&state)
        .await.map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Class not found!".into()))?;

    Ok((StatusCode::OK, Json(class.into())))
}


async fn create_class(State(state): State<DatabaseConnection>,
                    OriginalUri(uri): OriginalUri,
                    Json(payload): Json<CreateClassModel>) ->
    Result<(StatusCode, Json<PostResponse>), (StatusCode, String)>
{

    let result = entities::class_groups::ActiveModel 
    {
        department: Set(payload.department),
        section: Set(payload.section),
        year_level: Set(payload.year_level),
        ..Default::default()
    }.insert(&state)
    .await.map_err(db_err)?;

    Ok((StatusCode::CREATED, Json(PostResponse { location: format!("{}/{}", uri, result.id) })))
}

async fn update_class(State(state): State<DatabaseConnection>,
                    Path(id): Path<Uuid>,
                    Json(payload): Json<UpdateClassModel>) ->
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin()
        .await.map_err(db_err)?;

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
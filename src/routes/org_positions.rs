use super::auth::require_admin;
use super::error::ErrorResponse;
use crate::entities;
use crate::{dto, dto::*};
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use sea_orm::{IntoActiveModel, Set, TransactionTrait, entity::prelude::*};

pub fn org_position_routes() -> Router<DatabaseConnection> {
    let admin_only = Router::new()
        .route("/", post(create_position))
        .route("/batch", post(batch_creation))
        .route("/{id}", axum::routing::delete(delete_position))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/", get(list_positions))
        .route("/{id}", get(get_position));

    Router::new().merge(admin_only).merge(normal_routes)
}

async fn batch_creation(
    State(state): State<DatabaseConnection>,
    Json(payload): Json<Vec<CreatePositionModel>>,
) -> Result<StatusCode, ErrorResponse> {
    if payload.is_empty() {
        return Ok(StatusCode::CREATED);
    }

    let positions: Vec<entities::org_positions::ActiveModel> = payload
        .into_iter()
        .map(|item| entities::org_positions::ActiveModel {
            name: Set(item.name),
            student_id: Set(item.student_id),
            org_id: Set(item.org_id),
            ..Default::default()
        })
        .collect();

    entities::org_positions::Entity::insert_many(positions)
        .exec(&state)
        .await?;

    Ok(StatusCode::CREATED)
}

async fn list_positions(
    State(state): State<DatabaseConnection>,
) -> Result<(StatusCode, Json<Vec<dto::PositionDetailsModel>>), ErrorResponse> {
    let positions = entities::org_positions::Entity::find().all(&state).await?;

    let dtos: Vec<dto::PositionDetailsModel> = positions.into_iter().map(Into::into).collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn delete_position(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorResponse> {
    let transaction = state.begin().await?;

    if let Some(model) = entities::org_positions::Entity::find_by_id(id)
        .one(&transaction)
        .await?
    {
        let position = model.into_active_model();
        position.delete(&transaction).await?;
    }
    transaction.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn get_position(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<dto::PositionDetailsModel>), ErrorResponse> {
    let position = entities::org_positions::Entity::find_by_id(id)
        .one(&state)
        .await?
        .ok_or_else(|| ErrorResponse::NotFound("Organization position not found!".into()))?;

    Ok((StatusCode::OK, Json(position.into())))
}

async fn create_position(
    State(state): State<DatabaseConnection>,
    OriginalUri(uri): OriginalUri,
    Json(payload): Json<CreatePositionModel>,
) -> Result<(StatusCode, Json<PostResponse>), ErrorResponse> {
    let result = entities::org_positions::ActiveModel {
        name: Set(payload.name),
        student_id: Set(payload.student_id),
        org_id: Set(payload.org_id),
        ..Default::default()
    }
    .insert(&state)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(PostResponse {
            location: format!("{}/{}", uri, result.id),
        }),
    ))
}

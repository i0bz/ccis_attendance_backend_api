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

pub fn organization_routes() -> Router<DatabaseConnection> {
    let admin_only = Router::new()
        .route("/", post(create_organization))
        .route("/batch", post(batch_creation))
        .route("/{id}", axum::routing::delete(delete_organization))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/", get(list_organizations))
        .route("/{id}", get(get_organization));

    Router::new().merge(admin_only).merge(normal_routes)
}

async fn batch_creation(
    State(state): State<DatabaseConnection>,
    Json(payload): Json<Vec<CreateOrgModel>>,
) -> Result<StatusCode, ErrorResponse> {
    if payload.is_empty() {
        return Ok(StatusCode::CREATED);
    }

    let organizations: Vec<entities::organizations::ActiveModel> = payload
        .into_iter()
        .map(|item| entities::organizations::ActiveModel {
            name: Set(item.name),
            penalty_multiplier: Set(item.penalty_multiplier),
            ..Default::default()
        })
        .collect();

    entities::organizations::Entity::insert_many(organizations)
        .exec(&state)
        .await?;

    Ok(StatusCode::CREATED)
}

async fn list_organizations(
    State(state): State<DatabaseConnection>,
) -> Result<(StatusCode, Json<Vec<dto::OrgDetailsModel>>), ErrorResponse> {
    let organizations = entities::organizations::Entity::find().all(&state).await?;

    let dtos: Vec<dto::OrgDetailsModel> = organizations.into_iter().map(Into::into).collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn delete_organization(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorResponse> {
    let transaction = state.begin().await?;

    if let Some(model) = entities::organizations::Entity::find_by_id(id)
        .one(&transaction)
        .await?
    {
        let organization = model.into_active_model();
        organization.delete(&transaction).await?;
    }
    transaction.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn get_organization(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<dto::OrgDetailsModel>), ErrorResponse> {
    let organization = entities::organizations::Entity::find_by_id(id)
        .one(&state)
        .await?
        .ok_or_else(|| ErrorResponse::NotFound("Organization not found!".into()))?;

    Ok((StatusCode::OK, Json(organization.into())))
}

async fn create_organization(
    State(state): State<DatabaseConnection>,
    OriginalUri(uri): OriginalUri,
    Json(payload): Json<CreateOrgModel>,
) -> Result<(StatusCode, Json<PostResponse>), ErrorResponse> {
    let result = entities::organizations::ActiveModel {
        name: Set(payload.name),
        penalty_multiplier: Set(payload.penalty_multiplier),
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

use super::auth::*;
use super::error::db_err;
use crate::entities;
use crate::{dto, dto::*};
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, State},
    http::StatusCode,
    middleware,
    routing::get,
};
use sea_orm::{IntoActiveModel, Set, TransactionTrait, entity::prelude::*};

pub fn event_routes() -> Router<DatabaseConnection> {
    Router::new()
        .route("/", get(list_events).post(create_event))
        .route(
            "/{id}",
            get(get_event).put(update_event).delete(delete_event),
        )
        .route_layer(middleware::from_fn(require_admin))
}

async fn list_events(
    State(state): State<DatabaseConnection>,
) -> Result<(StatusCode, Json<Vec<dto::EventDetailsModel>>), (StatusCode, String)> {
    let events = entities::events::Entity::find()
        .all(&state)
        .await
        .map_err(db_err)?;

    let dtos: Vec<dto::EventDetailsModel> = events.into_iter().map(Into::into).collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn delete_event(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let transaction = state.begin().await.map_err(db_err)?;

    if let Some(model) = entities::events::Entity::find_by_id(id)
        .one(&transaction)
        .await
        .map_err(db_err)?
    {
        let event = model.into_active_model();
        event.delete(&transaction).await.map_err(db_err)?;
    }
    transaction.commit().await.map_err(db_err)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn get_event(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<dto::EventDetailsModel>), (StatusCode, String)> {
    let event = entities::events::Entity::find_by_id(id)
        .one(&state)
        .await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Event not found!".into()))?;

    Ok((StatusCode::OK, Json(event.into())))
}

async fn create_event(
    State(state): State<DatabaseConnection>,
    OriginalUri(uri): OriginalUri,
    Json(payload): Json<CreateEventModel>,
) -> Result<(StatusCode, Json<PostResponse>), (StatusCode, String)> {
    let result = entities::events::ActiveModel {
        name: Set(payload.name),
        description: Set(payload.description),
        penalty_per_hr: Set(payload.penalty_per_hr),
        ..Default::default()
    }
    .insert(&state)
    .await
    .map_err(db_err)?;

    Ok((
        StatusCode::CREATED,
        Json(PostResponse {
            location: format!("{}/{}", uri, result.id),
        }),
    ))
}

async fn update_event(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateEventModel>,
) -> Result<StatusCode, (StatusCode, String)> {
    let transaction = state.begin().await.map_err(db_err)?;

    let result = payload.to_active_model(id).update(&transaction).await;

    match result {
        Ok(_) => {
            transaction.commit().await.map_err(db_err)?;
            Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => {
            Err((StatusCode::NOT_FOUND, format!("id:{} Not Found!", id)))
        }
        Err(error) => Err(db_err(error)),
    }
}

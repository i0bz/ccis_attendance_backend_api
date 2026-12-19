use super::auth::*;
use super::error::db_err;
use crate::entities;
use crate::dto::*;
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, Query, State},
    http::StatusCode,
    middleware,
    routing::get,
};
use sea_orm::{
    IntoActiveModel, QueryOrder, QuerySelect, Set, TransactionTrait, entity::prelude::*,
};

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
    Query(query): Query<PaginationQuery>,
) -> Result<(StatusCode, Json<PaginatedResponse<EventDetailsModel>>), (StatusCode, String)> {
    let page = query.page();
    let page_size = query.page_size();
    let id = query
        .id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid event id".to_string()))?;
    let mut select = entities::events::Entity::find();

    if let Some(name) = query.name.as_deref().filter(|name| !name.trim().is_empty()) {
        select = select.filter(entities::events::Column::Name.contains(name.trim().to_owned()));
    }
    if let Some(id) = id {
        select = select.filter(entities::events::Column::Id.eq(id));
    }

    let total_items = select.clone().count(&state).await.map_err(db_err)?;
    let events = select
        .order_by_asc(entities::events::Column::Id)
        .offset(query.offset())
        .limit(u64::from(page_size))
        .all(&state)
        .await
        .map_err(db_err)?;

    let items = events.into_iter().map(Into::into).collect();
    let total_pages = total_items
        .div_ceil(u64::from(page_size))
        .min(u64::from(u32::MAX)) as u32;

    Ok((
        StatusCode::OK,
        Json(PaginatedResponse {
            items,
            total_items,
            page,
            page_size,
            total_pages,
        }),
    ))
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
) -> Result<(StatusCode, Json<EventDetailsModel>), (StatusCode, String)> {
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

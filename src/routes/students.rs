use super::auth::*;
use crate::dto::*;
use crate::entities;
use crate::routes::error::ErrorResponse;
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post, put},
};
use bcrypt::{DEFAULT_COST, hash};
use sea_orm::{
    EntityLoaderTrait, IntoActiveModel, QueryOrder, QuerySelect, Set, TransactionTrait,
    entity::prelude::*,
};
use tokio::task::JoinSet;

pub fn student_routes() -> Router<DatabaseConnection> {
    let admin_only = Router::new()
        .route("/", get(list_students).post(create_student))
        .route("/batch", post(batch_creation))
        .route("/{id}", put(update_student).delete(delete_student))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/{id}", get(get_student))
        .route_layer(middleware::from_fn(require_admin_or_self));

    Router::new().merge(admin_only).merge(normal_routes)
}

async fn batch_creation(
    State(state): State<DatabaseConnection>,
    Json(payload): Json<Vec<CreateStudentModel>>,
) -> Result<StatusCode, ErrorResponse> {
    if payload.is_empty() {
        return Ok(StatusCode::CREATED);
    }
    let mut set = JoinSet::new();

    for item in payload {
        set.spawn_blocking(move || {
            let hashed_password =
                hash(item.password, DEFAULT_COST).map_err(|_| ErrorResponse::InternalError)?;

            Ok::<_, ErrorResponse>(entities::students::ActiveModel {
                id: Set(item.student_info.id),
                name: Set(item.student_info.name),
                class_id: Set(item.class_id),
                password_hash: Set(hashed_password),
            })
        });
    }

    let mut students = Vec::with_capacity(set.len());
    while let Some(res) = set.join_next().await {
        let active_model = res.map_err(|_| ErrorResponse::InternalError)??;
        students.push(active_model);
    }

    entities::students::Entity::insert_many(students)
        .exec(&state)
        .await?;
    Ok(StatusCode::CREATED)
}

async fn delete_student(
    State(state): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<StatusCode, ErrorResponse> {
    let transaction = state.begin().await?;

    if let Some(model) = entities::students::Entity::find_by_id(id)
        .one(&transaction)
        .await?
    {
        let student = model.into_active_model();
        student.delete(&transaction).await?;
    }
    transaction.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn create_student(
    State(state): State<DatabaseConnection>,
    OriginalUri(uri): OriginalUri,
    Json(payload): Json<CreateStudentModel>,
) -> Result<(StatusCode, Json<PostResponse>), ErrorResponse> {
    let hashed_password = tokio::task::spawn_blocking(move || hash(payload.password, DEFAULT_COST))
        .await
        .map_err(|_| ErrorResponse::InternalError)?
        .map_err(|_| ErrorResponse::InternalError)?;

    let model = entities::students::ActiveModel {
        id: Set(payload.student_info.id),
        name: Set(payload.student_info.name),
        password_hash: Set(hashed_password),
        class_id: Set(payload.class_id),
    }
    .insert(&state)
    .await?;

    Ok((
        StatusCode::OK,
        Json(PostResponse {
            location: format!("{}/{}", uri, model.id),
        }),
    ))
}

async fn update_student(
    State(state): State<DatabaseConnection>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStudentModel>,
) -> Result<StatusCode, ErrorResponse> {
    let transaction = state.begin().await?;
    let hashed_password = match payload.password_hash.as_ref() {
        Some(password) => {
            let password = password.to_owned();

            let hashed = tokio::task::spawn_blocking(move || hash(password, DEFAULT_COST))
                .await
                .map_err(|_| ErrorResponse::InternalError)?
                .map_err(|_| ErrorResponse::InternalError)?;

            Some(hashed)
        }
        None => None,
    };

    let result = payload
        .to_active_model(id.clone(), hashed_password)
        .update(&transaction)
        .await;

    match result {
        Ok(_) => {
            transaction.commit().await?;
            Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => Err(ErrorResponse::NotFound(format!("id:{id} Not Found!"))),
        Err(error) => Err(error.into()),
    }
}

async fn list_students(
    State(state): State<DatabaseConnection>,
    Query(query): Query<PaginationQuery>,
) -> Result<(StatusCode, Json<PaginatedResponse<StudentSummaryModel>>), ErrorResponse> {
    let page = query.page();
    let page_size = query.page_size();
    let mut select = entities::students::Entity::find();

    if let Some(name) = query.name.as_deref().filter(|name| !name.trim().is_empty()) {
        select = select.filter(entities::students::Column::Name.contains(name.trim().to_owned()));
    }
    if let Some(id) = query.id.as_deref().filter(|id| !id.trim().is_empty()) {
        select = select.filter(entities::students::Column::Id.eq(id.trim().to_owned()));
    }

    let total_items = select.clone().count(&state).await?;
    let students = select
        .order_by_asc(entities::students::Column::Id)
        .offset(query.offset())
        .limit(u64::from(page_size))
        .all(&state)
        .await?;

    let dtos: Vec<StudentSummaryModel> = students.into_iter().map(Into::into).collect();
    let total_pages = total_items
        .div_ceil(u64::from(page_size))
        .min(u64::from(u32::MAX)) as u32;

    Ok((
        StatusCode::OK,
        Json(PaginatedResponse {
            items: dtos,
            total_items,
            page,
            page_size,
            total_pages,
        }),
    ))
}

async fn get_student(
    State(state): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<StudentDetailsModel>), ErrorResponse> {
    let student = entities::students::Entity::load()
        .with(entities::class_groups::Entity)
        .with((
            entities::org_positions::Entity,
            entities::organizations::Entity,
        ))
        .filter_by_id(id)
        .one(&state)
        .await?
        .ok_or_else(|| ErrorResponse::NotFound("Student not found!".to_string()))?;

    Ok((StatusCode::OK, Json(student.into())))
}

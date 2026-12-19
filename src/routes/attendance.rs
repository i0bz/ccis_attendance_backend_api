use super::auth::*;
use super::error::db_err;
use crate::entities;
use crate::dto::*;
use axum::{
    Extension, Json, Router,
    extract::{OriginalUri, Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post, put},
};
use sea_orm::{
    IntoActiveModel, QueryOrder, QuerySelect, Set, TransactionTrait, entity::prelude::*,
};

pub fn attendance_routes() -> Router<DatabaseConnection> {
    let admin_only = Router::new()
        .route("/", post(create_sheet))
        .route("/{id}", put(update_sheet).delete(delete_sheet))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/", get(list_sheets))
        .route("/{id}", get(get_sheet))
        .route("/{id}/present", get(list_present_students))
        .route("/attend", post(attend));

    Router::new().merge(admin_only).merge(normal_routes)
}

async fn attend(
    State(state): State<DatabaseConnection>,
    Extension(identity): Extension<AuthIdentity>,
    Json(mut payload): Json<CreateAttendanceLogModel>,
) -> Result<StatusCode, (StatusCode, String)> {
    let sheet = entities::attendance_sheets::Entity::find_by_id(payload.attendance_id)
        .one(&state)
        .await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Attendance sheet not found!".into()))?;

    match identity {
        AuthIdentity::Student { id } => {
            payload.student_id = id.clone();

            if !sheet.requires_all {
                let student = entities::students::Entity::find_by_id(&id)
                    .one(&state)
                    .await
                    .map_err(db_err)?
                    .ok_or((StatusCode::NOT_FOUND, "Student not found!".into()))?;

                let requirements = load_requirements(&state, sheet.id).await?;
                if let AttendanceRequirements::Specific {
                    class_groups,
                    organizations,
                } = requirements
                {
                    let class_allowed = class_groups.contains(&student.class_id);
                    let positions = entities::org_positions::Entity::find()
                        .filter(entities::org_positions::Column::StudentId.eq(&id))
                        .all(&state)
                        .await
                        .map_err(db_err)?;
                    let organization_allowed = positions
                        .iter()
                        .any(|position| organizations.contains(&position.org_id));

                    if !class_allowed && !organization_allowed {
                        return Err((
                            StatusCode::FORBIDDEN,
                            "Student is not required for this attendance sheet!".into(),
                        ));
                    }
                }
            }
        }
        AuthIdentity::Admin => {}
    }

    entities::attendance_logs::ActiveModel {
        student_id: Set(payload.student_id),
        attendance_id: Set(payload.attendance_id),
        sent_at: Set(payload.sent_at),
        received_at: Set(payload.received_at),
        ..Default::default()
    }
    .insert(&state)
    .await
    .map_err(db_err)?;

    Ok(StatusCode::CREATED)
}

async fn list_sheets(
    State(state): State<DatabaseConnection>,
    Query(query): Query<PaginationQuery>,
) -> Result<
    (
        StatusCode,
        Json<PaginatedResponse<AttendanceSheetDetailModel>>,
    ),
    (StatusCode, String),
> {
    let page = query.page();
    let page_size = query.page_size();
    let id = query
        .id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                "Invalid attendance sheet id".to_string(),
            )
        })?;
    let mut select = entities::attendance_sheets::Entity::find();

    if let Some(name) = query.name.as_deref().filter(|name| !name.trim().is_empty()) {
        select = select
            .filter(entities::attendance_sheets::Column::Name.contains(name.trim().to_owned()));
    }
    if let Some(id) = id {
        select = select.filter(entities::attendance_sheets::Column::Id.eq(id));
    }

    let total_items = select.clone().count(&state).await.map_err(db_err)?;
    let sheets = select
        .order_by_asc(entities::attendance_sheets::Column::Id)
        .offset(query.offset())
        .limit(u64::from(page_size))
        .all(&state)
        .await
        .map_err(db_err)?;

    let mut items = Vec::with_capacity(sheets.len());
    for sheet in sheets {
        let requirements = if sheet.requires_all {
            AttendanceRequirements::All
        } else {
            load_requirements(&state, sheet.id).await?
        };
        items.push(AttendanceSheetDetailModel::from_model(sheet, requirements));
    }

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

async fn delete_sheet(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let transaction = state.begin().await.map_err(db_err)?;

    if let Some(model) = entities::attendance_sheets::Entity::find_by_id(id)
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

async fn get_sheet(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<AttendanceSheetDetailModel>), (StatusCode, String)> {
    let sheet = entities::attendance_sheets::Entity::find_by_id(id)
        .one(&state)
        .await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Attendance sheet not found!".into()))?;

    let requirements = if sheet.requires_all {
        AttendanceRequirements::All
    } else {
        load_requirements(&state, sheet.id).await?
    };

    Ok((
        StatusCode::OK,
        Json(AttendanceSheetDetailModel::from_model(sheet, requirements)),
    ))
}

async fn create_sheet(
    State(state): State<DatabaseConnection>,
    OriginalUri(uri): OriginalUri,
    Json(payload): Json<CreateAttendanceSheetModel>,
) -> Result<(StatusCode, Json<PostResponse>), (StatusCode, String)> {
    let transaction = state.begin().await.map_err(db_err)?;

    let requires_all = payload.requirements.requires_all();
    let requirements = payload.requirements.clone();
    let result = entities::attendance_sheets::ActiveModel {
        name: Set(payload.name),
        event_id: Set(payload.event_id),
        session_duration: Set(payload.session_duration),
        requires_all: Set(requires_all),
        ..Default::default()
    }
    .insert(&transaction)
    .await
    .map_err(db_err)?;

    replace_requirements(&transaction, result.id, &requirements).await?;
    transaction.commit().await.map_err(db_err)?;

    Ok((
        StatusCode::CREATED,
        Json(PostResponse {
            location: format!("{}/{}", uri, result.id),
        }),
    ))
}

async fn update_sheet(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAttendanceSheetModel>,
) -> Result<StatusCode, (StatusCode, String)> {
    let transaction = state.begin().await.map_err(db_err)?;

    let result = payload.to_active_model(id).update(&transaction).await;

    match result {
        Ok(_) => {
            if let Some(requirements) = &payload.requirements {
                replace_requirements(&transaction, id, requirements).await?;
            }
            transaction.commit().await.map_err(db_err)?;
            Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => {
            Err((StatusCode::NOT_FOUND, format!("id:{} Not Found!", id)))
        }
        Err(error) => Err(db_err(error)),
    }
}

async fn load_requirements<C>(
    db: &C,
    sheet_id: Uuid,
) -> Result<AttendanceRequirements, (StatusCode, String)>
where
    C: ConnectionTrait,
{
    let classgroups = entities::required_classgroups::Entity::find()
        .filter(entities::required_classgroups::Column::AttendanceSheetId.eq(sheet_id))
        .all(db)
        .await
        .map_err(db_err)?;

    let organizations = entities::required_organizations::Entity::find()
        .filter(entities::required_organizations::Column::AttendanceSheetId.eq(sheet_id))
        .all(db)
        .await
        .map_err(db_err)?;

    Ok(AttendanceRequirements::Specific {
        class_groups: classgroups
            .into_iter()
            .map(|row| row.class_group_id)
            .collect(),
        organizations: organizations
            .into_iter()
            .map(|row| row.organization_id)
            .collect(),
    })
}

async fn replace_requirements<C>(
    db: &C,
    sheet_id: Uuid,
    requirements: &AttendanceRequirements,
) -> Result<(), (StatusCode, String)>
where
    C: ConnectionTrait,
{
    entities::required_classgroups::Entity::delete_many()
        .filter(entities::required_classgroups::Column::AttendanceSheetId.eq(sheet_id))
        .exec(db)
        .await
        .map_err(db_err)?;
    entities::required_organizations::Entity::delete_many()
        .filter(entities::required_organizations::Column::AttendanceSheetId.eq(sheet_id))
        .exec(db)
        .await
        .map_err(db_err)?;

    if let AttendanceRequirements::Specific {
        class_groups,
        organizations,
    } = requirements
    {
        let classgroup_rows: Vec<_> = class_groups
            .iter()
            .map(
                |class_group_id| entities::required_classgroups::ActiveModel {
                    attendance_sheet_id: Set(sheet_id),
                    class_group_id: Set(*class_group_id),
                },
            )
            .collect();
        if !classgroup_rows.is_empty() {
            entities::required_classgroups::Entity::insert_many(classgroup_rows)
                .exec(db)
                .await
                .map_err(db_err)?;
        }

        let organization_rows: Vec<_> = organizations
            .iter()
            .map(
                |organization_id| entities::required_organizations::ActiveModel {
                    attendance_sheet_id: Set(sheet_id),
                    organization_id: Set(*organization_id),
                },
            )
            .collect();
        if !organization_rows.is_empty() {
            entities::required_organizations::Entity::insert_many(organization_rows)
                .exec(db)
                .await
                .map_err(db_err)?;
        }
    }

    Ok(())
}

async fn list_present_students(
    State(state): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<Vec<StudentSummaryModel>>), (StatusCode, String)> {
    entities::attendance_sheets::Entity::find_by_id(id)
        .one(&state)
        .await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Attendance sheet not found!".into()))?;

    let logs = entities::attendance_logs::Entity::find()
        .filter(entities::attendance_logs::Column::AttendanceId.eq(id))
        .all(&state)
        .await
        .map_err(db_err)?;

    let student_ids: Vec<String> = logs.into_iter().map(|log| log.student_id).collect();

    let students = if student_ids.is_empty() {
        Vec::new()
    } else {
        entities::students::Entity::find()
            .filter(entities::students::Column::Id.is_in(student_ids))
            .all(&state)
            .await
            .map_err(db_err)?
    };

    let dtos: Vec<StudentSummaryModel> = students.into_iter().map(Into::into).collect();

    Ok((StatusCode::OK, Json(dtos)))
}

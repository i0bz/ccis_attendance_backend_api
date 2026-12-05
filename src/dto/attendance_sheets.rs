use crate::entities::attendance_sheets::{ActiveModel, Model};
use sea_orm::Set;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct AttendanceSheetDetailModel {
    pub id: Uuid,
    #[serde(flatten)]
    pub sheet_info: CreateAttendanceSheetModel,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, export_to = "attendance_sheets.ts")]
pub enum AttendanceRequirements {
    All,
    Specific {
        class_groups: Vec<Uuid>,
        organizations: Vec<Uuid>,
    },
}

impl AttendanceRequirements {
    pub fn requires_all(&self) -> bool {
        matches!(self, Self::All)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct CreateAttendanceSheetModel {
    pub name: String,
    pub event_id: Uuid,
    pub session_duration: i32,
    pub requirements: AttendanceRequirements,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts", optional_fields = nullable)]
pub struct UpdateAttendanceSheetModel {
    pub name: Option<String>,
    pub event_id: Option<Uuid>,
    pub session_duration: Option<i32>,
    pub requirements: Option<AttendanceRequirements>,
}

impl AttendanceSheetDetailModel {
    pub fn from_model(model: Model, requirements: AttendanceRequirements) -> Self {
        Self {
            id: model.id,
            sheet_info: CreateAttendanceSheetModel {
                name: model.name,
                event_id: model.event_id,
                session_duration: model.session_duration,
                requirements,
            },
        }
    }
}

impl From<Model> for AttendanceSheetDetailModel {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            sheet_info: CreateAttendanceSheetModel {
                name: model.name,
                event_id: model.event_id,
                session_duration: model.session_duration,
                requirements: if model.requires_all {
                    AttendanceRequirements::All
                } else {
                    AttendanceRequirements::Specific {
                        class_groups: Vec::new(),
                        organizations: Vec::new(),
                    }
                },
            },
        }
    }
}

impl UpdateAttendanceSheetModel {
    pub fn to_active_model(&self, id: Uuid) -> ActiveModel {
        let mut model = ActiveModel {
            id: Set(id),
            ..Default::default()
        };

        if let Some(name) = &self.name {
            model.name = Set(name.clone());
        }
        if let Some(event_id) = self.event_id {
            model.event_id = Set(event_id);
        }
        if let Some(session_duration) = self.session_duration {
            model.session_duration = Set(session_duration);
        }
        if let Some(requirements) = &self.requirements {
            model.requires_all = Set(requirements.requires_all());
        }
        model
    }
}

use crate::entities::org_positions::Model;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "organizations.ts")]
pub struct PositionDetailsModel {
    pub id: Uuid,
    #[serde(flatten)]
    pub org_info: CreatePositionModel,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "organizations.ts")]
pub struct CreatePositionModel {
    pub name: String,
    pub student_id: String,
    pub org_id: Uuid,
}

impl From<Model> for PositionDetailsModel {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            org_info: CreatePositionModel {
                name: model.name,
                student_id: model.student_id,
                org_id: model.org_id,
            },
        }
    }
}

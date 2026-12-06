use super::class_groups::CreateClassModel;
use crate::entities::students::{ActiveModel, Model, ModelEx};
use sea_orm::Set;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "students.ts", optional_fields = nullable)]
pub struct StudentDetailsModel {
    #[serde(flatten)]
    student_info: StudentSummaryModel,
    #[serde(flatten)]
    class_info: CreateClassModel,
    position: Option<PositionInfo>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "students.ts")]
pub struct CreateStudentModel {
    #[serde(flatten)]
    pub student_info: StudentSummaryModel,
    pub password: String,
    pub class_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "students.ts")]
pub struct LoginModel {
    pub id: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "students.ts")]
pub struct StudentSummaryModel {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "students.ts", optional_fields = nullable)]
pub struct UpdateStudentModel {
    pub name: Option<String>,
    pub password_hash: Option<String>,
    pub class_id: Option<Uuid>,
}

impl UpdateStudentModel {
    pub fn to_active_model(&self, id: String, password_hash: Option<String>) -> ActiveModel {
        let mut model = ActiveModel {
            id: Set(id),
            ..Default::default()
        };

        if let Some(name) = &self.name {
            model.name = Set(name.clone());
        }
        if let Some(password_hash) = password_hash {
            model.password_hash = Set(password_hash.clone());
        }
        if let Some(class_id) = self.class_id {
            model.class_id = Set(class_id);
        }

        model
    }
}

#[derive(Debug, Clone, TS, Serialize)]
#[ts(export, export_to = "students.ts")]
pub struct PositionInfo {
    pub position_id: Uuid,
    pub org_name: String,
    pub position_name: String,
}

impl From<Model> for StudentSummaryModel {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}

impl From<ModelEx> for StudentDetailsModel {
    fn from(model: ModelEx) -> Self {
        let class_model = model.class.as_ref();

        let pos = model.position.as_ref().map(|pos| {
            let org_name = pos
                .organization
                .as_ref()
                .map(|o| o.name.clone())
                .unwrap_or_default();

            PositionInfo {
                org_name,
                position_id: pos.id,
                position_name: pos.name.clone(),
            }
        });

        Self {
            student_info: StudentSummaryModel {
                id: model.id,
                name: model.name,
            },
            class_info: CreateClassModel {
                department: class_model
                    .as_ref()
                    .map(|c| c.department.clone())
                    .unwrap_or_default(),
                year_level: class_model
                    .as_ref()
                    .map(|c| c.year_level)
                    .unwrap_or_default(),
                section: class_model
                    .as_ref()
                    .map(|c| c.section.clone())
                    .unwrap_or_default(),
            },
            position: pos,
        }
    }
}

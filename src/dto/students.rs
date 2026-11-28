use serde::{Serialize, Deserialize};
use uuid::Uuid;
use crate::entities::students::{ActiveModel, ModelEx};
use super::class_groups::CreateClassModel;
use ts_rs::TS;
use sea_orm::Set;


#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "students.ts", optional_fields = nullable)]
pub struct StudentDetailsModel
{
    #[serde(flatten)]
    student_info: StudentSummaryModel,
    #[serde(flatten)]
    class_info: CreateClassModel,
    position: Option<PositionInfo>
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "students.ts")]
pub struct CreateStudentModel
{
    #[serde(flatten)]
    pub student_info: StudentSummaryModel,
    pub password_hash: String,
    pub class_id: Uuid
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StudentSummaryModel
{
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "students.ts", optional_fields = nullable)]
pub struct UpdateStudentModel
{
    pub name: Option<String>,
    pub password_hash: Option<String>,
    pub class_id: Option<Uuid>
}

impl UpdateStudentModel
{
    pub fn to_active_model(&self, id: String) -> ActiveModel
    {
        let mut model = ActiveModel {
            id: Set(id),
            ..Default::default()
        };

        if let Some(name) = &self.name
        {
            model.name = Set(name.clone());
        }
        if let Some(password_hash) = &self.password_hash
        {
            model.password_hash = Set(password_hash.clone());
        }
        if let Some(class_id) = self.class_id
        {
            model.class_id = Set(class_id);
        }
        
        model
    }
}

#[derive(Debug, Clone, TS, Serialize)]
#[ts(export, export_to = "students.ts")]
pub struct PositionInfo
{
    pub org_name: String,
    pub position_name: String
}


impl From<ModelEx> for StudentDetailsModel
{
    fn from(model: ModelEx) -> Self {
        let class_model = model.class.as_ref();
        let position_model = model.position.as_ref();
        let org_model = model.position.as_ref().and_then(|pos| pos.organization.as_ref());


        Self { 
            student_info: StudentSummaryModel { 
                id: model.id, 
                name: model.name 
            }, 
            class_info: CreateClassModel { 
                department: class_model.as_ref().map(|c| c.department.clone()).unwrap_or_default(), 
                year_level: class_model.as_ref().map(|c| c.year_level).unwrap_or_default(), 
                section: class_model.as_ref().map(|c| c.section.clone()).unwrap_or_default()
            },
            position: Some(PositionInfo {
                org_name: org_model.as_ref().map(|o| o.name.clone()).unwrap_or_default(),
                position_name: position_model.as_ref().map(|p| p.name.clone()).unwrap_or_default()
            })
        }
    }
}
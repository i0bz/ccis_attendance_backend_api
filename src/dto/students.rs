use serde::{Serialize, Deserialize};
use uuid::Uuid;
use crate::entities::students::ActiveModel;
use super::class_groups::CreateClassModel;
use ts_rs::TS;
use rust_decimal::Decimal;
use sea_orm::Set;


#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "students.ts")]
pub struct StudentDetailsModel
{
    #[serde(flatten)]
    student_info: StudentSummaryModel,
    #[serde(flatten)]
    class_info: CreateClassModel,
    #[ts(type = "string")]
    pub penalties_to_pay: Decimal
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
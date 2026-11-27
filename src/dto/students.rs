use serde::{Serialize, Deserialize};
use uuid::Uuid;
use super::class_groups::CreateClassModel;
use ts_rs::TS;
use rust_decimal::Decimal;


#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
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
#[ts(export)]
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
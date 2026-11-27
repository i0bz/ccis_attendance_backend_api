use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug,Clone, Serialize, TS)]
#[ts(export)]
pub struct ClassDetailsModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub class_info: CreateClassModel,
}

#[derive(Debug,Clone, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CreateClassModel
{
    pub department: String,
    pub year_level: i16,
    pub section: String
}
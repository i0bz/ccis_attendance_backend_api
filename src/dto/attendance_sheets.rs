use chrono::FixedOffset;
use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use sea_orm::Set;
use crate::entities::attendance_sheets::ActiveModel;


#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct AttendanceSheetDetailModel
{
    pub id: Uuid,
    pub event_name: String,
    #[serde(flatten)]
    pub sheet_info: CreateAttendanceSheetModel
}


#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct CreateAttendanceSheetModel
{
    pub name: String,
    pub event_id: Uuid,
    pub time_in: chrono::DateTime<FixedOffset>,
    pub time_out: chrono::DateTime<FixedOffset>,
    pub no_timeout_flag: bool
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts", optional_fields = nullable)]
pub struct UpdateAttendanceSheetModel
{
    pub name: Option<String>,
    pub event_id: Option<Uuid>,
    pub time_in: Option<chrono::DateTime<FixedOffset>>,
    pub time_out: Option<chrono::DateTime<FixedOffset>>,
    pub no_timeout_flag: Option<bool>
}

impl UpdateAttendanceSheetModel {
    
    pub fn to_active_model(&self, id: Uuid) -> ActiveModel
    {
        let mut model = ActiveModel {
            id: Set(id),
            ..Default::default()
        };

        if let Some(name) = &self.name
        {
            model.name = Set(name.clone());
        }
        if let Some(event_id) = self.event_id
        {
            model.event_id = Set(event_id);
        }
        if let Some(time_in) = self.time_in
        {
            model.time_in = Set(time_in);
        }
        if let Some(time_out) = self.time_out
        {
            model.time_out = Set(time_out);
        }
        if let Some(no_timeout_flag) = self.no_timeout_flag 
        {
            model.no_timeout_flag = Set(no_timeout_flag);
        }

        model
    }
}

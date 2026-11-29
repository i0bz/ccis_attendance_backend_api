use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use sea_orm::Set;
use crate::entities::attendance_sheets::{ActiveModel, Model};


#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct AttendanceSheetDetailModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub sheet_info: CreateAttendanceSheetModel
}


#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts")]
pub struct CreateAttendanceSheetModel
{
    pub name: String,
    pub event_id: Uuid,
    pub session_duration: i32,
    pub no_timeout_flag: bool
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_sheets.ts", optional_fields = nullable)]
pub struct UpdateAttendanceSheetModel
{
    pub name: Option<String>,
    pub event_id: Option<Uuid>,
    pub session_duration: Option<i32>,
    pub no_timeout_flag: Option<bool>
}

impl From<Model> for AttendanceSheetDetailModel {
    fn from(model: Model) -> Self {
        Self { 
            id: model.id,
            sheet_info: CreateAttendanceSheetModel { 
                name: model.name, 
                event_id: model.event_id, 
                session_duration: model.session_duration, 
                no_timeout_flag: model.no_timeout_flag 
            }
        }
    }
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
        if let Some(session_duration) = self.session_duration
        {
            model.session_duration = Set(session_duration);
        }
        if let Some(no_timeout_flag) = self.no_timeout_flag 
        {
            model.no_timeout_flag = Set(no_timeout_flag);
        }
        model
    }
}

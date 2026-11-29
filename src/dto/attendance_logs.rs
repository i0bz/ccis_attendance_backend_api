use crate::entities::attendance_logs::{ActiveModel, AttendanceMode, Model};
use chrono::FixedOffset;
use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use sea_orm::Set;


#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_logs.ts")]
pub struct AttendanceLogDetailsModel
{
    id: Uuid,
    #[serde(flatten)]
    pub log_info: CreateAttendanceLogModel
}



#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_logs.ts")]
pub struct CreateAttendanceLogModel
{
    pub attendance_id: Uuid,
    pub student_id: String,
    pub mode: AttendanceMode,
    pub received_at: chrono::DateTime<FixedOffset>,
    pub sent_at: chrono::DateTime<FixedOffset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_logs.ts", optional_fields = nullable)]
pub struct UpdateAttendanceLogModel
{
    pub attendance_id: Option<Uuid>,
    pub student_id: Option<String>,
    pub mode: Option<AttendanceMode>
}


impl From<Model> for AttendanceLogDetailsModel
{
    fn from(model: Model) -> Self {
        Self { id: model.id, 
            log_info: CreateAttendanceLogModel { 
                attendance_id: model.attendance_id, 
                student_id: model.student_id, 
                mode: model.mode, 
                received_at: model.received_at, 
                sent_at: model.sent_at 
            } 
        }
    }
}



impl UpdateAttendanceLogModel {
    pub fn to_active_model(&self, id: Uuid) -> ActiveModel
    {
        let mut model = ActiveModel
        {
            id: Set(id),
            ..Default::default()
        };

        if let Some(attendance_id) = self.attendance_id
        {
            model.attendance_id = Set(attendance_id);
        }
        if let Some(student_id) = &self.student_id
        {
            model.student_id = Set(student_id.clone());
        }
        if let Some(mode) = self.mode
        {
            model.mode = Set(mode);
        }
        model
    }
}
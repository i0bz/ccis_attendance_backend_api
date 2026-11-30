use chrono::{FixedOffset, Utc};
use sea_orm::{Set, entity::prelude::{async_trait, *}};
use serde::{Serialize, Deserialize};
use ts_rs::TS;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq ,DeriveEntityModel)]
#[sea_orm(table_name = "attendance_logs")]
pub struct Model
{  
    #[sea_orm(primary_key)]
    pub id: Uuid,
    
    #[sea_orm(unique_key = "log")]
    pub attendance_id: Uuid,
    #[sea_orm(unique_key = "log")]
    pub student_id: String,
    #[sea_orm(unique_key = "log")]
    pub mode: AttendanceMode,

    pub received_at: DateTimeWithTimeZone,
    pub sent_at: DateTimeWithTimeZone,


    #[sea_orm(belongs_to, from = "attendance_id", to = "id", on_delete = "Cascade")]
    pub sheet: BelongsTo<super::attendance_sheets::Entity>,
    #[sea_orm(belongs_to, from = "student_id", to = "id", on_delete = "Cascade")]
    pub student: BelongsTo<super::students::Entity>
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel 
{
    async fn before_save<C>(mut self, _: &C, insert_flag: bool) -> Result<Self, DbErr>
    {
        if !insert_flag 
        {
            return Ok(self)
        } 

        if self.id.is_not_set()
        {
            self.id = Set(Uuid::now_v7());
        }

        if self.sent_at.is_not_set()
        {
            self.sent_at = Set(Utc::now().with_timezone(&FixedOffset::east_opt(8 * 3600).unwrap()));
        }
        
        Ok(self)
    }
}


#[derive(Debug, EnumIter, DeriveActiveEnum, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "attendance_logs.ts")]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AttendanceMode {
    TimeIn,
    TimeOut
}
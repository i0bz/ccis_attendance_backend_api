use sea_orm::{Set, entity::prelude::*};

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq ,DeriveEntityModel)]
#[sea_orm(table_name = "attendance_sheets")]
pub struct Model
{  
    #[sea_orm(primary_key)]
    pub id: Uuid,
    #[sea_orm(unique_key = "sheet")]
    pub name: String,
    #[sea_orm(unique_key = "sheet")]
    pub event_id: Uuid,

    pub time_in: DateTimeWithTimeZone,
    pub time_out: DateTimeWithTimeZone,
    pub no_timeout_flag: bool,

    #[sea_orm(belongs_to, from = "event_id", to = "id", on_delete = "Cascade")]
    pub event: BelongsTo<super::events::Entity>,
    
    #[sea_orm(has_many)]
    pub logs: HasMany<super::attendance_logs::Entity>

}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel 
{
    async fn before_save<C>(mut self, _: &C, insert_flag: bool ) -> Result<Self, DbErr> 
    where C: ConnectionTrait
    {
        if insert_flag && self.id.is_not_set()
        {
            self.id = Set(Uuid::now_v7());
        }

        if let Set(name) = &self.name
        {
            if name.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }

        if let Set(time_in) = &self.time_in && let Set(time_out) = &self.time_out
        {
            if time_in > time_out
            {
                return Err(DbErr::Custom("Logic error, mismatched times".into()));
            }
        }

        Ok(self)
    }
}
use sea_orm::{Set, entity::prelude::*};

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "attendance_sheets")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    #[sea_orm(unique_key = "sheet")]
    pub name: String,
    #[sea_orm(unique_key = "sheet")]
    pub event_id: Uuid,

    pub session_duration: i32,
    pub requires_all: bool,

    #[sea_orm(belongs_to, from = "event_id", to = "id", on_delete = "Cascade")]
    pub event: BelongsTo<super::events::Entity>,
    #[sea_orm(has_many)]
    pub logs: HasMany<super::attendance_logs::Entity>,
    #[sea_orm(has_many, via = "attendance_logs")]
    pub students: HasMany<super::students::Entity>,

    #[sea_orm(has_many)]
    pub required_classgroups: HasMany<super::required_classgroups::Entity>,
    #[sea_orm(has_many)]
    pub required_organizations: HasMany<super::required_organizations::Entity>,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _: &C, insert_flag: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert_flag && self.id.is_not_set() {
            self.id = Set(Uuid::now_v7());
        }

        if let Set(name) = &self.name
            && name.trim().is_empty()
        {
            return Err(DbErr::Custom("Empty string!".into()));
        }

        if let Set(session_duration) = &self.session_duration
            && session_duration < &1_i32
        {
            return Err(DbErr::Custom("Logic error, mismatched times".into()));
        }

        Ok(self)
    }
}

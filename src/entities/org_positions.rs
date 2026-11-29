use sea_orm::{Set, entity::prelude::*};
use uuid::Uuid;


#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "org_positions")]
pub struct Model
{
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub name: String,

    #[sea_orm(unique)]
    pub student_id: String,
    pub org_id: Uuid,

    #[sea_orm(belongs_to, from = "student_id", to = "id", on_delete = "Cascade")]
    pub student: BelongsTo<super::students::Entity>,
    #[sea_orm(belongs_to, from = "org_id", to = "id", on_delete = "Cascade")]
    pub organization: BelongsTo<super::organizations::Entity>
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel
{
    async fn before_save<C>(mut self, _: &C, insert_flag: bool) -> Result<Self, DbErr>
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
        
        if let Set(student_id) = &self.student_id
        {
            if student_id.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }
        
        Ok(self)
    }
}
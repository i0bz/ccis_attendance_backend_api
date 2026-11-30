use sea_orm::{Set, entity::prelude::*};

#[sea_orm::model]
#[derive(Debug, Clone, Eq, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "students")]
pub struct Model
{
    #[sea_orm(primary_key)]
    pub id: String,
    pub name: String,
    pub password_hash: String,

    #[sea_orm(indexed)]
    pub class_id: Uuid,
    #[sea_orm(belongs_to, from = "class_id", to = "id", on_delete = "Cascade")]
    pub class: BelongsTo<super::class_groups::Entity>,

    #[sea_orm(has_one)]
    pub position: HasOne<super::org_positions::Entity>,
    #[sea_orm(has_many)]
    pub logs: HasMany<super::attendance_logs::Entity>
}


#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel 
{
    async fn before_save<C>(mut self, _: &C , _: bool) -> Result<Self, DbErr> 
        where C: ConnectionTrait
    {
        if let Set(id) = &self.id 
        {
            if id.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }
        
        if let Set(name) = &self.name 
        {
            if name.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }

        if let Set(name) = &self.name 
        {
            if name.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }
        Ok(self)
    }
}
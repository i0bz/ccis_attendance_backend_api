use sea_orm::{Set, entity::prelude::*};

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq ,DeriveEntityModel)]
#[sea_orm(table_name = "class_groups")]
pub struct Model
{
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub department: String,
    pub year_level: i16,
    pub section: String,

    #[sea_orm(has_many)]
    pub students: HasMany<super::students::Entity>
}


#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel 
{
    async fn before_save<C>(mut self, _: &C , insert_flag: bool) -> Result<Self, DbErr> 
    where C: ConnectionTrait
    {

        if insert_flag && self.id.is_not_set()
        {
            self.id = Set(Uuid::now_v7());
        }

        if let Set(department) = &self.department 
        {
            if department.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }
        
        if let Set(section) = &self.section 
        {
            if section.trim().is_empty()
            {
                return Err(DbErr::Custom("Empty string!".into()));
            }
        }

        if let Set(year_level) = &self.year_level
        {
            if year_level.is_negative()
            {
                return Err(DbErr::Custom("Invalid positive int value!".into()));
            }
        }

        Ok(self)
    }
}
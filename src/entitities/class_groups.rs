use sea_orm::entity::prelude::{async_trait, *};
use sea_orm::ActiveValue::Set;


#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq ,DeriveEntityModel)]
#[sea_orm(table_name = "class_groups")]
pub struct Model
{
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub department: String,
    pub year_level: i8,
    pub section: String
}


#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel 
{
    async fn before_save<C>(mut self, _: &C , _: bool) -> Result<Self, DbErr> 
    where C: ConnectionTrait
    {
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
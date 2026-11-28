use rust_decimal::Decimal;
use sea_orm::{Set, entity::prelude::*};
use uuid::Uuid;



#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "organizations")]
pub struct Model
{
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub name: String,
    pub penalty_multiplier: Decimal,

    #[sea_orm(has_many)]
    pub positions: HasMany<super::org_positions::Entity>,
    #[sea_orm(has_many, via = "org_positions")]
    pub students: HasMany<super::students::Entity>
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

        if let Set(penalty_multiplier) = self.penalty_multiplier
        {
            if penalty_multiplier < Decimal::ZERO
            {
                return Err(DbErr::Custom("Invalid positive value!".into()));
            }
        }

        Ok(self)
    }
}
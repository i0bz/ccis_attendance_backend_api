use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use sea_orm::Set;
use crate::entities::organizations::{ActiveModel, Model};


#[derive(Debug,Clone, Serialize, TS)]
#[ts(export, export_to = "organizations.ts")]
pub struct OrgDetailsModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub org_info: CreateOrgModel,
}

#[derive(Debug,Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "organizations.ts")]
pub struct CreateOrgModel
{
    pub name: String,
    #[ts(type = "string")]
    pub penalty_multiplier: Decimal
}

#[derive(Debug,Clone, Deserialize, TS)]
#[ts(export, export_to = "organizations.ts", optional_fields = nullable)]
pub struct UpdateOrgModel
{
    pub name: Option<String>,
    #[ts(optional, type = "string | null")]
    pub penalty_multiplier: Option<Decimal>,
}


impl From<Model> for OrgDetailsModel
{
    fn from(model: Model) -> Self {
        Self { 
            id: model.id,
            org_info: CreateOrgModel { 
                name: model.name,
                penalty_multiplier: model.penalty_multiplier
            }
        }
    }
}

impl UpdateOrgModel
{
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
        if let Some(penalty_multiplier) = self.penalty_multiplier 
        {
            model.penalty_multiplier = Set(penalty_multiplier);
        }
        model
    }
}
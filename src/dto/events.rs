use sea_orm::Set;
use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::entities::events::{ActiveModel, Model};

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "events.ts")]
pub struct CreateEventModel
{
    pub name: String,
    pub description: Option<String>,
    #[ts(type = "string")]
    pub penalty_per_hr: Decimal
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "events.ts")]
pub struct EventDetailsModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub event_info: CreateEventModel
}

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "events.ts", optional_fields = nullable)]
pub struct UpdateEventModel
{
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    #[ts(optional, type = "string | null")]
    pub penalty_per_hr: Option<Decimal>
}


impl From<Model> for EventDetailsModel
{
    fn from(model: Model) -> Self {
        Self { 
            id: model.id, 
            event_info: CreateEventModel { 
                name: model.name,
                description: model.description,
                penalty_per_hr: model.penalty_per_hr 
            }
        }
    }
}



impl UpdateEventModel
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
        if let Some(description) = &self.description
        {
            model.description = Set(description.clone());
        }
        if let Some(penalty_per_hr) = self.penalty_per_hr
        {
            model.penalty_per_hr = Set(penalty_per_hr);
        } 

        model
    }
}
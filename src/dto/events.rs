use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use rust_decimal::Decimal;


#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateEventModel
{
    pub name: String,
    #[ts(type = "string")]
    pub penalty_per_hr: Decimal
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EventDetailsModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub event_info: CreateEventModel
}
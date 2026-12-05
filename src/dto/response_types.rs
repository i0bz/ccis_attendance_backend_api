use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, Clone, TS)]
#[ts(export, export_to = "response_types.ts")]
pub struct PostResponse {
    pub location: String,
}

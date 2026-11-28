use serde::{Serialize, Deserialize};
use ts_rs::TS;
use uuid::Uuid;
use sea_orm::Set;
use crate::entities::class_groups::{ActiveModel, ModelEx};


#[derive(Debug,Clone, Serialize, TS)]
#[ts(export, export_to = "class_groups.ts")]
pub struct ClassDetailsModel
{
    pub id: Uuid,
    #[serde(flatten)]
    pub class_info: CreateClassModel,
    pub student_count: usize
}

#[derive(Debug,Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "class_groups.ts")]
pub struct CreateClassModel
{
    pub department: String,
    pub year_level: i16,
    pub section: String
}

#[derive(Debug,Clone, Deserialize, TS)]
#[ts(export, export_to = "class_groups.ts", optional_fields = nullable)]
pub struct UpdateClassModel
{
    pub department: Option<String>,
    pub year_level: Option<i16>,
    pub section: Option<String>
}


impl From<ModelEx> for ClassDetailsModel
{
    fn from(model: ModelEx) -> Self {
        Self { 
            id: model.id,
            class_info: CreateClassModel { 
                department: model.department,
                year_level: model.year_level, 
                section: model.section 
            },
            student_count: model.students.len()
        }
    }
}

impl UpdateClassModel
{
    pub fn to_active_model(&self, id: Uuid) -> ActiveModel
    {
        let mut model = ActiveModel {
            id: Set(id),
            ..Default::default()
        };


        if let Some(department) = &self.department 
        {
            model.department = Set(department.clone());
        }
        if let Some(year_level) = self.year_level 
        {
            model.year_level = Set(year_level);
        }
        if let Some(section) = &self.section  
        {
            model.section = Set(section.clone());
        }

        model
    }
}
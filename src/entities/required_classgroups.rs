use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "required_classgroups")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub attendance_sheet_id: Uuid,
    #[sea_orm(primary_key)]
    pub class_group_id: Uuid,

    #[sea_orm(
        belongs_to,
        from = "attendance_sheet_id",
        to = "id",
        on_delete = "Cascade"
    )]
    pub attendance_sheet: BelongsTo<super::attendance_sheets::Entity>,
    #[sea_orm(belongs_to, from = "class_group_id", to = "id", on_delete = "Cascade")]
    pub class_group: BelongsTo<super::class_groups::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}

use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "required_organizations")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub attendance_sheet_id: Uuid,
    #[sea_orm(primary_key, auto_increment = false)]
    pub organization_id: Uuid,

    #[sea_orm(
        belongs_to,
        from = "attendance_sheet_id",
        to = "id",
        on_delete = "Cascade"
    )]
    pub attendance_sheet: BelongsTo<super::attendance_sheets::Entity>,
    #[sea_orm(belongs_to, from = "organization_id", to = "id", on_delete = "Cascade")]
    pub organization: BelongsTo<super::organizations::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "school_settings")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i16,
    pub school_name: String,
    pub npsn: Option<String>,
    pub accreditation: Option<String>,
    pub address: String,
    pub city: String,
    pub province: String,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub principal_name: Option<String>,
    pub principal_nip: Option<String>,
    pub logo_key: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i32,
    pub geofence_enabled: bool,
    pub check_in_start: Time,
    pub check_in_deadline: Time,
    pub check_out_start: Time,
    pub timezone: String,
    pub working_days: Vec<i16>,
    pub updated_by: Option<Uuid>,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

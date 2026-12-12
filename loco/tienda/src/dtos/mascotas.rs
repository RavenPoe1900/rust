use sea_orm::prelude::DateTimeWithTimeZone;
use ts_rs::TS;

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct MascotaDto {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub especie: String,
    #[ts(type = "number")]
    pub edad: i64,
    #[ts(type = "string")]
    pub created_at: DateTimeWithTimeZone,
    #[ts(type = "string")]
    pub updated_at: DateTimeWithTimeZone,
}

impl From<crate::models::_entities::mascotas::Model> for MascotaDto {
    fn from(m: crate::models::_entities::mascotas::Model) -> Self {
        Self {
            id: m.id,
            nombre: m.nombre,
            especie: m.especie,
            edad: m.edad,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct CreateMascota {
    pub nombre: String,
    pub especie: String,
    #[ts(type = "number")]
    pub edad: i64,
}

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct UpdateMascota {
    pub nombre: String,
    pub especie: String,
    #[ts(type = "number")]
    pub edad: i64,
}

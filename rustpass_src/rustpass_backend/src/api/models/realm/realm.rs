use chrono::NaiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, ToSchema)]
pub struct Realm {
    #[schema(example = 1)]
    pub id: Uuid,

    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: NaiveDateTime,

    #[schema(example = "My Realm")]
    pub name: String,

    #[schema(example = "This is my realm description.")]
    pub description: Option<String>,
}

impl From<crate::domain::models::realm::Realm> for Realm {
    fn from(realm: crate::domain::models::realm::Realm) -> Self {
        Realm {
            id: realm.id,
            created_at: realm.created_at,
            name: realm.name,
            description: realm.description,
        }
    }
}

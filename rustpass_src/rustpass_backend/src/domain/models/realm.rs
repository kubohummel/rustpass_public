use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Realm {
    #[schema(example = 1)]
    pub id: i64,

    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: chrono::NaiveDateTime,

    #[schema(example = "My Realm")]
    pub name: String,

    #[schema(example = "This is my realm description.")]
    pub description: String,
}

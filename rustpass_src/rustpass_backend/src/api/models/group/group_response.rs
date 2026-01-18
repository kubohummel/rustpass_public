use chrono::NaiveDateTime;
use utoipa::ToSchema;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, ToSchema)]
pub struct GroupResponse {
    #[schema(example = 1)]
    pub id: i64,

    #[schema(example = 2)]
    pub realm_id: i64,

    #[schema(example = 3)]
    pub created_by: i64,

    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: NaiveDateTime,

    #[schema(example = "Users")]
    pub name: String,

    #[schema(example = "Regular user group with standard permissions")]
    pub description: String,
}

impl From<crate::domain::models::group::Group> for GroupResponse {
    fn from(group: crate::domain::models::group::Group) -> Self {
        GroupResponse {
            id: group.id,
            realm_id: group.realm_id,
            created_by: group.created_by,
            created_at: group.created_at,
            name: group.name,
            description: group.description,
        }
    }
}

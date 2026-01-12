use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Permission {
    #[schema(example = 1)]
    pub id: i64,

    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2, nullable = true)]
    pub created_by: Option<i64>,


    #[schema(example = "File.Write")]
    pub name: String,

    #[schema(example = "Allows writing to files")]
    pub description: String,
}

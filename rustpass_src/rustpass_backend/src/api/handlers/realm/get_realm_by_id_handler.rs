use crate::api::errors::api_error::ApiError;
use crate::api::models::realm::realm::Realm;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}",
    params(("realm_id" = Uuid, Path, description = "The ID of the realm to retrieve", example = "")),
    responses(
        (status = 200, body = Realm, description = "The realm details"),
        (status = 404, description = "Realm not found")
    ),
    tag = "realm"
)]
#[debug_handler]
pub async fn get_realm_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Realm>, ApiError> {
    let client = state.pool.get().await?;

    let realm = crate::infrastructure::repositories::realm::get_realm(realm_id, &client).await?;

    match realm {
        Some(realm) => Ok(Json(Realm::from(realm))),
        None => Err(ApiError::NotFound(format!(
            "Realm with id {} not found",
            realm_id
        ))),
    }
}

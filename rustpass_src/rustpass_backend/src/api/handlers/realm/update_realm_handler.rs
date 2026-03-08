use crate::api::errors::api_error::ApiError;
use crate::api::models::realm::realm::Realm;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}",
    params(("realm_id" = Uuid, Path, description = "The ID of the realm to update", example = "")),
    request_body(content = CreateRealmDto, description = "The realm data to update", content_type = "application/json"),
    responses(
        (status = 200, description = "The updated realm", body = Realm),
        (status = 404, description = "realm not found"),
        (status = 400, description = "Invalid input data")
    ),
    tag = "realm"
)]
#[debug_handler]
pub async fn update_realm_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
    Json(realm_update_dto): Json<CreateRealmDto>,
) -> Result<Json<Realm>, ApiError> {
    let client = state.pool.get().await?;

    let realm = crate::infrastructure::repositories::realm::update_realm(
        realm_id,
        realm_update_dto,
        &client,
    )
    .await?;

    Ok(Json(Realm::from(realm)))
}

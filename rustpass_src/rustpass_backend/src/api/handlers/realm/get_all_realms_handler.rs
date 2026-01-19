use crate::api::errors::api_error::ApiError;
use crate::api::models::realm::realm::Realm;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/realm/all",
    responses(
        (status = 200, body = [Realm], description = "List of all available realms"),
        (status = 500, description = "Internal server error")
    ),
    tag = "realm"
)]
#[debug_handler]
pub async fn get_all_realms_handler(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Realm>>, ApiError> {
    let client = state.pool.get().await?;

    let realms_db = crate::infrastructure::repositories::realm::get_all_realms(&client).await?;

    let realms: Vec<Realm> = realms_db.into_iter().map(Realm::from).collect();

    Ok(Json(realms))
}

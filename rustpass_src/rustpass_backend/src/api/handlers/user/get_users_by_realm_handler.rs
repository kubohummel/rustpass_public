use crate::app_state::AppState;
use crate::domain::models::user::User;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn get_users_by_realm_handler(
    Path(realm_id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<User>>, StatusCode> {
    let client = state
        .pool
        .get()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let users = crate::infrastructure::repositories::user::get_users_by_realm(realm_id, &client)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(users))
}

use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::User;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/user/realm/{realm_id}",
    params(("realm_id" = i64, Path, description = "The ID of the realm to retrieve user from", example = 1)),
    responses(
        (status = 200, description = "List of user in the specified realm", body = [User]),
        (status = 404, description = "Realm not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_users_by_realm_handler(
    Path(realm_id): Path<i64>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<User>>, ApiError> {
    let client = state.pool.get().await?;

    let users =
        crate::infrastructure::repositories::user::get_users_by_realm(realm_id, &client).await?;

    let users: Vec<User> = users.into_iter().map(User::from).collect();

    Ok(Json(users))
}

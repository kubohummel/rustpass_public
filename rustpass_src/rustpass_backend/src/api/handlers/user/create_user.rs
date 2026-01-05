use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use crate::domain::models::user::User;

type HandlerResult<T> = Result<T, StatusCode>;

#[debug_handler]
pub async fn get_user_by_id_handler(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> HandlerResult<Json<User>> {
    // Grab a DB connection for this request.
    println!("Getting user with ID: {}", user_id);
    let client = state
        .pool
        .get()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    println!("PICA");
    let user = crate::infrastructure::repositories::user::get_user(user_id, &client)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    println!("PICA2");
    match user {
        Some(user) => Ok(Json(user)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

use crate::api::errors::api_error::ApiError;
use crate::api::models::realm::realm::Realm;
use crate::app_state::AppState;
use crate::domain::enums::roles::UserRole;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/create",
    request_body = CreateRealmDto,
    responses(
        (status = 200, body = Realm),
        (status = 404, description = "realm not found")
    ),
    tag = "realm"
)]
#[debug_handler]
pub async fn create_realm_handler(
    State(state): State<Arc<AppState>>,
    user: AuthenticatedUser,
    Json(realm_create_dto): Json<CreateRealmDto>,
) -> Result<Json<Realm>, ApiError> {
    if user.role != UserRole::SystemAdmin {
        return Err(ApiError::Forbidden);
    }

    let client = state.pool.get().await?;

    let realm =
        crate::infrastructure::repositories::realm::create_realm(realm_create_dto, &client).await?;

    Ok(Json(Realm::from(realm)))
}

use crate::api::error::ApiError;
use crate::api::models::realm::Realm;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;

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
    State(state): State<AppState>,
    Json(realm_create_dto): Json<CreateRealmDto>,
) -> Result<Json<Realm>, ApiError> {
    let client = state.pool.get().await?;

    let user =
        crate::infrastructure::repositories::realm::create_realm(realm_create_dto, &client).await?;

    Ok(Json(Realm::from(user)))
}

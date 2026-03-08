use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::redirect_url::redirect_url::{CreateRedirectUrl, RedirectUrl};
use crate::infrastructure::dtos::redirect_url::create_redirect_url_dto::CreateRedirectUrlDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn create_redirect_url(
    state: Arc<AppState>,
    data: CreateRedirectUrl,
) -> Result<RedirectUrl, ApiError> {
    let client = state.pool.get().await?;

    let dto = CreateRedirectUrlDto::from(data);
    let res = repositories::redirect_url::create_redirect_url(dto, &client).await?;
    Ok(res)
}

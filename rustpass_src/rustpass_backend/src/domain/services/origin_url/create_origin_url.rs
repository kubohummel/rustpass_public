use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::origin_url::origin_url::{CreateOriginUrl, OriginUrl};
use crate::infrastructure::dtos::origin_url::create_origin_url_dto::CreateOriginUrlDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn create_origin_url(
    state: Arc<AppState>,
    data: CreateOriginUrl,
) -> Result<OriginUrl, ApiError> {
    let client = state.pool.get().await?;

    let dto = CreateOriginUrlDto::from(data);
    let res = repositories::origin_url::create_origin_url(dto, &client).await?;
    Ok(res)
}

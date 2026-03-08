use crate::models::realm::RealmPayload;
use crate::utils::api::{api_delete, api_post, api_put};
use uuid::Uuid;

pub async fn delete_realm(id: Uuid) -> bool {
    let path = format!("/realm/{}", id);
    api_delete(&path).await.is_ok()
}

pub async fn save_realm(id: Option<Uuid>, payload: RealmPayload) -> bool {
    let result = if let Some(id) = id {
        api_put(&format!("/realm/{}", id), &payload).await
    } else {
        api_post("/realm/create", &payload).await
    };

    result.map(|r| r.ok()).unwrap_or(false)
}

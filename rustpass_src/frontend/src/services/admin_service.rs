use uuid::Uuid;
use crate::models::admin::Admin;
use crate::models::user::User;
use crate::utils::api::{api_delete, api_get};

pub async fn delete(realm_id: Uuid, admin_id: Uuid) -> bool {
    let path = format!("/realm/{}/admin/{}", realm_id, admin_id);
    api_delete(&path).await.is_ok()
}

pub async fn get_all(realm_id: Uuid) -> Vec<Admin> {
    let path = format!("/realm/{}/admin", realm_id);
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<Admin>>().await
    {
        data
    }
    else {
        Vec::new()
    }
}
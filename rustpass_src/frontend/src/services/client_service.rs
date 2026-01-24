use crate::models::client::{Client, CreateClientDto};
use crate::utils::api::{api_delete, api_get, api_post, api_put};
use uuid::Uuid;

pub async fn get_all(realm_id: Uuid) -> Vec<Client> {
    let path = format!("/realm/{}/client", realm_id);
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<Client>>().await
    {
        data
    } else {
        Vec::new()
    }
}

pub async fn create(realm_id: Uuid, client_id: Option<Uuid>, dto: CreateClientDto) -> bool {
    let path = match client_id {
        Some(id) => format!("/realm/{}/client/{}", realm_id, id),
        None => format!("/realm/{}/client/create", realm_id),
    };

    let resp = if client_id.is_some() {
        api_put(&path, &dto).await
    } else {
        api_post(&path, &dto).await
    };

    resp.map(|r| r.ok()).unwrap_or(false)
}

pub async fn delete(realm_id: Uuid, client_id: Uuid) -> bool {
    let path = format!("/realm/{}/client/{}", realm_id, client_id);
    api_delete(&path).await.is_ok()
}

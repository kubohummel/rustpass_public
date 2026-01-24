use crate::models::client::{Client, CreateClientDto, CreateUrlRequest, Url, UrlType};
use crate::models::permission::Permission;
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

pub async fn get_details(realm_id: Uuid, client_id: Uuid) -> Option<Client> {
    let path = format!("/realm/{}/client/{}", realm_id, client_id);
    let response = api_get(&path).await.ok()?;

    if response.ok() {
        response.json::<Client>().await.ok()
    } else {
        None
    }
}

pub async fn save(realm_id: Uuid, client_id: Option<Uuid>, dto: CreateClientDto) -> bool {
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

pub async fn get_urls(realm_id: Uuid, client_id: Uuid, url_type: UrlType) -> Vec<Url> {
    let path = format!(
        "/realm/{}/client/{}/{}",
        realm_id,
        client_id,
        url_type.endpoint_segment()
    );
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<Url>>().await
    {
        data
    } else {
        Vec::new()
    }
}

pub async fn get_client_permissions(realm_id: Uuid, client_id: Uuid) -> Vec<Permission> {
    let path = format!("/realm/{}/permission/client/{}", realm_id, client_id);
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<Permission>>().await
    {
        data
    } else {
        Vec::new()
    }
}

pub async fn delete_client_url(
    realm_id: Uuid,
    client_id: Uuid,
    url_id: Uuid,
    url_type: UrlType,
) -> bool {
    let path = format!(
        "/realm/{}/client/{}/{}/{}",
        realm_id,
        client_id,
        url_type.endpoint_segment(),
        url_id
    );
    api_delete(&path).await.is_ok()
}

pub async fn delete_permission(realm_id: Uuid, permission_id: Uuid) -> bool {
    let path = format!("/realm/{}/permission/{}", realm_id, permission_id);
    api_delete(&path).await.is_ok()
}

#[derive(serde::Serialize)]
pub struct CreatePermissionDto {
    pub name: String,
    pub description: String,
}

pub async fn create_permission(realm_id: Uuid, client_id: Uuid, dto: CreatePermissionDto) -> bool {
    let path = format!("/realm/{}/permission/client/{}", realm_id, client_id);

    api_post(&path, &dto).await.map(|r| r.ok()).unwrap_or(false)
}

pub async fn add_client_url(
    realm_id: Uuid,
    client_id: Uuid,
    url_type: UrlType,
    url: String,
) -> bool {
    let path = format!(
        "/realm/{}/client/{}/{}/create",
        realm_id,
        client_id,
        url_type.endpoint_segment()
    );
    let dto = CreateUrlRequest { url };

    api_post(&path, &dto).await.map(|r| r.ok()).unwrap_or(false)
}

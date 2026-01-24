use crate::models::permission_with_assignment::PermissionWithAssignment;
use crate::models::user::{InviteUserDto, User};
use crate::utils::api::{api_delete, api_get, api_post, api_put};
use uuid::Uuid;

pub async fn get_all(realm_id: Uuid) -> Vec<User> {
    let path = format!("/realm/{}/user", realm_id);
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<User>>().await
    {
        data
    } else {
        Vec::new()
    }
}

pub async fn delete(realm_id: Uuid, user_id: Uuid) -> bool {
    let path = format!("/realm/{}/user/{}", realm_id, user_id);
    api_delete(&path).await.is_ok()
}

// TODO
pub async fn update(realm_id: Uuid, user_id: Uuid, first: String, last: String) -> bool {
    let path = format!("/realm/{}/user/{}", realm_id, user_id);
    let body = serde_json::json!({
        "first_name": first,
        "last_name": last
    });
    api_put(&path, &body).await.is_ok()
}

pub async fn get_details(realm_id: Uuid, user_id: Uuid) -> Option<User> {
    let path = format!("/realm/{}/user/{}", realm_id, user_id);
    api_get(&path).await.ok()?.json::<User>().await.ok()
}

pub async fn get_permissions(realm_id: Uuid, user_id: Uuid) -> Vec<PermissionWithAssignment> {
    let path = format!("/realm/{}/user/{}/available-permissions", realm_id, user_id);
    if let Ok(response) = api_get(&path).await
        && let Ok(data) = response.json::<Vec<PermissionWithAssignment>>().await
    {
        data
    } else {
        Vec::new()
    }
}

#[derive(serde::Serialize)]
struct AssignPermissionDto {
    permission_id: Uuid,
}

pub async fn assign_permission(realm_id: Uuid, user_id: Uuid, permission_id: Uuid) -> bool {
    let path = format!("/realm/{}/user/{}/permission", realm_id, user_id);
    api_post(&path, &AssignPermissionDto { permission_id })
        .await
        .is_ok()
}

pub async fn revoke_permission(realm_id: Uuid, user_id: Uuid, permission_id: Uuid) -> bool {
    let path = format!(
        "/realm/{}/user/{}/permission/{}",
        realm_id, user_id, permission_id
    );
    api_delete(&path).await.is_ok()
}

pub async fn invite(realm_id: Uuid, dto: &InviteUserDto) -> bool {
    let path = format!("/realm/{}/user/invite", realm_id);
    api_post(&path, dto).await.is_ok()
}

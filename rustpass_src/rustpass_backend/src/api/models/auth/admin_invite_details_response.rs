use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdminInviteDetailsResponse {
    pub email: String,
    pub realm_id: Option<Uuid>,
    pub role: UserRole,
    pub token: Uuid,
    pub invited_by: Uuid,
    pub first_name: String,
    pub last_name: String,
}

impl From<crate::api::models::redis::admin_invite::RedisAdminInvite>
    for AdminInviteDetailsResponse
{
    fn from(redis_invite: crate::api::models::redis::admin_invite::RedisAdminInvite) -> Self {
        Self {
            email: redis_invite.email,
            realm_id: redis_invite.realm_id,
            role: redis_invite.role,
            token: redis_invite.token,
            invited_by: redis_invite.invited_by,
            first_name: redis_invite.first_name,
            last_name: redis_invite.last_name,
        }
    }
}

use crate::api::models::redis::invite::RedisInvite;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct InviteDetailsResponse {
    #[schema(example = "invite_details_schema")]
    pub email: String,

    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "")]
    pub invited_by: Uuid,

    #[schema(example = "invite_details_schema")]
    pub first_name: String,

    #[schema(example = "invite_details_schema")]
    pub last_name: String,
}

impl From<RedisInvite> for InviteDetailsResponse {
    fn from(invite: RedisInvite) -> Self {
        InviteDetailsResponse {
            email: invite.email,
            realm_id: invite.realm_id,
            invited_by: invite.invited_by,
            first_name: invite.first_name,
            last_name: invite.last_name,
        }
    }
}
